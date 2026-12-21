//! `agent-history`: old sessions of coding agents (Claude Code, Codex).
//! Off unless named or switched on: they are your own conversations. Only
//! sessions, one item each; never settings, memory or sign-ins.

use std::fs;
use std::path::{Path, PathBuf};

use super::cache::new_item;
use super::temp::last_change;
use super::{BloatItem, Category, ScanContext, Scanner};
use crate::error::CoreError;

pub struct AgentHistoryScanner;

/// The entries of the in-system folder `dir`, sorted, symlinks left out;
/// none when it is itself a symlink.
fn entries(cx: &ScanContext, dir: &Path) -> Vec<(PathBuf, bool)> {
    let real = cx.env.sys_path(dir);
    if !fs::symlink_metadata(&real).is_ok_and(|m| m.is_dir()) {
        return Vec::new();
    }
    let mut out: Vec<(PathBuf, bool)> = fs::read_dir(&real)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let t = e.file_type().ok()?;
            (t.is_dir() || t.is_file()).then(|| (dir.join(e.file_name()), t.is_dir()))
        })
        .collect();
    out.sort();
    out
}

fn dirs(cx: &ScanContext, dir: &Path) -> Vec<PathBuf> {
    entries(cx, dir)
        .into_iter()
        .filter_map(|(p, is_dir)| is_dir.then_some(p))
        .collect()
}

fn name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Claude Code names a session, and all that belongs to it, by a UUID.
fn is_uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}

/// Days since the entry at the in-system `path`, or anything in it (three
/// levels down), last changed; `None` when that cannot be read.
fn age_days(cx: &ScanContext, path: &Path) -> Option<u64> {
    fn newest(real: &Path, depth: usize) -> Option<std::time::SystemTime> {
        let meta = fs::symlink_metadata(real).ok()?;
        let mut t = last_change(&meta)?;
        if meta.is_dir() && depth > 0 {
            for e in fs::read_dir(real).ok()?.flatten() {
                t = t.max(newest(&e.path(), depth - 1)?);
            }
        }
        Some(t)
    }
    let t = newest(&cx.env.sys_path(path), 3)?;
    Some(cx.now.duration_since(t).map_or(0, |d| d.as_secs() / 86_400))
}

/// `(what it belongs to, path)` of every session kept in the home folder.
fn sessions(cx: &ScanContext) -> Vec<(String, PathBuf)> {
    let home = cx.env.unsys(&cx.env.home);
    let mut out = Vec::new();
    for base in dirs(cx, &home) {
        let folder = name(&base);
        // `~/.claude`, and copies of it beside it for a second account.
        if folder.starts_with(".claude") {
            for project in dirs(cx, &base.join("projects")) {
                for (p, is_dir) in entries(cx, &project) {
                    let n = name(&p);
                    let id = if is_dir {
                        Some(n.as_str())
                    } else {
                        n.strip_suffix(".jsonl")
                    };
                    if id.is_some_and(|id| is_uuid(id) || id.starts_with("agent-")) {
                        out.push((
                            format!("Claude Code: {}", name(&project).trim_start_matches('-')),
                            p,
                        ));
                    }
                }
            }
            for (sub, what) in [
                ("file-history", "Claude Code: file history"),
                ("debug", "Claude Code: debug log"),
            ] {
                for (p, _) in entries(cx, &base.join(sub)) {
                    if is_uuid(name(&p).trim_end_matches(".txt")) {
                        out.push((what.into(), p));
                    }
                }
            }
        }
    }
    let codex = home.join(".codex");
    for year in dirs(cx, &codex.join("sessions")) {
        for month in dirs(cx, &year) {
            for day in dirs(cx, &month) {
                out.push((
                    format!("Codex: {}-{}-{}", name(&year), name(&month), name(&day)),
                    day,
                ));
            }
        }
    }
    for (p, is_dir) in entries(cx, &codex.join("archived_sessions")) {
        if !is_dir {
            out.push(("Codex: archived session".into(), p));
        }
    }
    out
}

impl Scanner for AgentHistoryScanner {
    fn category(&self) -> Category {
        Category::AgentHistory
    }

    fn scan(&self, cx: &ScanContext) -> Result<Vec<BloatItem>, CoreError> {
        Ok(sessions(cx)
            .into_iter()
            .filter_map(|(label, path)| {
                let days = age_days(cx, &path)?;
                if days < cx.cfg.history_age_days {
                    return None;
                }
                let mut item = new_item(cx, Category::AgentHistory, path, label, false)?;
                item.note = Some(format!("last used {days} days ago"));
                Some(item)
            })
            .collect())
    }
}
