//! What can go from a Cargo `target` folder that is still in use: a
//! profile not built for a while, and, on their own, the parts of a recent
//! one. The rest of `build-output` is in [`super::build`].

use std::fs;
use std::path::Path;

use super::build::{changed_text, last_changed_days};
use super::cache::new_item;
use super::{BloatItem, Category, ScanContext};

/// The parts of a recently built profile offered on their own, with what
/// each is.
const PARTS: [(&str, &str); 4] = [
    (
        "incremental",
        "makes the next build faster; safe to delete by itself",
    ),
    (
        "deps",
        "compiled dependencies; the next build compiles them again",
    ),
    (
        "build",
        "what build scripts made; the next build runs them again",
    ),
    ("examples", "compiled examples"),
];

fn is_dir(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.is_dir())
}

fn subdirs(real: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(real)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    v.sort();
    v
}

/// The items `target`, an item for a whole Cargo `target` folder, is split
/// into; `None` when it holds no profile (another tool's `target`).
pub(super) fn parts(cx: &ScanContext, target: &BloatItem) -> Option<Vec<BloatItem>> {
    let top = target.path.as_ref()?;
    if top.file_name()? != "target" {
        return None;
    }
    let real = |rel: &str| cx.env.sys_path(&top.join(rel));
    let is_profile = |rel: &str| is_dir(&real(rel).join(".fingerprint"));
    // `debug`, `release`, and the same below a target triple.
    let mut dirs: Vec<(String, bool)> = Vec::new();
    for name in subdirs(&cx.env.sys_path(top)) {
        let inner: Vec<String> = if is_profile(&name) {
            Vec::new()
        } else {
            subdirs(&real(&name))
                .into_iter()
                .map(|s| format!("{name}/{s}"))
                .filter(|rel| is_profile(rel))
                .collect()
        };
        if inner.is_empty() {
            let profile = is_profile(&name);
            dirs.push((name, profile));
        } else {
            dirs.extend(inner.into_iter().map(|rel| (rel, true)));
        }
    }
    if !dirs.iter().any(|(_, profile)| *profile) {
        return None;
    }
    let mut out = Vec::new();
    let mut push = |rel: &str, preselected: bool, note: String| {
        if let Some(mut item) = new_item(
            cx,
            Category::BuildOutput,
            top.join(rel),
            format!("{}/{rel}", target.label),
            true,
        ) {
            item.preselected = preselected;
            item.note = Some(note);
            out.push(item);
        }
    };
    for (rel, profile) in dirs {
        let days = last_changed_days(&real(&rel), cx.now);
        if days >= cx.cfg.build_age_days || !profile {
            push(&rel, days >= cx.cfg.build_age_days, changed_text(days));
            continue;
        }
        for (part, what) in PARTS {
            let sub = format!("{rel}/{part}");
            if is_dir(&real(&sub)) {
                push(&sub, false, format!("{what}; {}", changed_text(days)));
            }
        }
    }
    Some(out)
}
