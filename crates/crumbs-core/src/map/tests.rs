#![allow(clippy::unwrap_used)]
use super::*;
use crate::testing::FixtureTree;
use std::time::Duration;

const MIB: usize = 1024 * 1024;
const HOME: &str = "/home/user";

fn fixture() -> FixtureTree {
    let t = FixtureTree::new();
    t.write(
        "proc/self/mountinfo",
        b"30 1 0:28 / / rw - btrfs /dev/a rw\n31 1 0:40 / /home/user/usb rw - ext4 /dev/b rw\n",
    );
    t.write("home/user/games/a/data", &vec![1u8; 30 * MIB]);
    t.write("home/user/games/b/data", &vec![1u8; 12 * MIB]);
    t.write("home/user/games/list", &vec![1u8; 2 * MIB]);
    t.write("home/user/small/x", &vec![1u8; 2 * MIB]);
    t.write("home/user/usb/film", &vec![1u8; 20 * MIB]);
    t
}

fn look(t: &FixtureTree, days: u64) -> FolderMap {
    let now = start() + Duration::from_secs(days * 86_400);
    folder_map(&t.env(), Path::new(HOME), now, MapOptions::default()).unwrap()
}

/// Some day in 2026.
fn start() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_790_000_000)
}

fn mib(bytes: u64) -> u64 {
    bytes / MIB as u64
}

#[test]
fn the_biggest_folders_first_without_other_drives() {
    let t = fixture();
    let m = look(&t, 0);
    let got: Vec<_> = m
        .folders
        .iter()
        .map(|f| (f.path.to_str().unwrap(), mib(f.size), mib(f.files)))
        .collect();
    assert_eq!(
        got,
        [
            ("/home/user", 46, 0),
            ("/home/user/games", 44, 2),
            ("/home/user/games/a", 30, 30),
            ("/home/user/games/b", 12, 12),
        ]
    );
    assert_eq!(m.since, None);
    assert!(m.folders.iter().all(|f| f.before.is_none()) && m.grew.is_empty());
    let one = MapOptions {
        limit: 2,
        ..MapOptions::default()
    };
    let m = folder_map(&t.env(), Path::new(HOME), start(), one).unwrap();
    assert_eq!(m.folders.len(), 2);
}

#[test]
fn a_file_with_two_names_counts_once_in_the_same_place() {
    let t = fixture();
    let a = t.env().sys_path(Path::new("/home/user/games/b/data"));
    let dir = t.mkdir("home/user/games/a/z");
    fs::hard_link(&a, dir.join("same")).unwrap();
    for _ in 0..5 {
        let m = look(&t, 0);
        assert_eq!(mib(m.folders[0].size), 46);
        let z = m.folders.iter().find(|f| f.path.ends_with("a/z")).unwrap();
        assert_eq!((mib(z.size), mib(z.files)), (12, 12));
        assert!(!m.folders.iter().any(|f| f.path.ends_with("games/b")));
    }
}

#[test]
fn says_what_grew_since_about_a_week_ago() {
    let t = fixture();
    look(&t, 0);
    // The same day: nothing to compare with yet.
    assert_eq!(look(&t, 0).since, None);
    t.write("home/user/games/new/data", &vec![1u8; 120 * MIB]);
    let m = look(&t, 2);
    assert_eq!(m.since, rfc3339(start()));
    assert_eq!(m.grew, [Path::new("/home/user/games/new")]);
    let before = |m: &FolderMap, end: &str| {
        let f = m.folders.iter().find(|f| f.path.ends_with(end)).unwrap();
        f.before.map(mib)
    };
    assert_eq!(before(&m, "games/a"), Some(30));
    assert_eq!(before(&m, "games/new"), Some(0));
    // Day 9 compares with day 2, a week before, not with day 0.
    let m = look(&t, 9);
    assert_eq!(m.since, rfc3339(start() + Duration::from_secs(2 * 86_400)));
    assert!(m.grew.is_empty());
    assert_eq!(before(&m, "games/new"), Some(120));
    // Day 0 is of no more use, and was removed.
    let kept = fs::read_dir(t.env().state_home.join("crumbs/folders")).unwrap();
    assert_eq!(kept.count(), 2);
}

#[test]
fn growth_is_told_where_it_happened() {
    let folder = |path: &str, size: u64, before: u64| Folder {
        path: path.into(),
        size: size * GREW_FROM,
        files: 0,
        before: Some(before * GREW_FROM),
    };
    let list = [
        folder("/h", 20, 5),
        folder("/h/x", 14, 4),
        folder("/h/x/1", 5, 1),
        folder("/h/x/2", 6, 2),
        folder("/h/y", 5, 0),
        folder("/h/y/z", 5, 0),
        folder("/h/shrank", 1, 9),
    ];
    // Home itself grew in two places; naming it says nothing new.
    assert_eq!(
        grew(&list, Path::new("/h")),
        ["/h/y/z", "/h/x/1", "/h/x/2"].map(Path::new)
    );
    // Spread over folders too small for a line each, it is their parent's.
    let small = |n: u64| Folder {
        size: GREW_FROM / 2,
        before: Some(0),
        ..folder(&format!("/h/many/{n}"), 0, 0)
    };
    let mut list = vec![folder("/h", 3, 0), folder("/h/many", 3, 0)];
    list.extend((0..6).map(small));
    assert_eq!(grew(&list, Path::new("/h")), [Path::new("/h/many")]);
}

#[test]
fn only_a_readable_folder_can_be_looked_at() {
    let t = fixture();
    for path in ["/home/user/nothing", "/home/user/games/list"] {
        let r = folder_map(&t.env(), Path::new(path), start(), MapOptions::default());
        assert!(r.is_err());
    }
}
