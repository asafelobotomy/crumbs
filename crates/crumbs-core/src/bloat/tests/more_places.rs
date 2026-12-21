//! Places added in 0.10.0: package build trees in the home folder, the
//! trash on other drives, browser profiles of apps, model downloads and
//! libguestfs's appliance.

use super::*;
use std::os::unix::fs::PermissionsExt;

fn by_label<'a>(items: &'a [BloatItem], label: &str) -> &'a BloatItem {
    items
        .iter()
        .find(|i| i.label == label)
        .unwrap_or_else(|| panic!("no {label:?} in {:?}", labels(items)))
}

/// A mountinfo naming each `(type, in-system mount point)`.
fn mounts(t: &FixtureTree, list: &[(&str, &str)]) {
    let mut info = String::new();
    for (n, (fs, at)) in list.iter().enumerate() {
        info.push_str(&format!(
            "{} 1 0:{n} / {at} rw,relatime shared:1 - {fs} /dev/sd{n} rw\n",
            n + 30
        ));
    }
    t.write("proc/self/mountinfo", info.as_bytes());
}

fn private(t: &FixtureTree, rel: &str) {
    fs::set_permissions(t.dir.path().join(rel), fs::Permissions::from_mode(0o700)).unwrap();
}

/// A trash with one entry at `rel`, private to you.
fn trash_at(t: &FixtureTree, rel: &str, name: &str, info: &str) {
    t.write(&format!("{rel}/files/{name}"), b"x");
    t.write(&format!("{rel}/info/{name}.trashinfo"), info.as_bytes());
    for d in [
        rel.to_string(),
        format!("{rel}/files"),
        format!("{rel}/info"),
    ] {
        private(t, &d);
    }
}

#[test]
fn aur_trees_of_bindaru_and_bindle_are_listed_per_package() {
    if crate::testing::running_as_root() {
        eprintln!("skipped: aur-build is not offered as root");
        return;
    }
    let t = FixtureTree::new();
    t.write("home/user/.cache/bindaru/build/ventoy/src/x", b"x");
    t.write("home/user/.cache/bindaru/index/packages", b"x");
    t.write("home/user/.cache/bindle/aur/paru/pkg/x", b"x");
    t.write("home/user/.cache/bindle/restore/arch.iso", b"x");
    t.write("home/user/.cache/plain/x", b"x");
    let cfg = Config::default();
    let items = run(&t, &cfg, &inv(vec![]), Category::AurBuild);
    assert_eq!(
        labels(&items),
        ["ventoy (built by bindaru)", "paru (built by Bindle)"]
    );
    for i in &items {
        assert!(i.preselected && i.rebuildable, "{i:?}");
        assert_eq!((&i.action, i.scope), (&ItemAction::Delete, Scope::Home));
    }
    // `cache` lists the rest of those folders, and never the same trees.
    let items = run(&t, &cfg, &inv(vec![]), Category::Cache);
    let mut got = labels(&items);
    got.sort_unstable();
    assert_eq!(got, ["Bindle: restore", "bindaru: index", "plain"]);
    let iso = by_label(&items, "Bindle: restore");
    assert!(!iso.preselected && iso.note.as_deref().unwrap().contains("factory restore"));
    check_common(&t, &cfg, &items);
}

#[test]
fn aur_tree_in_use_is_held_back() {
    if crate::testing::running_as_root() {
        eprintln!("skipped: aur-build is not offered as root");
        return;
    }
    let t = FixtureTree::new();
    t.write("home/user/.cache/bindaru/build/ventoy/src/x", b"x");
    t.symlink("proc/77/cwd", "/home/user/.cache/bindaru/build/ventoy/src");
    t.write("proc/77/comm", b"makepkg\n");
    let items = run(&t, &Config::default(), &inv(vec![]), Category::AurBuild);
    assert!(!items[0].preselected);
    assert_eq!(items[0].note.as_deref(), Some("in use by makepkg (pid 77)"));
}

#[test]
fn makepkg_folders_in_home_aur() {
    if crate::testing::running_as_root() {
        eprintln!("skipped: aur-build is not offered as root");
        return;
    }
    let t = FixtureTree::new();
    t.write("home/user/aur/foo/PKGBUILD", b"");
    t.write("home/user/aur/foo/src/x", b"x");
    t.write("home/user/aur/foo/pkg/x", b"x");
    t.write("home/user/aur/foo/foo-1-1-any.pkg.tar.zst", b"x");
    t.write("home/user/aur/foo/foo-1-1-any.pkg.tar.zst.sig", b"x");
    t.write("home/user/aur/foo/fix.patch", b"mine");
    // No PKGBUILD: a folder of yours, whatever it holds.
    t.write("home/user/aur/notes/src/x", b"x");
    let cfg = Config::default();
    let items = run(&t, &cfg, &inv(vec![]), Category::AurBuild);
    assert_eq!(
        labels(&items),
        ["foo: foo-1-1-any.pkg.tar.zst", "foo: pkg", "foo: src"]
    );
    assert!(!items[0].preselected, "a package you built is kept");
    // The clock is 100 days ahead, past the 30 of `build_age_days`.
    assert!(items[1].preselected && items[2].preselected);
    let now = scan_real_now(&t, &cfg, &FakeRunner::new(), Category::AurBuild).unwrap();
    let src = by_label(&now, "foo: src");
    assert!(!src.preselected, "built just now");
    assert!(
        src.note
            .as_deref()
            .unwrap()
            .starts_with("built in the last")
    );
}

#[test]
fn a_symlinked_build_folder_is_not_followed() {
    if crate::testing::running_as_root() {
        eprintln!("skipped: aur-build is not offered as root");
        return;
    }
    let t = FixtureTree::new();
    t.write("data/build/x/y", b"x");
    t.mkdir("home/user/.cache/bindaru");
    t.symlink("home/user/.cache/bindaru/build", "/data/build");
    t.symlink("home/user/aur", "/data/build");
    assert!(run(&t, &Config::default(), &inv(vec![]), Category::AurBuild).is_empty());
}

#[test]
fn models_are_listed_but_not_preselected() {
    let t = FixtureTree::new();
    t.write("home/user/.cache/huggingface/hub/models--x/blob", b"x");
    let items = run(&t, &Config::default(), &inv(vec![]), Category::Cache);
    assert!(!items[0].preselected && !items[0].rebuildable);
    assert!(items[0].note.as_deref().unwrap().starts_with("AI models"));
}

#[test]
fn app_cache_lists_separate_profiles() {
    let t = FixtureTree::new();
    let app = "home/user/.config/Slacky";
    t.write(&format!("{app}/Local State"), b"{}");
    t.write(&format!("{app}/Partitions/work/Cache/a"), b"a");
    t.write(&format!("{app}/Partitions/work/IndexedDB/a"), b"a");
    t.write(&format!("{app}/Shared Dictionary/a"), b"a");
    let cfg = Config::default();
    let items = run(&t, &cfg, &inv(vec![]), Category::AppCache);
    let mut got = labels(&items);
    got.sort_unstable();
    assert_eq!(
        got,
        ["Slacky: Partitions/work/Cache", "Slacky: Shared Dictionary"]
    );
    check_common(&t, &cfg, &items);
}

#[test]
fn trash_on_other_drives() {
    if crate::testing::running_as_root() {
        eprintln!("skipped: trash is not offered as root");
        return;
    }
    let t = FixtureTree::new();
    let env = t.env();
    let uid = env.uid;
    let drive = format!("mnt/storage/.Trash-{uid}");
    trash_at(&t, &drive, "old", "[Trash Info]\nPath=games/old%20one\n");
    // Not a disk, and not private to you: left alone.
    trash_at(&t, &format!("mnt/nas/.Trash-{uid}"), "n", "");
    let open = format!("mnt/usb/.Trash-{uid}");
    trash_at(&t, &open, "u", "");
    fs::set_permissions(t.dir.path().join(&open), fs::Permissions::from_mode(0o777)).unwrap();
    // The same drive mounted twice counts once.
    mounts(
        &t,
        &[
            ("btrfs", "/"),
            ("btrfs", "/mnt/storage"),
            ("btrfs", "/mnt/storage"),
            ("nfs4", "/mnt/nas"),
            ("vfat", "/mnt/usb"),
        ],
    );
    let cfg = Config::default();
    let items = run(&t, &cfg, &inv(vec![]), Category::Trash);
    assert_eq!(labels(&items), ["/mnt/storage/games/old one"]);
    let i = &items[0];
    assert_eq!(i.scope, Scope::DriveTrash);
    assert!(!i.preselected);
    assert_eq!(i.extra_paths.len(), 1);
    let plan =
        crate::plan::build_clean_plan(&env, &items, &crate::plan::PlanOptions::default()).unwrap();
    assert!(
        plan.notes
            .iter()
            .any(|n| n == crate::plan::NOTE_PERMANENT_TRASH)
    );
    let report = crate::executor::execute(&env, &cfg, &plan);
    assert!(report.results.iter().all(|r| r.ok), "{:?}", report.results);
    assert!(!t.dir.path().join(&drive).join("files/old").exists());
    assert!(
        !t.dir
            .path()
            .join(&drive)
            .join("info/old.trashinfo")
            .exists()
    );
}

#[test]
fn drive_trash_scope_allows_only_entries_of_a_trash_on_a_drive() {
    if crate::testing::running_as_root() {
        eprintln!("skipped: refused as root");
        return;
    }
    let t = FixtureTree::new();
    let env = t.env();
    let cfg = Config::default();
    let uid = env.uid;
    let trash = format!("/mnt/storage/.Trash-{uid}");
    trash_at(&t, &trash[1..], "a", "");
    let ok = |p: &str| is_allowed_target(&env, &cfg, Scope::DriveTrash, Path::new(p));
    let entry = format!("{trash}/files/a");
    // Not while nothing is mounted there.
    mounts(&t, &[("btrfs", "/")]);
    assert!(!ok(&entry));
    mounts(&t, &[("btrfs", "/"), ("ext4", "/mnt/storage")]);
    assert!(ok(&entry) && ok(&format!("{trash}/info/a.trashinfo")));
    let refused = [
        trash.clone(),
        format!("{trash}/files"),
        format!("{trash}/files/a/deeper"),
        format!("/mnt/storage/.Trash-{}/files/a", uid + 1),
        "/mnt/storage/files/a".into(),
        "/home/user/.local/share/Trash/files/a".into(),
    ];
    assert_eq!(refused.iter().filter(|p| ok(p)).count(), 0);
}

#[test]
fn libguestfs_appliance() {
    if crate::testing::running_as_root() {
        eprintln!("skipped: temp cleanup is not offered as root");
        return;
    }
    let t = FixtureTree::new();
    let env = t.env();
    let dir = format!("var/tmp/.guestfs-{}", env.uid);
    t.write(&format!("{dir}/appliance.d/root"), b"x");
    t.write(&format!("var/tmp/.guestfs-{}/x", env.uid + 1), b"x");
    t.mkdir("tmp");
    fs::set_permissions(
        t.dir.path().join("var/tmp"),
        fs::Permissions::from_mode(0o1777),
    )
    .unwrap();
    let cfg = Config::default();
    let items = run(&t, &cfg, &inv(vec![]), Category::Temp);
    assert_eq!(labels(&items), ["libguestfs appliance"]);
    assert!(items[0].preselected && items[0].rebuildable);
    let plan =
        crate::plan::build_clean_plan(&env, &items, &crate::plan::PlanOptions::default()).unwrap();
    let report = crate::executor::execute(&env, &cfg, &plan);
    assert!(report.results[0].ok, "{:?}", report.results);
    assert!(!t.dir.path().join(&dir).exists());
}

#[test]
fn space_a_snapshot_holds_is_named_apart() {
    let t = FixtureTree::new();
    t.write("home/user/.cache/plain/x", b"x");
    let env = t.env();
    let mut items = run(&t, &Config::default(), &inv(vec![]), Category::Cache);
    items[0].size = Some(4096);
    let json = serde_json::to_value(&items[0]).unwrap();
    assert!(json.get("size_shared").is_none(), "left out when 0");
    items[0].size_shared = 2 * 1024 * 1024;
    let json = serde_json::to_value(&items[0]).unwrap();
    assert_eq!(json["size_shared"], 2 * 1024 * 1024);
    let plan =
        crate::plan::build_clean_plan(&env, &items, &crate::plan::PlanOptions::default()).unwrap();
    assert_eq!(plan.total_size, 4096);
    assert!(
        plan.notes
            .iter()
            .any(|n| n.starts_with("another 2.0 MiB is also held by snapshots")),
        "{:?}",
        plan.notes
    );
}
