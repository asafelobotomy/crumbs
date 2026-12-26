//! The storage tools: what they list, and what `apply` does with them.
use super::*;

const ONE: &str = "/home/user/Downloads/one.iso";
const TWO: &str = "/home/user/Downloads/two.iso";
const OTHER: &str = "/home/user/Downloads/other.iso";

fn copies() -> FixtureTree {
    let t = fixture();
    t.write(
        "proc/self/mountinfo",
        b"30 1 0:28 / / rw - ext4 /dev/a rw\n",
    );
    t.write(ONE, &vec![1u8; 2 << 20]);
    t.write(TWO, &vec![1u8; 2 << 20]);
    t.write(OTHER, &vec![2u8; 3 << 20]);
    t
}

fn exists(t: &FixtureTree, path: &str) -> bool {
    t.dir.path().join(path.trim_start_matches('/')).exists()
}

/// A client whose user says `confirm` to every question.
fn start(t: &FixtureTree, confirm: bool) -> Server {
    let mut server = Server::start_with(t, &[], json!({ "elicitation": {} }));
    server.elicit_answer = Some(json!({ "action": "accept", "content": { "confirm": confirm } }));
    server
}

fn plan(server: &mut Server, tool: &str, args: Value) -> String {
    let r = server.call(tool, args);
    assert_ne!(r["isError"], json!(true), "{r}");
    r["structuredContent"]["plan_id"].as_str().unwrap().into()
}

/// The refusal's text.
fn refused(r: &Value) -> String {
    assert_eq!(r["isError"], json!(true), "{r}");
    r["content"][0]["text"].as_str().unwrap().into()
}

#[test]
fn storage_read_tools_match_cli_json() {
    let t = copies();
    // Its first run writes the record of sizes, which is in the home it measures.
    cli_data(&t, &["map"]);
    let cases: [(&str, Value, &[&str]); 7] = [
        ("drives", json!({}), &["drives"]),
        ("advice", json!({}), &["advice"]),
        ("big_files", json!({}), &["big"]),
        (
            "big_files",
            json!({ "min": "1M", "limit": 1 }),
            &["big", "--min", "1M", "--limit", "1"],
        ),
        ("duplicates", json!({}), &["dupes"]),
        (
            "duplicates",
            json!({ "min": "3M" }),
            &["dupes", "--min", "3M"],
        ),
        ("folder_map", json!({}), &["map"]),
    ];
    let mut server = Server::start(&t);
    for (tool, arguments, args) in cases {
        let r = server.call(tool, arguments);
        assert_ne!(r["isError"], json!(true), "{tool}: {r}");
        assert_eq!(r["structuredContent"], cli_data(&t, args), "{tool}");
    }
    let r = server.call("big_files", json!({ "min": "1M" }));
    assert_eq!(r["structuredContent"]["found"], 3, "{r}");
    let r = server.call("duplicates", json!({}));
    assert_eq!(r["structuredContent"]["found"], 1, "{r}");
    server.finish();
}

#[test]
fn folder_map_lists_no_more_than_asked() {
    let t = copies();
    t.write("/home/user/games/a/data", &vec![1u8; 12 << 20]);
    let mut server = Server::start(&t);
    let folders = |r: &Value| r["structuredContent"]["folders"].as_array().unwrap().len();
    assert!(folders(&server.call("folder_map", json!({}))) > 1);
    let r = server.call("folder_map", json!({ "limit": 1 }));
    assert_eq!(folders(&r), 1);
    assert_eq!(r["structuredContent"]["folders"][0]["path"], "/home/user");
    let r = server.call("folder_map", json!({ "path": "~/games" }));
    assert_eq!(r["structuredContent"]["root"], "/home/user/games");
    server.finish();
}

#[test]
fn a_big_file_goes_to_the_trash_only_after_a_yes() {
    let t = copies();
    let args = json!({ "path": OTHER, "min": "1M" });
    let mut server = start(&t, false);
    let id = plan(&mut server, "preview_big_trash", args.clone());
    let r = server.call("apply", json!({ "plan_id": id }));
    assert_eq!(r["structuredContent"]["reason"], "declined", "{r}");
    assert!(exists(&t, OTHER));
    server.elicit_answer = Some(json!({ "action": "accept", "content": { "confirm": true } }));
    let id = plan(&mut server, "preview_big_trash", args);
    let r = server.call("apply", json!({ "plan_id": id }));
    assert_eq!(r["structuredContent"]["applied"], true, "{r}");
    assert!(server.asked[1].contains("other.iso"), "{:?}", server.asked);
    assert!(!exists(&t, OTHER));
    // As any other removal, it can be put back.
    let id = plan(&mut server, "preview_restore", json!({ "entry": OTHER }));
    server.call("apply", json!({ "plan_id": id }));
    assert!(exists(&t, OTHER));
    server.finish();
}

#[test]
fn only_listed_files_can_be_named() {
    let t = copies();
    t.write("/home/user/.config/vm.iso", &vec![1u8; 2 << 20]);
    let mut server = start(&t, true);
    for (path, min, want) in [
        // Below the default 100M, so not listed.
        (OTHER, None, "not found by crumbs"),
        ("/home/user/.config/vm.iso", Some("1M"), "hidden folder"),
        ("/usr/bin/firefox", Some("1M"), "outside your home"),
        ("Downloads/other.iso", Some("1M"), "not a full path"),
        (OTHER, Some("lots"), "min: use digits"),
    ] {
        let r = server.call("preview_big_trash", json!({ "path": path, "min": min }));
        let text = refused(&r);
        assert!(text.contains(want), "{path}: {text}");
    }
    let r = server.call(
        "preview_duplicate_trash",
        json!({ "path": TWO, "keep": OTHER }),
    );
    assert!(refused(&r).contains("not the same as"), "{r}");
    // ext4 cannot store them once.
    let r = server.call("preview_duplicates_share", json!({}));
    assert!(refused(&r).contains("Btrfs or XFS"), "{r}");
    assert!(server.asked.is_empty());
    server.finish();
}

#[test]
fn two_plans_never_trash_both_copies() {
    let t = copies();
    let mut server = start(&t, true);
    let tool = "preview_duplicate_trash";
    let first = plan(&mut server, tool, json!({ "path": TWO, "keep": ONE }));
    let second = plan(&mut server, tool, json!({ "path": ONE, "keep": TWO }));
    let r = server.call("apply", json!({ "plan_id": first }));
    assert_eq!(r["structuredContent"]["applied"], true, "{r}");
    assert!(!exists(&t, TWO));
    let r = server.call("apply", json!({ "plan_id": second }));
    assert!(refused(&r).contains("nothing was run"), "{r}");
    assert!(exists(&t, ONE));
    server.finish();
}

#[test]
fn a_client_that_cannot_ask_gets_the_command() {
    let t = copies();
    let mut server = Server::start(&t);
    let id = plan(
        &mut server,
        "preview_duplicate_trash",
        json!({ "path": TWO, "keep": ONE }),
    );
    let r = server.call("apply", json!({ "plan_id": id }));
    let want = format!("crumbs dupes --trash {TWO} {ONE}");
    assert!(refused(&r).ends_with(&want), "{r}");
    assert!(exists(&t, TWO));
    server.finish();
}
