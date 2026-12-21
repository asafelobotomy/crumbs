#![allow(clippy::unwrap_used)]
use super::*;
use crate::testing::FixtureTree;

fn find(env: &Env, cfg: &Config, opts: &Options) -> BigReport {
    big_files(env, cfg, SystemTime::now(), opts)
}

fn opts() -> Options {
    Options {
        min: 100_000,
        unused_days: 0,
        limit: 50,
    }
}

fn fixture() -> FixtureTree {
    let t = FixtureTree::new();
    let big = vec![1u8; 200_000];
    t.write("home/user/Downloads/a.iso", &vec![1u8; 400_000]);
    t.write("home/user/Downloads/small.txt", b"x");
    t.write("home/user/Videos/film.mkv", &big);
    t.write("home/user/.cache/x/blob", &big);
    t.write("home/user/.local/share/Trash/files/old", &big);
    t.write("home/user/repo/.git/objects/pack", &big);
    t.write("home/user/build/CACHEDIR.TAG", b"");
    t.write("home/user/build/lib.rlib", &big);
    t.write("mnt/storage/roms/game.7z", &vec![1u8; 300_000]);
    t.write("mnt/storage/.Trash-1000/files/x", &big);
    t.write(
        "proc/self/mountinfo",
        b"30 1 0:28 / / rw - btrfs /dev/a rw\n31 1 0:40 / /mnt/storage rw - btrfs /dev/b rw\n",
    );
    t
}

#[test]
fn biggest_first_from_home_and_the_other_drives() {
    let t = fixture();
    let mut env = t.env();
    env.set_fs_space(Some((50, 100)));
    let r = find(&env, &Config::default(), &opts());
    let got: Vec<_> = r
        .files
        .iter()
        .map(|f| (f.path.to_str().unwrap(), f.kind, f.can_trash))
        .collect();
    assert_eq!(
        got,
        [
            ("/home/user/Downloads/a.iso", "disk-image", true),
            ("/mnt/storage/roms/game.7z", "archive", false),
            ("/home/user/Videos/film.mkv", "video", false),
        ]
    );
    assert_eq!(r.files[1].drive, Path::new("/mnt/storage"));
    assert_eq!(r.files[0].drive, Path::new("/"));
    assert_eq!(r.found, 3);
    // One more than fits is counted, not listed.
    let r = find(&env, &Config::default(), &Options { limit: 1, ..opts() });
    assert_eq!((r.files.len(), r.found), (1, 3));
}

#[test]
fn unused_days_and_excludes() {
    let t = fixture();
    let mut env = t.env();
    env.set_fs_space(Some((50, 100)));
    let o = Options {
        unused_days: 30,
        ..opts()
    };
    assert!(find(&env, &Config::default(), &o).files.is_empty());
    let later = SystemTime::now() + Duration::from_secs(40 * 86_400);
    assert_eq!(big_files(&env, &Config::default(), later, &o).found, 3);
    let cfg = Config {
        exclude: vec!["/home/user/Downloads".into(), "/mnt/**".into()],
        ..Config::default()
    };
    assert_eq!(find(&env, &cfg, &opts()).found, 1);
}

#[test]
fn a_file_with_two_names_counts_once() {
    let t = FixtureTree::new();
    let a = t.write("home/user/a.bin", &vec![1u8; 200_000]);
    fs::hard_link(&a, t.dir.path().join("home/user/b.bin")).unwrap();
    let r = find(&t.env(), &Config::default(), &opts());
    assert_eq!(r.found, 1);
    // Trashing one name gives nothing back while the other is there.
    assert_eq!(r.files[0].size, 0);
    assert!(r.files[0].size_shared >= 200_000);
    let (env, cfg) = (t.env(), Config::default());
    let plan = trash_plan(&env, &cfg, &r.files[0].path, false).unwrap();
    assert_eq!(plan.total_size, 0);
}

#[test]
fn only_a_file_in_the_home_folder_goes_to_the_trash() {
    let t = fixture();
    let env = t.env();
    let cfg = Config::default();
    let plan = trash_plan(&env, &cfg, Path::new("/home/user/Downloads/a.iso"), false).unwrap();
    assert!(matches!(plan.actions[0].action, Action::Trash { .. }));
    let report = crate::executor::execute(&env, &cfg, &plan);
    assert!(report.results[0].ok, "{:?}", report.results);
    assert!(!env.sys("/home/user/Downloads/a.iso").exists());
    t.write("home/user/.local/share/vm.qcow2", b"x");
    for bad in [
        "/home/user/.local/share/vm.qcow2",
        "/home/user/Videos/film.mkv",
        "/mnt/storage/roms/game.7z",
        "/home/user/Downloads",
        "/home/user/none",
    ] {
        assert!(
            trash_plan(&env, &cfg, Path::new(bad), false).is_err(),
            "{bad}"
        );
    }
}
