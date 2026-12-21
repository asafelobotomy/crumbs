#![allow(clippy::unwrap_used)]
use super::*;
use crate::bloat::{ScanContext, scan_all};
use crate::inventory::Inventory;
use crate::testing::{FakeRunner, FixtureTree};
use std::fs::{File, FileTimes, Permissions};
use std::os::unix::fs::PermissionsExt;

const DAY: Duration = Duration::from_secs(86_400);

/// What upkeep takes when everything in the fixture was made `days` days
/// ago (a change time cannot be set, so the clock moves instead).
fn picked(t: &FixtureTree, cfg: &Config, days: u32) -> Vec<String> {
    let env = t.env();
    let inv = Inventory {
        apps: vec![],
        statuses: vec![],
        errors: vec![],
        owned: Default::default(),
    };
    let now = SystemTime::now() + DAY * days + Duration::from_secs(60);
    let cx = ScanContext {
        env: &env,
        cfg,
        inv: &inv,
        runner: &FakeRunner::new(),
        now,
    };
    let items = scan_all(&cx, &categories(cfg)).categories;
    let items = items.into_iter().flat_map(|c| c.items).collect();
    pick(&env, cfg, now, items)
        .iter()
        .map(|i| i.path.as_ref().unwrap().display().to_string())
        .collect()
}

fn mounted(t: &FixtureTree, option: &str) {
    let line = format!("30 1 0:28 / / rw,{option} - btrfs /dev/a rw\n");
    t.write("proc/self/mountinfo", line.as_bytes());
}

fn fixture() -> FixtureTree {
    let t = FixtureTree::new();
    mounted(&t, "relatime");
    let trash = "home/user/.local/share/Trash";
    t.write(&format!("{trash}/files/old"), b"x");
    t.write(
        &format!("{trash}/info/old.trashinfo"),
        b"[Trash Info]\nPath=/home/user/old\nDeletionDate=2020-01-01T00:00:00\n",
    );
    // No record of when it went there.
    t.write(&format!("{trash}/files/unknown"), b"x");
    for dir in ["", "/files", "/info"] {
        let dir = t.mkdir(&format!("{trash}{dir}"));
        fs::set_permissions(dir, Permissions::from_mode(0o700)).unwrap();
    }
    t.write("home/user/.cache/app/a/b", b"x");
    t.write("home/user/.cache/project/.git/HEAD", b"ref");
    t.write("home/user/.cache/project/main.c", b"mine");
    t.write("home/user/.cache/huggingface/hub/x", b"x");
    t
}

const OLD: &str = "/home/user/.local/share/Trash/files/old";
const APP: &str = "/home/user/.cache/app";

#[test]
fn old_trash_goes_first_and_unused_caches_later() {
    let t = fixture();
    let cfg = Config::default();
    assert!(picked(&t, &cfg, 29).is_empty());
    assert_eq!(picked(&t, &cfg, 30), [OLD]);
    assert_eq!(picked(&t, &cfg, 89), [OLD]);
    // Never the git project or the AI models, whatever their age.
    let mut both = picked(&t, &cfg, 90);
    both.sort();
    assert_eq!(both, [APP, OLD]);
    let mine = Config {
        upkeep_trash_days: 400,
        upkeep_cache_days: 10,
        ..Config::default()
    };
    assert_eq!(picked(&t, &mine, 10), [APP]);
}

#[test]
fn a_cache_with_one_file_opened_lately_stays() {
    let t = fixture();
    let file = File::open(t.env().sys_path(Path::new("/home/user/.cache/app/a/b"))).unwrap();
    let soon = SystemTime::now() + DAY * 80;
    file.set_times(FileTimes::new().set_accessed(soon)).unwrap();
    assert_eq!(picked(&t, &Config::default(), 100), [OLD]);
}

#[test]
fn caches_stay_on_a_drive_that_does_not_record_opening() {
    let t = fixture();
    mounted(&t, "noatime");
    assert_eq!(picked(&t, &Config::default(), 400), [OLD]);
    fs::remove_file(t.env().sys_path(Path::new("/proc/self/mountinfo"))).unwrap();
    assert_eq!(picked(&t, &Config::default(), 400), [OLD]);
}

#[test]
fn a_switched_off_or_excluded_cache_stays() {
    let t = fixture();
    let off = Config {
        categories_off: vec![Category::Cache],
        ..Config::default()
    };
    assert_eq!(picked(&t, &off, 100), [OLD]);
    let excluded = Config {
        exclude: vec!["/home/user/.cache/app".into()],
        ..Config::default()
    };
    assert_eq!(picked(&t, &excluded, 100), [OLD]);
}
