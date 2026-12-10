//! Trashed folders you cannot empty (`Scope::HomeTrashRoot`): deleted as
//! root from inside the verified `Trash/files`.

use super::*;

const TRASH: &str = "home/user/.local/share/Trash";

fn trash_root_fixture() -> (FixtureTree, Env) {
    let t = FixtureTree::new();
    fixture_rm(&t);
    t.write_exec("usr/bin/sh", b"#!/bin/sh\nexec /bin/sh \"$@\"\n");
    t.write_exec(
        "usr/bin/readlink",
        b"#!/bin/sh\nexec /usr/bin/readlink \"$@\"\n",
    );
    t.write(&format!("{TRASH}/files/paru/clone/pkg/usr/bin/x"), b"x");
    t.write(&format!("{TRASH}/info/paru.trashinfo"), b"[Trash Info]\n");
    for rel in ["", "/files", "/info"] {
        let dir = t.dir.path().join(format!("{TRASH}{rel}"));
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    }
    t.write(
        "proc/self/mountinfo",
        mountinfo_line(Path::new("/")).as_bytes(),
    );
    let env = t.env();
    (t, env)
}

fn root_delete(env: &Env) -> PlannedAction {
    let mut pa = planned(env, delete("/home/user/.local/share/Trash/files/paru"));
    pa.scope = Scope::HomeTrashRoot;
    pa
}

fn info_delete(env: &Env) -> PlannedAction {
    let mut pa = planned(
        env,
        delete("/home/user/.local/share/Trash/info/paru.trashinfo"),
    );
    pa.scope = Scope::HomeTrash;
    pa.depends_on = Some(0);
    pa
}

#[test]
fn trash_root_entry_is_deleted_in_the_privileged_batch() {
    let Some(ns) = own_mount_ns() else { return };
    let (_t, env) = trash_root_fixture();
    let plan = plan_of(vec![root_delete(&env), info_delete(&env)]);
    let (report, calls) = run_tree(&env, &plan);
    for r in &report.results {
        assert!(r.ok, "{r:?}");
    }
    assert_eq!(calls.len(), 1, "one escalation");
    assert_eq!(
        step_count(&calls[0]),
        1,
        "the .trashinfo is yours to delete"
    );
    let script = String::from_utf8_lossy(&calls[0]);
    let files = fs::canonicalize(env.sys("/home/user/.local/share/Trash/files")).unwrap();
    for word in [
        "'crumbs-rm'".to_string(),
        format!("'{}'", ns.to_string_lossy()),
        format!("'{}'", files.display()),
        "'paru'".to_string(),
    ] {
        assert!(script.contains(&word), "{word} not in {script}");
    }
    assert!(!env.sys("/home/user/.local/share/Trash/files/paru").exists());
    assert!(
        !env.sys("/home/user/.local/share/Trash/info/paru.trashinfo")
            .exists()
    );
}

#[test]
fn trash_root_refused_outside_trash_files() {
    let (t, env) = trash_root_fixture();
    // `info` is never a root target, nor is anything elsewhere in home.
    t.write("home/user/stuff/a", b"a");
    for p in [
        "/home/user/.local/share/Trash/info/paru.trashinfo",
        "/home/user/stuff",
    ] {
        let mut pa = planned(&env, delete(p));
        pa.scope = Scope::HomeTrashRoot;
        let (report, calls) = run_tree(&env, &plan_of(vec![pa]));
        assert!(!report.results[0].ok, "{p}");
        assert!(calls.is_empty(), "{p}");
        assert!(env.sys(p).exists(), "{p}");
    }
}

#[test]
fn trash_root_refused_when_trash_is_not_private() {
    let (t, env) = trash_root_fixture();
    let plan = plan_of(vec![root_delete(&env)]);
    let files = t.dir.path().join(format!("{TRASH}/files"));
    fs::set_permissions(&files, fs::Permissions::from_mode(0o777)).unwrap();
    let (report, calls) = run_tree(&env, &plan);
    assert!(!report.results[0].ok);
    assert!(calls.is_empty());
    assert!(files.join("paru").exists());
}

/// The script itself, run by the real `sh`: it deletes `./$3` from inside
/// `$2`, and refuses when `$2` no longer resolves to itself (a folder on the
/// way swapped for a symlink).
#[test]
fn trash_root_script_checks_the_folder_from_inside() {
    let Some(ns) = own_mount_ns() else { return };
    let (t, env) = trash_root_fixture();
    let script = super::trash_root_script(&env.sys("/usr/bin/readlink"), &env.sys("/usr/bin/rm"));
    let files = fs::canonicalize(t.dir.path().join(format!("{TRASH}/files"))).unwrap();
    let run = |dir: &Path, name: &str| {
        std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg(&script)
            .arg("crumbs-rm")
            .arg(&ns)
            .arg(dir)
            .arg(name)
            .status()
            .unwrap()
            .code()
    };
    let link = t.dir.path().join("swapped");
    std::os::unix::fs::symlink(&files, &link).unwrap();
    assert_eq!(run(&link, "paru"), Some(97));
    assert!(files.join("paru").exists());
    // A name that is a symlink is removed itself, never followed.
    t.write("home/user/keep/k", b"k");
    std::os::unix::fs::symlink(t.dir.path().join("home/user/keep"), files.join("l")).unwrap();
    assert_eq!(run(&files, "l"), Some(0));
    assert!(t.dir.path().join("home/user/keep/k").exists());
    assert_eq!(run(&files, "paru"), Some(0));
    assert!(!files.join("paru").exists());
}
