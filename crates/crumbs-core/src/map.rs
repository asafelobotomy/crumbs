//! Which folders take the space (`crumbs map`), and which grew since an
//! earlier look. Reads only, apart from its own records of folder sizes in
//! `~/.local/state/crumbs/folders`.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use rayon::prelude::*;
use serde::Serialize;

use crate::env::Env;
use crate::error::CoreError;
use crate::history::rfc3339;
use crate::mounts::mounts_at_or_below;

mod record;
use record::Record;

/// Folders from this size are listed.
pub const LISTED_FROM: u64 = 10 * 1024 * 1024;
/// Growth from this size is worth a line.
pub const GREW_FROM: u64 = 100 * 1024 * 1024;
/// At most this many lines about growth.
const GREW_LINES: usize = 12;
/// Levels walked; no path is longer.
const DEPTH: usize = 2048;

#[derive(Debug, Clone, Copy)]
pub struct MapOptions {
    /// Smallest folder listed.
    pub min: u64,
    /// At most this many folders, the biggest first.
    pub limit: usize,
}

impl Default for MapOptions {
    fn default() -> Self {
        MapOptions {
            min: LISTED_FROM,
            limit: 1500,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Folder {
    pub path: PathBuf,
    /// The space everything in it takes.
    pub size: u64,
    /// The part of `size` in files right in it, not in a folder below.
    pub files: u64,
    /// Its size in the earlier record; `None` when there is no record, and
    /// 0 for a folder that was not there or tiny.
    pub before: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FolderMap {
    /// The folder looked at; it comes first in `folders`.
    pub root: PathBuf,
    /// Biggest first. A folder's own parent is always listed too.
    pub folders: Vec<Folder>,
    /// When the earlier record was made, if there is one.
    pub since: Option<String>,
    /// The folders that grew most since then, by path: the innermost one
    /// that explains the growth.
    pub grew: Vec<PathBuf>,
    /// Folders that could not be read.
    pub unread: usize,
    pub min: u64,
}

#[derive(Default)]
struct Node {
    name: OsString,
    size: u64,
    files: u64,
    unread: usize,
    children: Vec<Node>,
}

/// A file with several names: the first folder by name that has it, and its
/// size. It counts there alone, so two looks agree.
type Links = Mutex<HashMap<(u64, u64), (PathBuf, u64)>>;

struct Walk {
    /// Real paths of what is mounted below the root: another drive.
    mounts: Vec<PathBuf>,
    links: Links,
}

impl Walk {
    fn node(&self, real: &Path, below: &Path, name: OsString, depth: usize) -> Node {
        let mut node = Node {
            name,
            ..Node::default()
        };
        let Ok(entries) = fs::read_dir(real) else {
            node.unread = 1;
            return node;
        };
        let mut dirs = Vec::new();
        for e in entries.flatten() {
            let Ok(m) = e.metadata() else { continue };
            let bytes = m.blocks().saturating_mul(512);
            if m.is_dir() {
                dirs.push(e.file_name());
            } else if m.nlink() > 1 {
                let mut links = self.links.lock().unwrap_or_else(|p| p.into_inner());
                let at = links
                    .entry((m.dev(), m.ino()))
                    .or_insert_with(|| (below.to_path_buf(), bytes));
                if below < at.0.as_path() {
                    at.0 = below.to_path_buf();
                }
            } else {
                node.files += bytes;
            }
        }
        node.size = node.files;
        let Some(depth) = depth.checked_sub(1) else {
            return node;
        };
        node.children = dirs
            .into_par_iter()
            .filter(|name| !self.mounts.contains(&real.join(name)))
            .map(|name| self.node(&real.join(&name), &below.join(&name), name, depth))
            .collect();
        node.size += node.children.iter().map(|c| c.size).sum::<u64>();
        node.unread += node.children.iter().map(|c| c.unread).sum::<usize>();
        node
    }
}

/// Adds `bytes` of files in the folder at `below` to it and all above it.
fn add(root: &mut Node, below: &Path, bytes: u64) {
    let mut node = root;
    node.size += bytes;
    for name in below {
        let Some(next) = node.children.iter_mut().find(|c| c.name == name) else {
            return;
        };
        node = next;
        node.size += bytes;
    }
    node.files += bytes;
}

/// Every folder of `node` of at least `min`, with its path.
fn flatten(node: &Node, path: PathBuf, min: u64, out: &mut Vec<Folder>) {
    for c in node.children.iter().filter(|c| c.size >= min) {
        flatten(c, path.join(&c.name), min, out);
    }
    out.push(Folder {
        path,
        size: node.size,
        files: node.files,
        before: None,
    });
}

/// The innermost folders that explain what grew: those where most of the
/// growth is not in folders below that have a line's worth of their own.
fn grew(folders: &[Folder], root: &Path) -> Vec<PathBuf> {
    let growth = |f: &Folder| f.size.saturating_sub(f.before.unwrap_or(f.size));
    let mut explained: HashMap<&Path, u64> = HashMap::new();
    for f in folders {
        if let Some(parent) = f.path.parent().filter(|_| f.path != root) {
            let by = growth(f);
            *explained.entry(parent).or_default() += if by >= GREW_FROM { by } else { 0 };
        }
    }
    let mut out: Vec<(u64, &Path)> = folders
        .iter()
        .map(|f| (growth(f), f.path.as_path()))
        .filter(|(by, path)| {
            let inner = explained.get(path).copied().unwrap_or(0);
            *by >= GREW_FROM && inner <= by / 2
        })
        .collect();
    out.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    // A folder already explained by a bigger line above is left out.
    let mut lines: Vec<PathBuf> = Vec::new();
    for (_, path) in out {
        if lines.len() < GREW_LINES && !lines.iter().any(|l| path.starts_with(l)) {
            lines.push(path.to_path_buf());
        }
    }
    lines
}

/// The folders at and below the in-system folder `root` that take most, and
/// how they compare with the record from about a week ago. Writes today's
/// record. What is mounted below `root` is left out.
pub fn folder_map(
    env: &Env,
    root: &Path,
    now: SystemTime,
    opts: MapOptions,
) -> Result<FolderMap, CoreError> {
    let bad = |message: &str| CoreError::File {
        path: root.to_path_buf(),
        message: message.into(),
    };
    let real = env.sys_path(root);
    if !fs::symlink_metadata(&real).is_ok_and(|m| m.is_dir()) {
        return Err(bad("not a folder"));
    }
    fs::read_dir(&real).map_err(|e| bad(&e.to_string()))?;
    let walk = Walk {
        mounts: mounts_at_or_below(env, root)?
            .iter()
            .filter(|m| *m != root)
            .map(|m| env.sys_path(m))
            .collect(),
        links: Mutex::default(),
    };
    let mut tree = walk.node(&real, Path::new(""), OsString::new(), DEPTH);
    let links = walk.links.into_inner().unwrap_or_else(|p| p.into_inner());
    for (below, bytes) in links.into_values() {
        add(&mut tree, &below, bytes);
    }

    let mut folders = Vec::new();
    flatten(&tree, root.to_path_buf(), record::FROM, &mut folders);
    // Biggest first, a folder before what is in it.
    folders.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.path.cmp(&b.path)));
    let earlier = record::earlier(env, root, now);
    if let Some(earlier) = &earlier {
        for f in &mut folders {
            f.before = earlier.size(root, &f.path);
        }
    }
    let _ = record::write(env, &Record::new(root, now, &folders));

    let grew = grew(&folders, root);
    let mut listed = 0;
    // Kept whole up to the limit: a parent is at least as big as what is in
    // it, so it is always there before.
    folders.retain(|f| {
        listed += usize::from(f.size >= opts.min || f.path == root);
        (f.size >= opts.min && listed <= opts.limit) || f.path == root
    });
    Ok(FolderMap {
        root: root.to_path_buf(),
        folders,
        since: earlier.and_then(|r| rfc3339(r.time())),
        grew,
        unread: tree.unread,
        min: opts.min,
    })
}

#[cfg(test)]
mod tests;
