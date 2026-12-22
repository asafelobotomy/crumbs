//! `clean --item`: one item of a category, held back or not.
use super::*;

#[test]
fn clean_item_takes_only_that_item() {
    let t = FixtureTree::new();
    t.write("/home/user/.cache/aaa/x", b"1234");
    t.write("/home/user/.cache/bbb/.git/HEAD", b"ref");
    t.write("/home/user/.cache/bbb/y", b"1234");
    // Held back by a plain clean (a git checkout), and still cleaned by name.
    let (code, stdout, stderr) =
        run_out(crumbs(&t).args(["clean", "--yes", "--item", "~/.cache/bbb", "cache"]));
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(!real(&t, "/home/user/.cache/bbb").exists());
    assert!(real(&t, "/home/user/.cache/aaa/x").exists());
}

#[test]
fn clean_item_refuses_what_a_scan_does_not_list() {
    let t = FixtureTree::new();
    t.write("/home/user/.cache/aaa/x", b"1234");
    t.write("/home/user/Documents/notes", b"mine");
    for (path, category) in [
        ("/home/user/Documents", "cache"),
        ("/home/user/.cache/aaa/x", "cache"),
        ("/home/user/.cache/aaa", "logs"),
        ("/home/user/.cache/aaa", "nonsense"),
        ("aaa", "cache"),
    ] {
        let (code, stdout, stderr) =
            run_out(crumbs(&t).args(["clean", "--yes", "--item", path, category]));
        assert_eq!(code, 2, "{path} {category}: {stdout}{stderr}");
    }
    assert!(real(&t, "/home/user/.cache/aaa/x").exists());
    assert!(real(&t, "/home/user/Documents/notes").exists());
}

#[test]
fn clean_item_takes_an_item_without_a_path_by_its_label() {
    let t = FixtureTree::new();
    let (code, _, stderr) = run_out(crumbs(&t).args([
        "clean",
        "--yes",
        "--item",
        "docker build cache",
        "containers",
    ]));
    // Not listed here: there is no Docker.
    assert_eq!(code, 2);
    assert!(stderr.contains("docker build cache"), "{stderr}");
}
