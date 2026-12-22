//! Your biggest files (`crumbs big`): in the home folder and on your other
//! drives, with how long each has been left alone. crumbs never picks one
//! for you; one in the home folder can be moved to the trash by name.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rayon::prelude::*;
use serde::Serialize;

use crate::config::Config;
use crate::drives::drives;
use crate::env::Env;
use crate::error::CoreError;
use crate::mounts::mounts_at_or_below;
use crate::plan::{Action, Plan, PlannedAction};
use crate::safety::{Scope, fingerprint, is_allowed_target};
use crate::size::{DiskUsage, disk_usage};

/// Files from this size are listed when the caller doesn't say.
pub const DEFAULT_MIN: u64 = 100 * 1024 * 1024;

/// Levels walked below a start folder.
const DEPTH: usize = 40;

/// Folders whose files are not yours to pick through one by one: a game's,
/// a repository's, a package manager's, or a cache's (which `scan` lists).
const SKIP_NAMES: [&str; 7] = [
    ".git",
    "node_modules",
    "steamapps",
    ".snapshots",
    "lost+found",
    "$RECYCLE.BIN",
    "System Volume Information",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BigFile {
    pub path: PathBuf,
    /// What removing it frees.
    pub size: u64,
    /// Held by a snapshot or a copy too, so not in `size`.
    pub size_shared: u64,
    /// `video`, `disk-image`, `archive`, `vm-disk`, `ai-model`, `package`,
    /// `app` or `file`, from its name.
    pub kind: &'static str,
    /// The drive it is on, by mount point.
    pub drive: PathBuf,
    /// Whole days since it was last changed.
    pub changed_days: u64,
    /// Whole days since it was last opened or changed, as far as the
    /// filesystem keeps track.
    pub unused_days: u64,
    /// Whether `crumbs big --trash` takes it.
    pub can_trash: bool,
    /// Why not, when it does not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<&'static str>,
}

#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Smallest size listed; 0 means [`DEFAULT_MIN`].
    pub min: u64,
    /// Only files left alone for at least this many days.
    pub unused_days: u64,
    /// At most this many, the biggest first.
    pub limit: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct BigReport {
    pub files: Vec<BigFile>,
    /// How many matched in all, listed or not.
    pub found: usize,
    /// Their size together.
    pub total: u64,
    pub min: u64,
}

/// A file a search found.
pub(crate) struct Found {
    pub(crate) path: PathBuf,
    pub(crate) bytes: u64,
    /// How much it holds, as `ls` says it.
    pub(crate) len: u64,
    pub(crate) changed: SystemTime,
    pub(crate) used: SystemTime,
    pub(crate) drive: PathBuf,
}

fn kind(path: &Path) -> &'static str {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let ends = |list: &[&str]| list.iter().any(|e| name.ends_with(e));
    if ends(&[
        ".mkv", ".mp4", ".avi", ".mov", ".webm", ".ts", ".m2ts", ".wmv",
    ]) {
        "video"
    } else if ends(&[".iso", ".img", ".img.xz", ".img.zst", ".dmg"]) {
        "disk-image"
    } else if ends(&[".qcow2", ".vdi", ".vmdk", ".vhdx"]) {
        "vm-disk"
    } else if ends(&[".gguf", ".safetensors", ".ckpt", ".onnx", ".pth"]) {
        "ai-model"
    } else if ends(&[".appimage", ".exe", ".msi"]) {
        "app"
    } else if name.contains(".pkg.tar") || ends(&[".deb", ".rpm", ".flatpak", ".snap"]) {
        "package"
    } else if ends(&[
        ".zip", ".7z", ".rar", ".tar", ".gz", ".xz", ".zst", ".bz2", ".tgz",
    ]) {
        "archive"
    } else {
        "file"
    }
}

fn days(now: SystemTime, then: SystemTime) -> u64 {
    now.duration_since(then).map_or(0, |d| d.as_secs() / 86_400)
}

/// `secs` since 1970 as a time; a time before that counts as 1970.
fn at(secs: i64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(u64::try_from(secs).unwrap_or(0))
}

/// Why the file cannot go to the trash through crumbs, or `None`.
pub(crate) fn refusal(env: &Env, cfg: &Config, path: &Path) -> Option<&'static str> {
    let home = env.unsys(&env.home);
    let hidden = path
        .strip_prefix(&home)
        .is_ok_and(|rel| rel.to_string_lossy().starts_with('.'));
    if hidden {
        Some("an app keeps it, in a hidden folder")
    } else if !path.starts_with(&home) {
        Some("outside your home folder, so crumBS leaves it to you")
    } else if !is_allowed_target(env, cfg, Scope::Home, path) {
        Some("in a folder crumBS never changes")
    } else {
        None
    }
}

/// What a search takes.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Wanted {
    /// The smallest space on disk.
    pub(crate) min: u64,
    /// Only files that hold exactly this much.
    pub(crate) len: Option<u64>,
    /// Leave hidden folders and files out: apps keep those.
    pub(crate) visible: bool,
}

struct Search<'a> {
    env: &'a Env,
    cfg: &'a Config,
    wanted: Wanted,
    /// Real folders left out: caches, trashes and app stores in home.
    skip: Vec<PathBuf>,
    /// `(device, inode)` of files with several names, so each counts once.
    seen: Mutex<std::collections::HashSet<(u64, u64)>>,
}

impl Search<'_> {
    fn walk(&self, dir: &Path, drive: &Path, dev: Option<u64>, depth: usize) -> Vec<Found> {
        let Ok(entries) = fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut below = Vec::new();
        for e in entries.flatten() {
            let Ok(kind) = e.file_type() else { continue };
            if self.wanted.visible && e.file_name().as_encoded_bytes().starts_with(b".") {
                continue;
            }
            if kind.is_dir() {
                let name = e.file_name();
                let name = name.to_string_lossy();
                let path = e.path();
                if SKIP_NAMES.contains(&name.as_ref())
                    || name.starts_with(".Trash")
                    || self.skip.contains(&path)
                {
                    continue;
                }
                below.push(path);
            } else if kind.is_file()
                && let Ok(m) = e.metadata()
                && let bytes = m.blocks().saturating_mul(512)
                && bytes >= self.wanted.min
                && self.wanted.len.is_none_or(|len| m.len() == len)
            {
                if m.nlink() > 1
                    && !self
                        .seen
                        .lock()
                        .unwrap_or_else(|p| p.into_inner())
                        .insert((m.dev(), m.ino()))
                {
                    continue;
                }
                let path = self.env.unsys(&e.path());
                let shown = path.to_string_lossy();
                if self
                    .cfg
                    .exclude
                    .iter()
                    .any(|p| crate::config::glob_match(p, &shown))
                {
                    continue;
                }
                out.push(Found {
                    bytes,
                    len: m.len(),
                    changed: at(m.mtime()),
                    used: at(m.mtime().max(m.atime())),
                    drive: drive.to_path_buf(),
                    path,
                });
            }
        }
        if depth > 0 {
            let more: Vec<Found> = below
                .into_par_iter()
                .filter(|d| {
                    // Another filesystem answers for itself, and a cache
                    // folder says so with its tag.
                    fs::symlink_metadata(d).is_ok_and(|m| dev.is_none_or(|dev| m.dev() == dev))
                        && !d.join("CACHEDIR.TAG").is_file()
                })
                .flat_map_iter(|d| self.walk(&d, drive, dev, depth - 1))
                .collect();
            out.extend(more);
        }
        out
    }
}

/// What removing the file gives back. One with another name (a hard link)
/// keeps its space until that goes too, so all of it counts as shared.
pub(crate) fn usage_of(env: &Env, path: &Path) -> DiskUsage {
    let mut usage = disk_usage(env, path);
    if fs::symlink_metadata(env.sys_path(path)).is_ok_and(|m| m.nlink() > 1) {
        usage.shared = usage.shared.saturating_add(usage.bytes);
        usage.bytes = 0;
    }
    usage
}

/// The files in the home folder and on the other drives that fit `wanted`,
/// in no order.
pub(crate) fn search(env: &Env, cfg: &Config, wanted: Wanted) -> Vec<Found> {
    let mut skip = vec![
        env.cache_home.clone(),
        env.data_home.join("Trash"),
        env.data_home.join("flatpak"),
        env.data_home.join("containers"),
    ];
    let home = env.unsys(&env.home);
    let all = drives(env, 0);
    let holds = |d: &crate::drives::Drive, p: &Path| {
        std::iter::once(&d.mount)
            .chain(&d.also)
            .filter(|m| p.starts_with(m))
            .map(|m| m.components().count())
            .max()
    };
    let home_drive = all
        .iter()
        .filter_map(|d| holds(d, &home).map(|n| (n, d.mount.clone())))
        .max()
        .map_or_else(|| PathBuf::from("/"), |(_, m)| m);
    // The system's own drive and boot partitions hold no files of yours
    // outside home.
    let others: Vec<PathBuf> = all
        .iter()
        .map(|d| d.mount.clone())
        .filter(|m| {
            *m != home_drive
                && m != Path::new("/")
                && !["/boot", "/efi", "/var", "/usr", "/nix"]
                    .iter()
                    .any(|s| m.starts_with(s))
        })
        .collect();
    // What is mounted inside a drive is another drive, or none of ours.
    for mount in &others {
        let inside = mounts_at_or_below(env, mount).unwrap_or_default();
        skip.extend(
            inside
                .iter()
                .filter(|m| *m != mount)
                .map(|m| env.sys_path(m)),
        );
    }
    let search = Search {
        env,
        cfg,
        wanted,
        skip,
        seen: Mutex::default(),
    };
    let dev = |real: &Path| fs::symlink_metadata(real).ok().map(|m| m.dev());
    let mut found = search.walk(&env.home, &home_drive, dev(&env.home), DEPTH);
    for mount in &others {
        let real = env.sys_path(mount);
        // btrfs subvolumes of the drive have device numbers of their own.
        found.extend(search.walk(&real, mount, None, DEPTH));
    }
    found
}

/// The biggest files, biggest first by the space each file takes, whether
/// or not a snapshot or copy holds it too.
pub fn big_files(env: &Env, cfg: &Config, now: SystemTime, opts: &Options) -> BigReport {
    let min = if opts.min == 0 { DEFAULT_MIN } else { opts.min };
    let wanted = Wanted {
        min,
        ..Wanted::default()
    };
    let mut found = search(env, cfg, wanted);
    found.retain(|f| days(now, f.used) >= opts.unused_days);
    found.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
    found.dedup_by(|a, b| a.path == b.path);
    let total = found.iter().map(|f| f.bytes).sum();
    let count = found.len();
    found.truncate(opts.limit);
    let mut files: Vec<BigFile> = found
        .into_par_iter()
        .map(|f| {
            let usage = usage_of(env, &f.path);
            let why = refusal(env, cfg, &f.path);
            BigFile {
                size: usage.bytes,
                size_shared: usage.shared,
                kind: kind(&f.path),
                drive: f.drive,
                changed_days: days(now, f.changed),
                unused_days: days(now, f.used),
                can_trash: why.is_none(),
                why,
                path: f.path,
            }
        })
        .collect();
    files.sort_by_key(|f| std::cmp::Reverse(f.size + f.size_shared));
    BigReport {
        files,
        found: count,
        total,
        min,
    }
}

/// The plan that moves the one file at `path` to the trash (or deletes it).
pub fn trash_plan(
    env: &Env,
    cfg: &Config,
    path: &Path,
    permanent: bool,
) -> Result<Plan, CoreError> {
    let bad = |message: &str| CoreError::File {
        path: path.to_path_buf(),
        message: message.into(),
    };
    if !fs::symlink_metadata(env.sys_path(path)).is_ok_and(|m| m.is_file()) {
        return Err(bad("not a file"));
    }
    if let Some(why) = refusal(env, cfg, path) {
        return Err(bad(why));
    }
    let usage = usage_of(env, path);
    let path = path.to_path_buf();
    let mut notes = Vec::new();
    if !permanent {
        notes.push(crate::plan::trash_note(env.fs_space(&env.unsys(&env.home))));
    }
    Ok(Plan {
        app_id: None,
        kind: None,
        actions: vec![PlannedAction {
            group: None,
            fingerprint: fingerprint(env, &path).map_err(|e| bad(&e.to_string()))?,
            action: if permanent {
                Action::Delete { path }
            } else {
                Action::Trash { path }
            },
            size: usage.bytes,
            scope: Scope::Home,
            depends_on: None,
            depends_on_plan: None,
            size_known: true,
            reason: "a big file you picked".into(),
        }],
        total_size: usage.bytes,
        notes,
    })
}

#[cfg(test)]
mod tests;
