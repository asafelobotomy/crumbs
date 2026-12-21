//! `config show --json` (defaults, the folders looked in) and `scan --switched-off`.

use super::*;

#[test]
fn config_show_gives_defaults_and_the_folders_looked_in() {
    let t = FixtureTree::new();
    t.mkdir("/home/user/Projects");
    t.mkdir("/home/user/Downloads");
    t.mkdir("/home/user/work");
    let v = stdout_json(crumbs(&t).args(["config", "show", "--json"]));
    let d = &v["data"];
    assert_eq!(d["values"]["project_dirs"], serde_json::json!([]));
    assert_eq!(
        d["looks_in"]["project_dirs"],
        serde_json::json!(["~/Projects"])
    );
    assert_eq!(
        d["looks_in"]["appimage_dirs"],
        serde_json::json!(["~/Downloads"])
    );

    let v = stdout_json(crumbs(&t).args(["config", "add", "project_dirs", "~/work", "--json"]));
    assert_eq!(
        v["data"]["looks_in"]["project_dirs"],
        serde_json::json!(["~/work"])
    );
    let v = stdout_json(crumbs(&t).args(["config", "set", "log_age_days", "30", "--json"]));
    assert_eq!(v["data"]["values"]["log_age_days"], 30);
    assert_eq!(v["data"]["defaults"]["log_age_days"], 14);
    let key = |k: &str| {
        let keys = v["data"]["keys"].as_array().unwrap();
        keys.iter().find(|e| e["key"] == k).unwrap().clone()
    };
    assert_eq!(key("snapshots_keep")["kind"], "count");
    assert_eq!(key("snapshots_keep")["min"], 1);
    assert_eq!(key("pkg_cache_keep")["min"], 0);
    assert!(key("journal_max").get("min").is_none());
    for e in v["data"]["keys"].as_array().unwrap() {
        let k = e["key"].as_str().unwrap();
        assert!(v["data"]["values"].get(k).is_some(), "no value for {k}");
        assert!(v["data"]["defaults"].get(k).is_some(), "no default for {k}");
    }
}

#[test]
fn scan_switched_off_scans_only_those() {
    let t = scan_fixture(FLATPAK_OK);
    let v = stdout_json(crumbs(&t).args(["scan", "--switched-off", "--json"]));
    let names: Vec<&str> = v["data"]["categories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["category"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["dev-cache", "build-output", "agent-history"]);
    let dev = &v["data"]["categories"][0];
    assert_eq!(dev["skipped"], false);
    assert_eq!(dev["items"].as_array().unwrap().len(), 1);
    crumbs(&t)
        .args(["scan", "--switched-off", "--category", "cache"])
        .assert()
        .code(2);
}
