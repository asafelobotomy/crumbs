//! `ai-models`: what Hugging Face's cache keeps that nothing points at any
//! more, the same as `hf cache prune` removes: older versions of a model
//! that a newer download replaced, and downloads that never finished. The
//! current version of a model is never listed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use super::cache::new_item;
use super::temp::last_change;
use super::{BloatItem, Category, ScanContext, Scanner};
use crate::error::CoreError;
use crate::safety::{Scope, fingerprint, is_allowed_target};
use crate::size::disk_usage;

pub struct AiModelsScanner;

/// A download this young may still be running.
const FRESH_SECS: u64 = 86_400;

const OLD_NOTE: &str =
    "not the current version any more; a program that asks for exactly this one downloads it again";

/// The real entries of `dir`: `(name, is a folder)`, links left out.
fn entries(dir: &Path) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let t = e.file_type().ok()?;
            let name = e.file_name().into_string().ok()?;
            (t.is_dir() || t.is_file()).then_some((name, t.is_dir()))
        })
        .collect();
    out.sort();
    out
}

/// The versions the files under `refs` name (`refs/main`, `refs/pr/1`), or
/// `None` when one cannot be read: then nothing is known to be old.
fn current(refs: &Path, depth: usize, out: &mut BTreeSet<String>) -> Option<()> {
    if fs::symlink_metadata(refs).is_err() {
        return Some(());
    }
    for e in fs::read_dir(refs).ok()? {
        let e = e.ok()?;
        if e.file_type().ok()?.is_dir() {
            current(&e.path(), depth.checked_sub(1)?, out)?;
        } else {
            out.insert(fs::read_to_string(e.path()).ok()?.trim().to_string());
        }
    }
    Some(())
}

/// The names of the blobs the links under the version folder `dir` point
/// at; `None` when part of it cannot be read.
fn blobs_of(dir: &Path, depth: usize, out: &mut BTreeSet<String>) -> Option<()> {
    for e in fs::read_dir(dir).ok()? {
        let e = e.ok()?;
        let t = e.file_type().ok()?;
        if t.is_symlink() {
            let to = fs::read_link(e.path()).ok()?;
            out.insert(to.file_name()?.to_str()?.to_string());
        } else if t.is_dir() {
            blobs_of(&e.path(), depth.checked_sub(1)?, out)?;
        }
    }
    Some(())
}

/// `models--org--name` as `org/name`.
fn repo_name(folder: &str) -> Option<String> {
    ["models--", "datasets--", "spaces--"]
        .iter()
        .find_map(|p| folder.strip_prefix(p))
        .map(|rest| rest.replace("--", "/"))
}

/// The replaced versions of the repository at the real folder `repo`: their
/// folders, and the blobs only they use. `None` when it cannot be read or has
/// no current version.
fn replaced(repo: &Path) -> Option<(Vec<String>, BTreeSet<String>)> {
    let mut wanted = BTreeSet::new();
    current(&repo.join("refs"), 4, &mut wanted)?;
    let mut used: BTreeMap<bool, BTreeSet<String>> = BTreeMap::new();
    let mut old = Vec::new();
    for (rev, is_dir) in entries(&repo.join("snapshots")) {
        if !is_dir {
            continue;
        }
        let keep = wanted.contains(&rev);
        let blobs = used.entry(keep).or_default();
        blobs_of(&repo.join("snapshots").join(&rev), 12, blobs)?;
        if !keep {
            old.push(rev);
        }
    }
    // With no current version there is nothing newer: what is here was asked
    // for by its exact version.
    let kept = used.remove(&true)?;
    let mut only_old = used.remove(&false).unwrap_or_default();
    only_old.retain(|b| !kept.contains(b));
    Some((old, only_old))
}

fn old_versions(cx: &ScanContext, hub: &Path, folder: &str, name: &str) -> Option<BloatItem> {
    let repo = hub.join(folder);
    let real = cx.env.sys_path(&repo);
    let (old, blobs) = replaced(&real)?;
    let mut paths: Vec<PathBuf> = old.iter().map(|r| repo.join("snapshots").join(r)).collect();
    paths.extend(
        blobs
            .iter()
            .map(|b| repo.join("blobs").join(b))
            .filter(|b| fs::symlink_metadata(cx.env.sys_path(b)).is_ok_and(|m| m.is_file())),
    );
    let usage: Vec<_> = paths.iter().map(|p| disk_usage(cx.env, p)).collect();
    let mut paths = paths.into_iter();
    let what = match old.len() {
        1 => "an old version".into(),
        n => format!("{n} old versions"),
    };
    let label = format!("{name}: {what}");
    let mut item = new_item(cx, Category::AiModels, paths.next()?, label, false)?;
    for p in paths {
        if !is_allowed_target(cx.env, cx.cfg, Scope::Home, &p) {
            return None;
        }
        let fp = fingerprint(cx.env, &p).ok()?;
        item.extra_paths.push((p, fp));
    }
    item.size = Some(usage.iter().map(|u| u.bytes).sum());
    item.size_shared = usage.iter().map(|u| u.shared).sum();
    item.size_uncompressed = usage.iter().any(|u| u.uncompressed);
    item.preselected = false;
    item.note = Some(OLD_NOTE.into());
    Some(item)
}

fn unfinished(cx: &ScanContext, hub: &Path, folder: &str, name: &str) -> Vec<BloatItem> {
    let blobs = hub.join(folder).join("blobs");
    entries(&cx.env.sys_path(&blobs))
        .into_iter()
        .filter(|(n, is_dir)| !is_dir && n.ends_with(".incomplete"))
        .filter_map(|(n, _)| {
            let path = blobs.join(n);
            let changed = last_change(&fs::symlink_metadata(cx.env.sys_path(&path)).ok()?)?;
            let age = cx.now.duration_since(changed).ok()?.as_secs();
            if age < FRESH_SECS {
                return None;
            }
            let label = format!("{name}: a download that never finished");
            let mut item = new_item(cx, Category::AiModels, path, label, true)?;
            item.note = Some(format!("last changed {} days ago", age / 86_400));
            Some(item)
        })
        .collect()
}

impl Scanner for AiModelsScanner {
    fn category(&self) -> Category {
        Category::AiModels
    }

    fn scan(&self, cx: &ScanContext) -> Result<Vec<BloatItem>, CoreError> {
        let hub = cx.env.unsys(&cx.env.cache_home).join("huggingface/hub");
        let mut out = Vec::new();
        for (folder, is_dir) in entries(&cx.env.sys_path(&hub)) {
            let Some(name) = repo_name(&folder).filter(|_| is_dir) else {
                continue;
            };
            out.extend(old_versions(cx, &hub, &folder, &name));
            out.extend(unfinished(cx, &hub, &folder, &name));
        }
        Ok(out)
    }
}
