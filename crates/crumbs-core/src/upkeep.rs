//! What `crumbs upkeep` removes without asking each time, once it is
//! switched on: what has been in the trash for a while, and caches nothing
//! has used for longer. Never more than `clean` would take unasked, apart
//! from the trash.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::bloat::temp::last_change;
use crate::bloat::{BloatItem, Category};
use crate::config::Config;
use crate::env::Env;
use crate::mounts::mount_fs;
use crate::safety::Scope;

/// The caches an app makes again by itself when it is used.
pub const CACHES: [Category; 4] = [
    Category::Cache,
    Category::Thumbnails,
    Category::BrowserCache,
    Category::AppCache,
];

/// Levels looked at in a cache; a deeper one counts as used.
const DEPTH: usize = 64;

/// The categories upkeep scans: the trash, and the caches you left on.
pub fn categories(cfg: &Config) -> Vec<Category> {
    Category::ALL
        .into_iter()
        .filter(|c| *c == Category::Trash || (CACHES.contains(c) && cfg.enabled(*c)))
        .collect()
}

fn older(now: SystemTime, then: SystemTime, days: u64) -> bool {
    let limit = Duration::from_secs(days.saturating_mul(86_400));
    now.duration_since(then).is_ok_and(|age| age >= limit)
}

/// Whether nothing at or below the real `path` was changed, and no file in
/// it opened, in the last `days` days. Anything unreadable counts as used.
/// A folder's own access time says nothing: looking at it sets it.
fn unused(path: &Path, now: SystemTime, days: u64, depth: usize) -> bool {
    let Ok(m) = fs::symlink_metadata(path) else {
        return false;
    };
    let changed = |m: &fs::Metadata| last_change(m).is_some_and(|t| older(now, t, days));
    if !changed(&m) {
        return false;
    }
    if !m.is_dir() {
        let opened = UNIX_EPOCH + Duration::from_secs(u64::try_from(m.atime()).unwrap_or(0));
        return older(now, opened, days);
    }
    let Some(depth) = depth.checked_sub(1) else {
        return false;
    };
    fs::read_dir(path).is_ok_and(|mut entries| {
        entries.all(|e| e.is_ok_and(|e| unused(&e.path(), now, days, depth)))
    })
}

/// Whether the drive holding `in_system` records when a file is opened. One
/// mounted with `noatime` does not, so nothing tells a cache read every day
/// from one nobody needs; and neither does a mount that cannot be read.
pub fn records_use(env: &Env, in_system: &Path) -> bool {
    fs::canonicalize(env.sys_path(in_system))
        .ok()
        .and_then(|real| mount_fs(env, &env.unsys(&real)))
        .is_some_and(|m| m.options.iter().all(|o| o != "noatime"))
}

/// When the entry went to the trash: its `.trashinfo` is written then.
/// `None` without one, so such an entry stays.
fn trashed_at(env: &Env, item: &BloatItem) -> Option<SystemTime> {
    let info = item
        .extra_paths
        .iter()
        .map(|(p, _)| p)
        .chain(&item.path)
        .find(|p| p.extension().is_some_and(|e| e == "trashinfo"))?;
    last_change(&fs::symlink_metadata(env.sys_path(info)).ok()?)
}

/// Whether upkeep removes the scanned `item` now.
fn due(env: &Env, cfg: &Config, now: SystemTime, item: &BloatItem) -> bool {
    if item.category == Category::Trash {
        // What only root can delete waits for you.
        return matches!(item.scope, Scope::HomeTrash | Scope::DriveTrash)
            && item.note.is_none()
            && trashed_at(env, item).is_some_and(|t| older(now, t, cfg.upkeep_trash_days));
    }
    CACHES.contains(&item.category)
        && item.scope == Scope::Home
        && item.preselected
        && item.rebuildable
        && item.path.as_ref().is_some_and(|p| {
            records_use(env, p) && unused(&env.sys_path(p), now, cfg.upkeep_cache_days, DEPTH)
        })
}

/// The scanned items upkeep removes now.
pub fn pick(env: &Env, cfg: &Config, now: SystemTime, items: Vec<BloatItem>) -> Vec<BloatItem> {
    items
        .into_iter()
        .filter(|i| due(env, cfg, now, i))
        .collect()
}

#[cfg(test)]
mod tests;
