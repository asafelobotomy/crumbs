//! The folder sizes of an earlier day, kept so a map can say what grew: one
//! small file per folder looked at and day, for about a week.

use std::collections::BTreeMap;
use std::fs::{self, DirBuilder};
use std::hash::{Hash, Hasher};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::Folder;
use crate::env::Env;
use crate::executor::files::{open_regular_nofollow, read_all, write_new};

/// Folders from this size are recorded.
pub(super) const FROM: u64 = 1024 * 1024;
/// At most this many, the biggest.
const MOST: usize = 20_000;
/// A map compares with the newest record at least this old, or with the
/// oldest there is.
const WEEK: u64 = 7 * 86_400;
/// A record younger than this says nothing about growth.
const YOUNGEST: u64 = 20 * 3600;

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Record {
    root: PathBuf,
    /// Seconds since 1970.
    time: u64,
    /// Smaller folders are not in it.
    from: u64,
    /// Size by path below `root`.
    folders: BTreeMap<String, u64>,
}

fn secs(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn below(root: &Path, path: &Path) -> Option<String> {
    Some(path.strip_prefix(root).ok()?.to_str()?.to_string())
}

impl Record {
    /// `folders` is sorted, the biggest first.
    pub(super) fn new(root: &Path, now: SystemTime, folders: &[Folder]) -> Record {
        let from = folders.get(MOST).map_or(FROM, |f| f.size + 1);
        Record {
            root: root.to_path_buf(),
            time: secs(now),
            from,
            folders: folders
                .iter()
                .take(MOST)
                .filter_map(|f| Some((below(root, &f.path)?, f.size)))
                .collect(),
        }
    }

    pub(super) fn time(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(self.time)
    }

    /// What the folder took then: 0 when it was too small to be recorded,
    /// `None` when that is not known.
    pub(super) fn size(&self, root: &Path, path: &Path) -> Option<u64> {
        let size = self.folders.get(&below(root, path)?).copied();
        size.or((self.from == FROM).then_some(0))
    }
}

fn dir(env: &Env) -> PathBuf {
    env.state_home.join("crumbs/folders")
}

/// The start of the file names of `root`'s records.
fn prefix(root: &Path) -> String {
    let mut h = std::hash::DefaultHasher::new();
    root.hash(&mut h);
    format!("{:016x}-", h.finish())
}

/// `(time, file)` of `root`'s records, oldest first.
fn records(env: &Env, root: &Path) -> Vec<(u64, PathBuf)> {
    let start = prefix(root);
    let mut out: Vec<(u64, PathBuf)> = fs::read_dir(dir(env))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name();
            let time = name.to_str()?.strip_prefix(&start)?.strip_suffix(".json")?;
            Some((time.parse().ok()?, e.path()))
        })
        .collect();
    out.sort();
    out
}

/// The record to compare with, or `None`.
pub(super) fn earlier(env: &Env, root: &Path, now: SystemTime) -> Option<Record> {
    let now = secs(now);
    let all = records(env, root);
    let old = |least: u64| move |(t, _): &&(u64, PathBuf)| t.saturating_add(least) <= now;
    let (_, file) = all
        .iter()
        .rfind(old(WEEK))
        .or_else(|| all.iter().find(old(YOUNGEST)))?;
    let bytes = read_all(&open_regular_nofollow(file).ok()?).ok()?;
    let record: Record = serde_json::from_slice(&bytes).ok()?;
    (record.root == root).then_some(record)
}

/// Writes the record, in place of one from the same day, and removes those
/// no later map compares with.
pub(super) fn write(env: &Env, record: &Record) -> io::Result<()> {
    let dir = dir(env);
    DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
    let mut all = records(env, &record.root);
    // The day's first record stays, so many looks a day leave one file.
    if all
        .last()
        .is_some_and(|(t, _)| t / 86_400 == record.time / 86_400)
    {
        return Ok(());
    }
    let file = dir.join(format!("{}{}.json", prefix(&record.root), record.time));
    let temp = dir.join(format!(".{}.tmp", std::process::id()));
    let _ = fs::remove_file(&temp);
    write_new(&temp, &serde_json::to_vec(record)?, 0o600)?;
    fs::rename(&temp, &file)?;
    // The newest one that is a week old is still wanted, older ones never.
    let week_old = all
        .iter()
        .filter(|(t, _)| t.saturating_add(WEEK) <= record.time)
        .count();
    for (_, old) in all.drain(..week_old.saturating_sub(1)) {
        fs::remove_file(old)?;
    }
    Ok(())
}
