//! Files you have more than once (`crumbs dupes`), byte for byte the same.
//! crumbs never removes one by itself. Where the filesystem can, every copy
//! stays and the content is stored once ([`share`]); one copy can also be
//! moved to the trash by name, as long as another one stays.

use std::collections::HashMap;
use std::fs::{self, File};
use std::hash::{Hash, Hasher};
use std::io::{self, Read};
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use rayon::prelude::*;
use serde::Serialize;

use crate::big::{Found, Wanted, refusal, search, usage_of};
use crate::config::Config;
use crate::env::Env;
use crate::error::CoreError;
use crate::executor::files::open_regular_nofollow;
use crate::mounts::{DriveMount, drive_mount_table};
use crate::plan::{Action, Plan};
use crate::size::shared::{Layout, layout};

mod share;
pub use share::{ShareAction, ShareReport, Shared, share};

/// Files from this size are compared when the caller doesn't say.
pub const DEFAULT_MIN: u64 = 1024 * 1024;

/// Read from each end of a file before all of it is.
const ENDS: usize = 64 * 1024;
const CHUNK: usize = 1024 * 1024;
/// Files read at once: more would only make a hard disk seek.
const READERS: usize = 4;

#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Smallest size compared; 0 means [`DEFAULT_MIN`].
    pub min: u64,
    /// At most this many groups, the ones that save most first.
    pub limit: usize,
    /// Only the copies of this file.
    pub of: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Copy {
    pub path: PathBuf,
    /// What removing it frees.
    pub size: u64,
    /// The drive it is on, by mount point.
    pub drive: PathBuf,
    /// Whole days since it was last changed.
    pub changed_days: u64,
    /// Another copy of the group already uses the same storage.
    pub shares: bool,
    /// Whether `crumbs dupes --trash` takes it.
    pub can_trash: bool,
    /// Why not, when it does not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<&'static str>,
    #[serde(skip)]
    pub(crate) spot: Spot,
}

/// Where a copy's content is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Spot {
    /// The filesystem that can store it once with others, if it can.
    pub(crate) pool: Option<String>,
    pub(crate) layout: Option<Layout>,
}

impl Spot {
    /// Both use one storage already.
    pub(crate) fn same(&self, other: &Spot) -> bool {
        self.pool == other.pool && self.layout.is_some() && self.layout == other.layout
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Group {
    /// What each copy holds.
    pub len: u64,
    /// Whether `crumbs dupes --share` can do anything: two copies on one
    /// filesystem that can store them once, and does not yet.
    pub can_share: bool,
    /// What storing it once frees now, with every copy kept; 0 where the
    /// filesystem cannot.
    pub share_saves: u64,
    /// What keeping only one copy frees now.
    pub extra: u64,
    /// The sizes are from before Btrfs compression: less can come free.
    /// Left out of the JSON when false.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub size_uncompressed: bool,
    pub copies: Vec<Copy>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DupeReport {
    pub groups: Vec<Group>,
    /// How many groups there are in all, listed or not.
    pub found: usize,
    /// The groups' `share_saves` and `extra`, together.
    pub share_saves: u64,
    pub extra: u64,
    pub min: u64,
}

/// Reads up to `buf.len()` bytes of `file` at `at`, fewer only at its end.
fn fill(file: &File, buf: &mut [u8], at: u64) -> io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match file.read_at(&mut buf[n..], at + n as u64) {
            Ok(0) => break,
            Ok(got) => n += got,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

/// A number for the first and last bytes of the file.
fn ends(file: &File, len: u64) -> io::Result<u64> {
    let mut h = std::hash::DefaultHasher::new();
    let mut buf = vec![0u8; ENDS];
    for at in [0, len.saturating_sub(ENDS as u64)] {
        let n = fill(file, &mut buf, at)?;
        buf[..n].hash(&mut h);
    }
    Ok(h.finish())
}

/// A number for the whole file. Two files with one number are the same for
/// a list; whatever changes something compares the bytes themselves.
fn whole(mut file: &File) -> io::Result<u64> {
    let _ = rustix::fs::fadvise(file, 0, None, rustix::fs::Advice::Sequential);
    let mut h = std::hash::DefaultHasher::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        match file.read(&mut buf) {
            Ok(0) => return Ok(h.finish()),
            Ok(n) => h.write(&buf[..n]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

/// Whether both files hold the same bytes.
pub(crate) fn same_bytes(a: &File, b: &File) -> io::Result<bool> {
    let (mut x, mut y) = (vec![0u8; CHUNK], vec![0u8; CHUNK]);
    let mut at = 0;
    loop {
        let n = fill(a, &mut x, at)?;
        if n != fill(b, &mut y, at)? || x[..n] != y[..n] {
            return Ok(false);
        }
        if n == 0 {
            return Ok(true);
        }
        at += n as u64;
    }
}

/// The files of `list` in groups by what `key` says of each; one that
/// cannot be read is left out, and so is a group of one.
fn split<K: Eq + Hash + Send>(
    list: Vec<Candidate>,
    key: impl Fn(&Candidate) -> Option<K> + Sync,
) -> Vec<Vec<Candidate>> {
    let keyed: Vec<_> = list.into_par_iter().map(|c| (key(&c), c)).collect();
    let mut groups: HashMap<K, Vec<Candidate>> = HashMap::new();
    for (k, c) in keyed {
        if let Some(k) = k {
            groups.entry(k).or_default().push(c);
        }
    }
    groups.into_values().filter(|g| g.len() > 1).collect()
}

struct Candidate {
    found: Found,
    spot: Spot,
}

impl Candidate {
    fn open(&self, env: &Env) -> Option<File> {
        open_regular_nofollow(&env.sys_path(&self.found.path)).ok()
    }
}

/// The filesystem holding `path`, when it can store one content for two files.
pub(crate) fn pool(mounts: &[DriveMount], path: &Path) -> Option<String> {
    mounts
        .iter()
        .filter(|m| path.starts_with(&m.mount))
        // The last of several mounts on one place covers the others.
        .max_by_key(|m| m.mount.components().count())
        .filter(|m| matches!(m.fstype.as_str(), "btrfs" | "xfs"))
        .map(|m| m.id.clone())
}

/// Files of one size, in groups of the same content.
fn same_content(env: &Env, list: Vec<Candidate>) -> Vec<Vec<Candidate>> {
    let len = list.first().map_or(0, |c| c.found.len);
    split(list, |c| ends(&c.open(env)?, len).ok())
        .into_iter()
        .flat_map(|group| {
            // Files that use the same storage, uncompressed, hold the same:
            // only one of them is read.
            let mut read: Vec<(Spot, Option<u64>)> = Vec::new();
            let plain = |s: &Spot| s.layout.as_ref().is_some_and(|l| !l.encoded);
            for c in &group {
                if !(plain(&c.spot) && read.iter().any(|(s, _)| s.same(&c.spot))) {
                    read.push((c.spot.clone(), None));
                }
            }
            if read.len() == 1 {
                return vec![group];
            }
            split(group, |c| whole(&c.open(env)?).ok())
        })
        .collect()
}

fn days(now: SystemTime, then: SystemTime) -> u64 {
    now.duration_since(then).map_or(0, |d| d.as_secs() / 86_400)
}

fn can_share(copies: &[Copy]) -> bool {
    copies.iter().any(|a| {
        a.spot.pool.is_some()
            && copies
                .iter()
                .any(|b| a.spot.pool == b.spot.pool && a.path != b.path && !a.spot.same(&b.spot))
    })
}

/// What storing the copies once frees: in each filesystem that can, all but
/// the copy that would free least.
fn share_saves(copies: &[Copy]) -> u64 {
    let mut least: HashMap<&str, (u64, u64)> = HashMap::new();
    for c in copies {
        if let Some(pool) = c.spot.pool.as_deref() {
            let (sum, min) = least.entry(pool).or_insert((0, u64::MAX));
            *sum += c.size;
            *min = c.size.min(*min);
        }
    }
    least.values().map(|(sum, min)| sum - min).sum()
}

fn group(env: &Env, cfg: &Config, now: SystemTime, list: Vec<Candidate>) -> Option<Group> {
    let len = list.first()?.found.len;
    let spots: Vec<Spot> = list.iter().map(|c| c.spot.clone()).collect();
    let shares = |i: usize| (0..spots.len()).any(|j| j != i && spots[j].same(&spots[i]));
    let mut size_uncompressed = false;
    let mut copies: Vec<Copy> = list
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            let why = refusal(env, cfg, &c.found.path);
            let usage = usage_of(env, &c.found.path);
            size_uncompressed |= usage.uncompressed;
            Copy {
                size: usage.bytes,
                drive: c.found.drive,
                changed_days: days(now, c.found.changed),
                shares: shares(i),
                can_trash: why.is_none(),
                why,
                spot: c.spot,
                path: c.found.path,
            }
        })
        .collect();
    // All of them on one storage already: nothing is held twice.
    if copies.iter().all(|c| c.spot.same(&copies[0].spot)) {
        return None;
    }
    copies.sort_by(|a, b| a.path.cmp(&b.path));
    let sizes = || copies.iter().map(|c| c.size);
    Some(Group {
        len,
        can_share: can_share(&copies),
        share_saves: share_saves(&copies),
        size_uncompressed,
        extra: sizes().sum::<u64>() - sizes().min().unwrap_or(0),
        copies,
    })
}

/// The files you have more than once, the groups that save most first.
/// Hidden folders are left out: what an app keeps twice is its own affair.
pub fn dupes(
    env: &Env,
    cfg: &Config,
    now: SystemTime,
    opts: &Options,
) -> Result<DupeReport, CoreError> {
    let min = if opts.min == 0 { DEFAULT_MIN } else { opts.min };
    let len = match &opts.of {
        None => None,
        Some(path) => {
            let meta = fs::symlink_metadata(env.sys_path(path)).ok();
            let file = meta.filter(|m| m.is_file()).ok_or(CoreError::File {
                path: path.clone(),
                message: "not a file".into(),
            })?;
            Some(file.len())
        }
    };
    let wanted = Wanted {
        min: if len.is_some() { 1 } else { min },
        len,
        visible: true,
    };
    let mounts = drive_mount_table(env);
    let mut by_len: HashMap<u64, Vec<Candidate>> = HashMap::new();
    for found in search(env, cfg, wanted) {
        let spot = Spot {
            pool: pool(&mounts, &found.path),
            layout: None,
        };
        let same = by_len.entry(found.len).or_default();
        same.push(Candidate { found, spot });
    }
    by_len.retain(|_, list| list.len() > 1);
    let find = || {
        by_len
            .into_values()
            .collect::<Vec<_>>()
            .into_par_iter()
            .map(|mut list| {
                for c in list.iter_mut().filter(|c| c.spot.pool.is_some()) {
                    let file = c.open(env);
                    c.spot.layout = file.and_then(|f| layout(&f));
                }
                same_content(env, list)
            })
            .flatten_iter()
            .filter_map(|list| group(env, cfg, now, list))
            .collect::<Vec<Group>>()
    };
    let mut groups = match rayon::ThreadPoolBuilder::new().num_threads(READERS).build() {
        Ok(readers) => readers.install(find),
        Err(_) => find(),
    };
    if let Some(of) = &opts.of {
        groups.retain(|g| g.copies.iter().any(|c| c.path == *of));
    }
    groups.sort_by(|a, b| {
        (b.extra, b.len)
            .cmp(&(a.extra, a.len))
            .then_with(|| a.copies[0].path.cmp(&b.copies[0].path))
    });
    let report = DupeReport {
        found: groups.len(),
        share_saves: groups.iter().map(|g| g.share_saves).sum(),
        extra: groups.iter().map(|g| g.extra).sum(),
        min,
        groups,
    };
    Ok(truncated(report, opts.limit))
}

fn truncated(mut report: DupeReport, limit: usize) -> DupeReport {
    report.groups.truncate(limit);
    report
}

/// The plan that moves the copy at `path` to the trash. Refused unless
/// `other` is another file that holds the same bytes right now.
pub fn trash_plan(
    env: &Env,
    cfg: &Config,
    path: &Path,
    other: &Path,
    permanent: bool,
) -> Result<Plan, CoreError> {
    let bad = |at: &Path, message: String| CoreError::File {
        path: at.to_path_buf(),
        message,
    };
    let open = |p: &Path| {
        let file = open_regular_nofollow(&env.sys_path(p)).map_err(|e| bad(p, e.to_string()))?;
        let meta = file.metadata().map_err(|e| bad(p, e.to_string()))?;
        Ok::<_, CoreError>((file, meta))
    };
    let mut plan = crate::big::trash_plan(env, cfg, path, permanent)?;
    let (a, am) = open(path)?;
    let (b, bm) = open(other)?;
    if (am.dev(), am.ino()) == (bm.dev(), bm.ino()) {
        return Err(bad(other, "the same file, not another copy".into()));
    }
    let trash = env.unsys(&env.data_home).join("Trash");
    if other.starts_with(trash) {
        return Err(bad(other, "in the trash itself".into()));
    }
    if !same_bytes(&a, &b).map_err(|e| bad(path, e.to_string()))? {
        return Err(bad(path, format!("not the same as {}", other.display())));
    }
    for pa in &mut plan.actions {
        if matches!(pa.action, Action::Trash { .. } | Action::Delete { .. }) {
            pa.reason = format!("the same as {}", other.display());
        }
    }
    plan.kind = Some(crate::history::KIND_DUPES.into());
    Ok(plan)
}

#[cfg(test)]
mod tests;
