//! Package build trees in the home folder, for `aur-build`: what bindaru and
//! Bindle build from (one item per package), and what `makepkg` leaves in
//! `~/aur`, the folder most people build in by hand.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::cache::new_item;
use super::temp::last_change;
use super::{BloatItem, Category, ItemAction, ScanContext};
use crate::executor::{process_using, process_working_in};

/// `(tool, folder in the cache dir, its build trees)`.
const TOOLS: [(&str, &str, &str); 2] =
    [("bindaru", "bindaru", "build"), ("Bindle", "bindle", "aur")];

/// Bindle's copy of the Arch installer, for a factory restore.
const BINDLE_RESTORE: &str = "restore";

const REBUILT: &str = "deleted permanently; built again when the package updates";

/// Whether the cache folder `name` holds build trees listed here, so that
/// `cache` lists its other folders one by one instead of the whole.
pub(super) fn builds_in(cx: &ScanContext, cache: &Path, name: &str) -> bool {
    TOOLS.iter().any(|(_, dir, trees)| {
        *dir == name && is_dir(&cx.env.sys_path(&cache.join(dir).join(trees)))
    })
}

fn is_dir(real: &Path) -> bool {
    fs::symlink_metadata(real).is_ok_and(|m| m.is_dir())
}

/// The names in the in-system directory `dir`, sorted; nothing when it is a
/// symlink or cannot be read.
fn children(cx: &ScanContext, dir: &Path) -> Vec<PathBuf> {
    let real = cx.env.sys_path(dir);
    if !is_dir(&real) {
        return Vec::new();
    }
    let mut out: Vec<PathBuf> = fs::read_dir(&real)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file() || t.is_dir()))
        .map(|e| dir.join(e.file_name()))
        .collect();
    out.sort();
    out
}

fn name_of(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Holds `item` back while a process works in it or uses a file of it.
fn hold_if_used(cx: &ScanContext, item: &mut BloatItem) {
    let Some(path) = item.path.clone() else {
        return;
    };
    if let Some((pid, comm)) =
        process_working_in(cx.env, &path).or_else(|| process_using(cx.env, &path))
    {
        item.preselected = false;
        item.note = Some(format!("in use by {comm} (pid {pid})"));
    }
}

/// The `cache` items of the tools' folders other than their build trees.
pub(super) fn other_caches(cx: &ScanContext, cache: &Path) -> Vec<BloatItem> {
    let mut out = Vec::new();
    for (tool, dir, trees) in TOOLS {
        if !builds_in(cx, cache, dir) {
            continue;
        }
        for path in children(cx, &cache.join(dir)) {
            let name = name_of(&path);
            if name == trees {
                continue;
            }
            let label = format!("{tool}: {name}");
            let Some(mut item) = new_item(cx, Category::Cache, path, label, true) else {
                continue;
            };
            if dir == "bindle" && name == BINDLE_RESTORE {
                item.preselected = false;
                item.note = Some(
                    "the Arch installer kept for a factory restore; downloaded again when needed"
                        .into(),
                );
            }
            hold_if_used(cx, &mut item);
            out.push(item);
        }
    }
    out
}

/// The `aur-build` items in the home folder.
pub(super) fn scan(cx: &ScanContext) -> Vec<BloatItem> {
    let mut out = Vec::new();
    let cache = cx.env.unsys(&cx.env.cache_home);
    for (tool, dir, trees) in TOOLS {
        for path in children(cx, &cache.join(dir).join(trees)) {
            let label = format!("{} (built by {tool})", name_of(&path));
            push(cx, &mut out, path, label, REBUILT.into(), true);
        }
    }
    for tree in children(cx, &cx.env.unsys(&cx.env.home).join("aur")) {
        if !cx.env.sys_path(&tree.join("PKGBUILD")).is_file() {
            continue;
        }
        let package = name_of(&tree);
        for path in children(cx, &tree) {
            let name = name_of(&path);
            // `src` and `pkg` are makepkg's own; anything else is yours.
            if (name == "src" || name == "pkg") && is_dir(&cx.env.sys_path(&path)) {
                let recent = changed_within(cx, &path, cx.cfg.build_age_days);
                let note = if recent {
                    format!("built in the last {} days", cx.cfg.build_age_days)
                } else {
                    REBUILT.into()
                };
                push(
                    cx,
                    &mut out,
                    path,
                    format!("{package}: {name}"),
                    note,
                    !recent,
                );
            } else if name.contains(".pkg.tar") && !name.ends_with(".sig") {
                let note = "a package you built; keep it if you may go back to it".into();
                push(
                    cx,
                    &mut out,
                    path,
                    format!("{package}: {name}"),
                    note,
                    false,
                );
            }
        }
    }
    out
}

fn push(
    cx: &ScanContext,
    out: &mut Vec<BloatItem>,
    path: PathBuf,
    label: String,
    note: String,
    preselected: bool,
) {
    let Some(mut item) = new_item(cx, Category::AurBuild, path, label, true) else {
        return;
    };
    // Build trees are deleted for good, as pamac's are.
    item.action = ItemAction::Delete;
    item.preselected = preselected;
    item.note = Some(note);
    hold_if_used(cx, &mut item);
    out.push(item);
}

/// Whether the folder at `path` or something directly in it changed within
/// `days`. Fails closed: what cannot be read counts as changed.
fn changed_within(cx: &ScanContext, path: &Path, days: u64) -> bool {
    let age = Duration::from_secs(days.saturating_mul(86_400));
    let recent = |m: &fs::Metadata| {
        last_change(m)
            .is_none_or(|t| cx.now.duration_since(t).is_ok_and(|a| a <= age) || t > cx.now)
    };
    let real = cx.env.sys_path(path);
    let Ok(top) = fs::symlink_metadata(&real) else {
        return true;
    };
    if recent(&top) {
        return true;
    }
    // makepkg leaves `pkg` unlistable (0311); its own change time decides.
    fs::read_dir(&real).is_ok_and(|rd| {
        rd.flatten()
            .any(|e| e.metadata().map_or(true, |m| recent(&m)))
    })
}
