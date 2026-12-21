//! `drives`, `big`, `advice` and `watch`.
use super::*;

fn mounted() -> FixtureTree {
    let t = FixtureTree::new();
    t.write(
        "proc/self/mountinfo",
        b"30 1 0:28 / / rw - btrfs /dev/a rw\n31 1 0:40 / /mnt/storage rw - ext4 /dev/b rw\n",
    );
    t.write("/home/user/Downloads/a.iso", &vec![1u8; 300_000]);
    t.write("/home/user/Videos/b.mkv", &vec![1u8; 200_000]);
    t
}

#[test]
fn drives_json_says_which_is_low() {
    let t = mounted();
    let run = |percent: &str| {
        crumbs(&t)
            .args(["config", "set", "low_space_percent", percent])
            .assert()
            .success();
        stdout_json(
            crumbs(&t)
                .env("CRUMBS_TEST_FS_SPACE", "20000000000/100000000000")
                .args(["drives", "--json"]),
        )
    };
    let v = run("10");
    assert_eq!(v["command"], "drives");
    let d = v["data"]["drives"].as_array().unwrap();
    assert_eq!(d.len(), 2);
    assert_eq!(d[1]["mount"], "/mnt/storage");
    assert_eq!(d[1]["used"], 80_000_000_000u64);
    assert_eq!(d[0]["low"], false);
    let v = run("21");
    assert_eq!(v["data"]["drives"][0]["low"], true);
    assert_eq!(v["data"]["low_space_percent"], 21);
    for bad in ["0", "91"] {
        crumbs(&t)
            .args(["config", "set", "low_space_percent", bad])
            .assert()
            .failure();
    }
}

#[test]
fn big_lists_and_trashes_one_file() {
    let t = mounted();
    let list = || stdout_json(crumbs(&t).args(["big", "--min", "100K", "--json"]));
    let v = list();
    assert_eq!(v["data"]["found"], 2);
    let files = v["data"]["files"].as_array().unwrap();
    assert_eq!(files[0]["path"], "/home/user/Downloads/a.iso");
    assert_eq!(files[0]["can_trash"], true);
    assert_eq!(files[1]["can_trash"], false);
    assert!(files[1]["why"].is_string());
    let trash = |p: &str| run_out(crumbs(&t).args(["big", "--yes", "--trash", p]));
    let (code, _, stderr) = trash("~/Videos/b.mkv");
    assert_eq!(code, 2, "{stderr}");
    assert!(real(&t, "/home/user/Videos/b.mkv").exists());
    let (code, stdout, stderr) = trash("~/Downloads/a.iso");
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(!real(&t, "/home/user/Downloads/a.iso").exists());
    assert_eq!(list()["data"]["found"], 1);
    // And back again.
    crumbs(&t)
        .args(["restore", "/home/user/Downloads/a.iso"])
        .assert()
        .success();
    assert_eq!(list()["data"]["found"], 2);
}

#[test]
fn big_flags_that_act_need_a_file() {
    let t = mounted();
    for args in [&["big", "--yes"][..], &["big", "-i"], &["big", "--dry-run"]] {
        let (code, _, _) = run_out(crumbs(&t).args(args));
        assert_eq!(code, 2, "{args:?}");
    }
}

#[test]
fn advice_and_watch_answer_in_json() {
    let t = mounted();
    let v = stdout_json(crumbs(&t).args(["advice", "--json"]));
    assert_eq!(v["data"]["advice"].as_array().unwrap().len(), 0);
    // No systemctl in the fixture, and no notify-send.
    let (code, stdout, _) = run_out(crumbs(&t).args(["watch", "--status", "--json"]));
    assert_eq!(code, 1);
    assert!(stdout.contains("systemctl is not installed"), "{stdout}");
    let (code, _, stderr) = run_out(crumbs(&t).args(["watch"]));
    assert_eq!(code, 1);
    assert!(stderr.contains("notify-send"), "{stderr}");
}
