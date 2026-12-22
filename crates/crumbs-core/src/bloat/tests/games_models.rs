use super::*;
use std::os::unix::fs::symlink;

const STEAM: &str = "home/user/.local/share/Steam/steamapps";

/// Steam with its own library and the `extra` ones; game 10 is installed,
/// 20 is gone, and 3000000000 is one added by hand.
fn steam(t: &FixtureTree, extra: &[&str]) {
    let mut list = String::from("\"libraryfolders\"\n{\n\t\"0\"\n\t{\n");
    for p in ["/home/user/.local/share/Steam"].iter().chain(extra) {
        list.push_str(&format!("\t\t\"path\"\t\t\"{p}\"\n"));
    }
    t.write(&format!("{STEAM}/libraryfolders.vdf"), list.as_bytes());
    t.write(
        &format!("{STEAM}/appmanifest_10.acf"),
        b"\"AppState\"\n{\n\t\"appid\"\t\t\"10\"\n\t\"name\"\t\t\"Half Moon\"\n}\n",
    );
    for id in ["0", "10", "20", "3000000000"] {
        t.write(&format!("{STEAM}/shadercache/{id}/f"), b"x");
        t.write(&format!("{STEAM}/compatdata/{id}/pfx/f"), b"x");
    }
}

#[test]
fn steam_caches_and_the_windows_folders_of_removed_games() {
    let t = FixtureTree::new();
    steam(&t, &[]);
    let cfg = Config::default();
    let cache = run(&t, &cfg, &inv(vec![]), Category::GameCache);
    assert_eq!(
        labels(&cache),
        ["Half Moon: shader cache", "removed game 20: shader cache"]
    );
    assert!(!cache[0].preselected && cache[1].preselected);
    check_common(&t, &cfg, &cache);
    let data = run(&t, &cfg, &inv(vec![]), Category::GameData);
    assert_eq!(labels(&data), ["removed game 20: its Windows folder"]);
    assert!(!data[0].preselected && data[0].action == ItemAction::Trash);
    check_common(&t, &cfg, &data);
}

#[test]
fn a_game_in_another_library_is_not_removed() {
    let t = FixtureTree::new();
    steam(&t, &["/mnt/games"]);
    let cfg = Config::default();
    // The drive is not plugged in: nothing is known to be gone.
    assert!(run(&t, &cfg, &inv(vec![]), Category::GameData).is_empty());
    let cache = run(&t, &cfg, &inv(vec![]), Category::GameCache);
    assert!(cache.iter().all(|i| !i.preselected));
    // It holds game 20. What is on that drive itself is not cleaned.
    t.write(
        "mnt/games/steamapps/appmanifest_20.acf",
        b"\"name\" \"Far\"\n",
    );
    t.write("mnt/games/steamapps/shadercache/30/f", b"x");
    assert!(run(&t, &cfg, &inv(vec![]), Category::GameData).is_empty());
    let cache = run(&t, &cfg, &inv(vec![]), Category::GameCache);
    assert_eq!(
        labels(&cache),
        ["Half Moon: shader cache", "Far: shader cache"]
    );
}

const HUB: &str = "home/user/.cache/huggingface/hub";

/// A model with two versions sharing the blob `both`; `refs/main` names `new`.
fn model(t: &FixtureTree, folder: &str, main: Option<&str>) {
    let repo = format!("{HUB}/{folder}");
    for blob in ["both", "only-old", "only-new"] {
        t.write(&format!("{repo}/blobs/{blob}"), &[1u8; 8192]);
    }
    for (rev, blob) in [("old", "only-old"), ("new", "only-new")] {
        let dir = t.mkdir(&format!("{repo}/snapshots/{rev}/sub"));
        symlink(format!("../../../blobs/{blob}"), dir.join("weights")).unwrap();
        symlink("../../../blobs/both", dir.join("config")).unwrap();
    }
    if let Some(main) = main {
        t.write(&format!("{repo}/refs/main"), main.as_bytes());
    }
}

#[test]
fn replaced_model_versions_go_with_only_their_own_files() {
    let t = FixtureTree::new();
    model(&t, "models--org--name", Some("new"));
    // Fetched by its exact version, so nothing says it was replaced.
    model(&t, "models--org--pinned", None);
    let cfg = Config::default();
    let items = run(&t, &cfg, &inv(vec![]), Category::AiModels);
    assert_eq!(labels(&items), ["org/name: an old version"]);
    let i = &items[0];
    assert!(!i.preselected && i.action == ItemAction::Delete);
    let repo = PathBuf::from("/").join(HUB).join("models--org--name");
    assert_eq!(i.path.as_ref().unwrap(), &repo.join("snapshots/old"));
    let extra: Vec<_> = i.extra_paths.iter().map(|(p, _)| p.clone()).collect();
    assert_eq!(extra, [repo.join("blobs/only-old")]);
    assert!(i.size.is_some_and(|s| (8192..24_576).contains(&s)));
}

#[test]
fn a_model_whose_links_or_versions_cannot_be_read_is_left_alone() {
    let t = FixtureTree::new();
    model(&t, "models--org--name", Some("new"));
    t.write(
        &format!("{HUB}/models--org--name/refs/pr/1"),
        &[0xff, 0xfe, 0x00],
    );
    let cfg = Config::default();
    assert!(run(&t, &cfg, &inv(vec![]), Category::AiModels).is_empty());
}

#[test]
fn unfinished_downloads_are_listed_after_a_day() {
    let t = FixtureTree::new();
    let part = t.write(
        &format!("{HUB}/datasets--org--set/blobs/abc.incomplete"),
        b"x",
    );
    age(&part, 3);
    let cfg = Config::default();
    let items = run(&t, &cfg, &inv(vec![]), Category::AiModels);
    assert_eq!(labels(&items), ["org/set: a download that never finished"]);
    assert!(items[0].preselected);
    let none = scan_real_now(&t, &cfg, &FakeRunner::new(), Category::AiModels).unwrap();
    assert!(none.is_empty());
}
