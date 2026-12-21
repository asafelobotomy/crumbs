//! `trash`: emptying your trash, in the home folder and on every mounted
//! drive, one item per trashed entry.

use std::collections::{BTreeSet, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Read;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use super::{BloatItem, Category, ItemAction, ScanContext, Scanner};
use crate::env::display_path;
use crate::error::CoreError;
use crate::safety::{Fingerprint, Scope, drive_trashes, fingerprint, is_allowed_target};
use crate::trash::validate_private_dir;

const INFO_SUFFIX: &[u8] = b".trashinfo";

/// Largest `.trashinfo` read for its label.
const INFO_READ_CAP: u64 = 64 * 1024;

fn io_err(path: &Path, source: std::io::Error) -> CoreError {
    CoreError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Decodes `%XX` escapes; a malformed escape is kept as written.
fn percent_decode(s: &str) -> Vec<u8> {
    crate::uq_fs::percent_decode(s.as_bytes())
}

/// The original path recorded in a `.trashinfo` (real path), read without
/// following a symlink.
fn original_path(info_real: &Path) -> Option<PathBuf> {
    let f = fs::OpenOptions::new()
        .read(true)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32)
        .open(info_real)
        .ok()?;
    if !f.metadata().ok()?.is_file() {
        return None;
    }
    let mut buf = Vec::new();
    f.take(INFO_READ_CAP).read_to_end(&mut buf).ok()?;
    let text = String::from_utf8_lossy(&buf);
    let value = text.lines().find_map(|l| l.strip_prefix("Path="))?;
    Some(PathBuf::from(OsString::from_vec(percent_decode(value))))
}

/// `(in-system path, fingerprint)` when the path exists, is an allowed
/// target of `scope` and can be fingerprinted. `Err(())` when it exists
/// but fails a check.
fn checked(
    cx: &ScanContext,
    scope: Scope,
    real: &Path,
) -> Result<Option<(PathBuf, Fingerprint)>, ()> {
    if fs::symlink_metadata(real).is_err() {
        return Ok(None);
    }
    let path = cx.env.unsys(real);
    if !is_allowed_target(cx.env, cx.cfg, scope, &path) {
        return Err(());
    }
    let fp = fingerprint(cx.env, &path).map_err(|_| ())?;
    Ok(Some((path, fp)))
}

/// Whether the tree at `real` holds a folder you cannot empty: a real
/// directory another user owns, or one that cannot be listed. Files are
/// not looked at (a folder you own lets you remove what is in it), nor
/// symlinks, nor anything on another filesystem. Stops at the first one.
pub(crate) fn needs_root(real: &Path, uid: u32) -> bool {
    let Ok(top) = fs::symlink_metadata(real) else {
        return false;
    };
    if !top.is_dir() {
        return false;
    }
    let dev = top.dev();
    let mut stack = vec![(real.to_path_buf(), top)];
    while let Some((dir, meta)) = stack.pop() {
        if meta.uid() != uid {
            return true;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            // Unreadable only for lack of rights is a folder to fix as you
            // would (a read-only folder you own is made writable first).
            if meta.mode() & 0o500 != 0o500 {
                continue;
            }
            return true;
        };
        for entry in entries.flatten() {
            if let Ok(m) = entry.metadata()
                && m.is_dir()
                && m.dev() == dev
            {
                stack.push((entry.path(), m));
            }
        }
    }
    false
}

fn info_file(info: &Path, name: &OsStr) -> PathBuf {
    let mut f = name.to_os_string();
    f.push(OsStr::from_bytes(INFO_SUFFIX));
    info.join(f)
}

pub struct TrashScanner;

impl Scanner for TrashScanner {
    fn category(&self) -> Category {
        Category::Trash
    }

    fn scan(&self, cx: &ScanContext) -> Result<Vec<BloatItem>, CoreError> {
        let trash = cx.env.data_home.join("Trash");
        let there = |p: &Path| !matches!(fs::symlink_metadata(p), Err(e) if e.kind() == std::io::ErrorKind::NotFound);
        let mut out = Vec::new();
        if there(&trash) {
            out = entries(cx, &trash, None)?;
        }
        // One drive can be mounted in several places: its trash counts once.
        let mut seen: HashSet<(u64, u64)> = HashSet::new();
        for dir in drive_trashes(cx.env) {
            let real = cx.env.sys_path(&dir);
            if fs::symlink_metadata(&real).is_ok_and(|m| !seen.insert((m.dev(), m.ino()))) {
                continue;
            }
            // One that is not private to you (or half made) is left alone.
            if there(&real)
                && let Ok(more) = entries(cx, &real, dir.parent())
            {
                out.extend(more);
            }
        }
        Ok(out)
    }
}

/// The entries of the trash at the real path `trash`: the home trash, or
/// the one on the drive mounted at `drive` (in-system).
fn entries(
    cx: &ScanContext,
    trash: &Path,
    drive: Option<&Path>,
) -> Result<Vec<BloatItem>, CoreError> {
    let base = if drive.is_some() {
        Scope::DriveTrash
    } else {
        Scope::HomeTrash
    };
    let files = trash.join("files");
    let info = trash.join("info");
    for dir in [trash, &files, &info] {
        validate_private_dir(cx.env, dir)?;
    }

    let mut names: BTreeSet<OsString> = BTreeSet::new();
    for entry in fs::read_dir(&files).map_err(|e| io_err(&files, e))? {
        names.insert(entry.map_err(|e| io_err(&files, e))?.file_name());
    }
    for entry in fs::read_dir(&info).map_err(|e| io_err(&info, e))? {
        let name = entry.map_err(|e| io_err(&info, e))?.file_name();
        if let Some(stem) = name.as_bytes().strip_suffix(INFO_SUFFIX)
            && !stem.is_empty()
        {
            names.insert(OsStr::from_bytes(stem).to_os_string());
        }
    }

    let mut out = Vec::new();
    for name in names {
        let file_real = files.join(&name);
        let info_real = info_file(&info, &name);
        let (Ok(file), Ok(meta)) = (checked(cx, base, &file_real), checked(cx, base, &info_real))
        else {
            continue;
        };
        let info_only = file.is_none();
        // A folder you cannot empty (root's, from a build run as root):
        // only root can delete it.
        let rooted = !info_only && needs_root(&file_real, cx.env.uid);
        let scope = if rooted && drive.is_none() {
            Scope::HomeTrashRoot
        } else {
            base
        };
        let (path, fp, extra_paths) = match (file, meta) {
            (Some((p, fp)), Some(extra)) => (p, fp, vec![extra]),
            (Some((p, fp)), None) | (None, Some((p, fp))) => (p, fp, Vec::new()),
            (None, None) => continue,
        };
        let original = original_path(&info_real).map(|orig| {
            // On a drive the path is relative to where it is mounted.
            let orig = drive.map_or(orig.clone(), |d| d.join(&orig));
            if orig.is_absolute() {
                display_path(cx.env, &orig)
            } else {
                orig.to_string_lossy().into_owned()
            }
        });
        let label = match (original, info_only) {
            (Some(orig), false) => orig,
            (Some(orig), true) => format!("{orig} (trash info only)"),
            (None, true) => format!("{} (trash info only)", name.to_string_lossy()),
            (None, false) => format!("{} (no trash info)", name.to_string_lossy()),
        };
        out.push(BloatItem {
            size_uncompressed: false,
            size_shared: 0,
            category: Category::Trash,
            path: Some(path),
            label,
            size: None,
            rebuildable: false,
            // Emptying the trash cannot be undone: opt-in, by naming
            // the category or ticking it with `-i`.
            preselected: false,
            note: (rooted && drive.is_some())
                .then(|| "holds folders owned by root, which only root can delete".into()),
            action: ItemAction::Delete,
            scope,
            fingerprint: Some(fp),
            extra_paths,
            app_id: None,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::percent_decode;

    #[test]
    fn percent_decode_cases() {
        assert_eq!(percent_decode("/a%20b"), b"/a b");
        assert_eq!(percent_decode("/caf%E9"), b"/caf\xe9");
        assert_eq!(percent_decode("/x%2"), b"/x%2");
        assert_eq!(percent_decode("/x%zz%41"), b"/x%zzA");
    }
}
