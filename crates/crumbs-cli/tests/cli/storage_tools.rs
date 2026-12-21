//! `dupes`, `map` and `upkeep`.
use super::*;

fn copies() -> FixtureTree {
    let t = FixtureTree::new();
    t.write(
        "proc/self/mountinfo",
        b"30 1 0:28 / / rw - ext4 /dev/a rw\n",
    );
    for name in ["one.iso", "two.iso"] {
        t.write(&format!("/home/user/Downloads/{name}"), &vec![1u8; 300_000]);
    }
    t.write("/home/user/Downloads/other.iso", &vec![2u8; 300_000]);
    t
}

const ONE: &str = "~/Downloads/one.iso";
const TWO: &str = "~/Downloads/two.iso";

#[test]
fn dupes_lists_and_trashes_a_copy_while_another_stays() {
    let t = copies();
    let list = || stdout_json(crumbs(&t).args(["dupes", "--min", "100K", "--json"]));
    let v = list();
    assert_eq!(v["command"], "dupes");
    assert_eq!(v["data"]["found"], 1);
    let group = &v["data"]["groups"][0];
    assert_eq!(group["can_share"], false);
    assert_eq!(group["copies"][1]["path"], "/home/user/Downloads/two.iso");
    let trash = |path: &str, keep: &str| {
        let args = ["dupes", "--yes", "--trash", path, keep];
        run_out(crumbs(&t).args(args))
    };
    let (code, _, stderr) = trash(TWO, "~/Downloads/other.iso");
    assert_eq!(code, 2, "{stderr}");
    let (code, stdout, stderr) = trash(TWO, ONE);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(!real(&t, "/home/user/Downloads/two.iso").exists());
    assert_eq!(list()["data"]["found"], 0);
    // The last copy is not one crumbs calls a duplicate.
    assert_eq!(trash(ONE, TWO).0, 2);
    assert!(real(&t, "/home/user/Downloads/one.iso").exists());
    let v = stdout_json(crumbs(&t).args(["history", "--json"]));
    assert_eq!(v["data"]["batches"][0]["label"], "dupes");
}

#[test]
fn dupes_flags_that_act_need_a_file() {
    let t = copies();
    for args in [
        &["dupes", "--yes"][..],
        &["dupes", "-i"],
        &["dupes", "--trash", ONE, "--yes"],
        &["dupes", "--share", ONE, "--permanent", "--yes"],
    ] {
        let (code, _, _) = run_out(crumbs(&t).args(args));
        assert_eq!(code, 2, "{args:?}");
    }
    // ext4 cannot store them once.
    let (code, stdout, _) = run_out(crumbs(&t).args(["dupes", "--share-all", "--yes", "--json"]));
    assert_eq!(code, 1);
    assert!(stdout.contains("Btrfs or XFS"), "{stdout}");
}

#[test]
fn map_lists_folders_and_compares_from_the_next_day() {
    let t = copies();
    t.write("/home/user/games/a/data", &vec![1u8; 12 << 20]);
    let v = stdout_json(crumbs(&t).args(["map", "--json"]));
    assert_eq!(v["data"]["root"], "/home/user");
    let folders = v["data"]["folders"].as_array().unwrap();
    assert_eq!(folders[0]["path"], "/home/user");
    assert_eq!(folders[1]["path"], "/home/user/games");
    assert!(folders[1]["before"].is_null() && v["data"]["since"].is_null());
    let (code, stdout, _) = run_out(crumbs(&t).args(["map", "~/games"]));
    assert_eq!(code, 0);
    assert!(stdout.contains("~/games/a"), "{stdout}");
    assert_eq!(run_out(crumbs(&t).args(["map", "~/gone"])).0, 2);
}

#[test]
fn upkeep_shows_first_and_leaves_what_is_new() {
    let t = copies();
    t.write("/home/user/.cache/app/x", b"1234");
    for args in [&["upkeep"][..], &["upkeep", "--run"]] {
        let (code, stdout, stderr) = run_out(crumbs(&t).args(args));
        assert_eq!(code, 0, "{stderr}");
        assert!(stdout.contains("nothing is old enough yet"), "{stdout}");
    }
    assert!(real(&t, "/home/user/.cache/app/x").exists());
    t.write(
        "proc/self/mountinfo",
        b"30 1 0:28 / / rw,noatime - ext4 /dev/a rw\n",
    );
    let (code, _, stderr) = run_out(crumbs(&t).args(["upkeep"]));
    assert_eq!(code, 0);
    assert!(stderr.contains("caches are left alone"), "{stderr}");
    let (code, stdout, _) = run_out(crumbs(&t).args(["upkeep", "--status", "--json"]));
    assert_eq!(code, 1);
    assert!(stdout.contains("systemctl is not installed"), "{stdout}");
}
