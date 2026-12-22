#![allow(clippy::unwrap_used)]
use super::*;
use crate::history::{HistoryAction, read_history};
use crate::testing::FixtureTree;

const FS: &[u8] =
    b"30 1 0:28 / / rw - ext4 /dev/a rw\n31 1 0:40 / /mnt/storage rw - btrfs /dev/b rw\n";

/// The fixture's drives count only when the system says how full they are.
fn env_of(t: &FixtureTree) -> Env {
    let mut env = t.env();
    env.set_fs_space(Some((50, 100)));
    env
}

fn find(t: &FixtureTree, opts: &Options) -> DupeReport {
    dupes(&env_of(t), &Config::default(), SystemTime::now(), opts).unwrap()
}

fn opts() -> Options {
    Options {
        min: 100_000,
        limit: 50,
        of: None,
    }
}

fn names(r: &DupeReport) -> Vec<Vec<&str>> {
    r.groups
        .iter()
        .map(|g| g.copies.iter().map(|c| c.path.to_str().unwrap()).collect())
        .collect()
}

/// `n` bytes that differ from another call's only at the byte `odd`.
fn bytes(n: usize, odd: usize) -> Vec<u8> {
    let mut v: Vec<u8> = (0..n).map(|i| (i % 251) as u8).collect();
    v[odd] ^= 0xff;
    v
}

fn fixture() -> FixtureTree {
    let t = FixtureTree::new();
    t.write("proc/self/mountinfo", FS);
    let film = bytes(400_000, 0);
    t.write("home/user/Downloads/film.mkv", &film);
    t.write("home/user/stuff/film copy.mkv", &film);
    t.write("mnt/storage/film.mkv", &film);
    // Same size, same ends, other content in the middle.
    t.write("home/user/stuff/almost.mkv", &{
        let mut v = film.clone();
        v[200_000] ^= 0xff;
        v
    });
    let song = bytes(200_000, 1);
    t.write("mnt/storage/a/song.flac", &song);
    t.write("mnt/storage/b/song.flac", &song);
    // Apps' own, small, and in the trash: not listed.
    t.write("home/user/.app/film.mkv", &film);
    t.write("mnt/storage/.hidden/film.mkv", &film);
    t.write("home/user/one.txt", b"x");
    t.write("home/user/two.txt", b"x");
    t
}

#[test]
fn groups_only_files_with_the_same_bytes() {
    let t = fixture();
    let r = find(&t, &opts());
    assert_eq!(
        names(&r),
        [
            vec![
                "/home/user/Downloads/film.mkv",
                "/home/user/stuff/film copy.mkv",
                "/mnt/storage/film.mkv",
            ],
            vec!["/mnt/storage/a/song.flac", "/mnt/storage/b/song.flac"],
        ]
    );
    let film = &r.groups[0];
    assert_eq!(film.len, 400_000);
    assert_eq!(film.extra, 2 * film.copies[0].size);
    // One copy alone on the drive that could store it once.
    assert!(!film.can_share && film.share_saves == 0);
    assert!(film.copies[0].can_trash && !film.copies[2].can_trash);
    let song = &r.groups[1];
    assert!(song.can_share && song.share_saves == song.copies[0].size);
    assert_eq!(r.found, 2);
    assert_eq!(r.extra, film.extra + song.extra);
    let one = find(&t, &Options { limit: 1, ..opts() });
    assert_eq!((one.groups.len(), one.found), (1, 2));
}

#[test]
fn the_copies_of_one_file() {
    let t = fixture();
    let of = |p: &str| Options {
        of: Some(p.into()),
        ..opts()
    };
    let r = find(&t, &of("/mnt/storage/b/song.flac"));
    assert_eq!(r.groups.len(), 1);
    assert!(
        find(&t, &of("/home/user/stuff/almost.mkv"))
            .groups
            .is_empty()
    );
    let gone = dupes(
        &env_of(&t),
        &Config::default(),
        SystemTime::now(),
        &of("/home/user/nothing"),
    );
    assert!(gone.is_err());
}

#[test]
fn a_hard_link_is_not_a_second_copy() {
    let t = FixtureTree::new();
    let a = t.write("home/user/a.bin", &bytes(200_000, 0));
    fs::hard_link(&a, a.with_file_name("b.bin")).unwrap();
    assert!(find(&t, &opts()).groups.is_empty());
}

#[test]
fn a_copy_goes_to_the_trash_only_while_another_stays() {
    let t = fixture();
    let env = env_of(&t);
    let plan = |path: &str, keep: &str| {
        trash_plan(
            &env,
            &Config::default(),
            Path::new(path),
            Path::new(keep),
            false,
        )
        .map_err(|e| e.to_string())
    };
    let film = "/home/user/Downloads/film.mkv";
    let ok = plan(film, "/mnt/storage/film.mkv").unwrap();
    assert_eq!(ok.actions.len(), 1);
    assert_eq!(ok.actions[0].reason, "the same as /mnt/storage/film.mkv");
    assert_eq!(ok.kind.as_deref(), Some("dupes"));
    for (path, keep, says) in [
        (film, film, "the same file"),
        (film, "/home/user/stuff/almost.mkv", "not the same as"),
        (film, "/home/user/gone", "gone"),
        ("/mnt/storage/film.mkv", film, "outside your home folder"),
    ] {
        let e = plan(path, keep).unwrap_err();
        assert!(e.contains(says), "{e}");
    }
    t.write(
        "home/user/.local/share/Trash/files/film",
        &bytes(400_000, 0),
    );
    let e = plan(film, "/home/user/.local/share/Trash/files/film").unwrap_err();
    assert!(e.contains("in the trash itself"), "{e}");
    // A hard link of itself is no other copy either.
    let real = env.sys_path(Path::new(film));
    fs::hard_link(&real, real.with_file_name("link.mkv")).unwrap();
    assert!(plan(film, "/home/user/Downloads/link.mkv").is_err());
}

/// The test's own filesystem may or may not be able to share, so this checks
/// what holds either way: nothing changes in the files, and it is recorded.
#[test]
fn sharing_keeps_every_file_and_is_in_the_history() {
    let t = fixture();
    let env = env_of(&t);
    let cfg = Config::default();
    let r = find(&t, &opts());
    let done = share(&env, &cfg, &r.groups).unwrap();
    assert_eq!(done.results.len(), 1);
    let one = &done.results[0];
    assert_eq!(one.action.path, Path::new("/mnt/storage/b/song.flac"));
    assert_eq!(one.action.with, Path::new("/mnt/storage/a/song.flac"));
    assert_eq!(one.ok, one.error.is_none());
    for p in [&one.action.path, &one.action.with] {
        assert_eq!(fs::read(env.sys_path(p)).unwrap(), bytes(200_000, 1));
    }
    let (entries, _) = read_history(&env).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, HistoryAction::Share);
    assert_eq!(entries[0].batch, done.batch);
    assert_eq!(entries[0].id, one.history_id);
}

#[test]
fn protected_and_changed_files_are_left_alone() {
    let t = fixture();
    let env = env_of(&t);
    let r = find(&t, &opts());
    let cfg = Config {
        protect: vec!["/mnt/storage/b".into()],
        ..Config::default()
    };
    let done = share(&env, &cfg, &r.groups).unwrap();
    assert_eq!(
        done.results[0].error.as_deref(),
        Some("in a folder you protected")
    );
    t.write("mnt/storage/b/song.flac", b"new");
    let done = share(&env, &Config::default(), &r.groups).unwrap();
    assert_eq!(
        done.results[0].error.as_deref(),
        Some("it changed and is not the same any more")
    );
    assert_eq!(done.freed, 0);
}
