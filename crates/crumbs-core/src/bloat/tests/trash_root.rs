//! Trashed folders you cannot empty: `needs_root` and the plan they make.

use super::*;
use crate::bloat::trash::needs_root;
use std::os::unix::fs::{MetadataExt, PermissionsExt};

#[test]
fn needs_root_only_for_folders_you_do_not_own() {
    let t = FixtureTree::new();
    let top = t.dir.path().join("files/paru");
    t.write("files/paru/clone/pkg/x", b"x");
    t.write("files/plain", b"p");
    let me = fs::metadata(&top).unwrap().uid();
    assert!(!needs_root(&top, me));
    // A file, or nothing at all, never needs root.
    assert!(!needs_root(&t.dir.path().join("files/plain"), me + 1));
    assert!(!needs_root(&t.dir.path().join("files/none"), me + 1));
    // As seen by someone else, the tree is another user's.
    assert!(needs_root(&top, me + 1));
    // A read-only folder you own is fixed without root.
    let pkg = top.join("clone/pkg");
    fs::set_permissions(&pkg, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(!needs_root(&top, me));
    fs::set_permissions(&pkg, fs::Permissions::from_mode(0o755)).unwrap();
    // A symlink to a folder is not followed.
    std::os::unix::fs::symlink("/", top.join("root-link")).unwrap();
    assert!(!needs_root(&top, me));
}

#[test]
fn trash_root_item_plans_a_root_delete_and_a_user_info_delete() {
    let item = BloatItem {
        size_uncompressed: false,
        size_shared: 0,
        category: Category::Trash,
        path: Some("/home/user/.local/share/Trash/files/paru".into()),
        label: "~/.cache/paru".into(),
        size: Some(10),
        rebuildable: false,
        preselected: false,
        note: None,
        action: ItemAction::Delete,
        scope: Scope::HomeTrashRoot,
        fingerprint: Some(Default::default()),
        extra_paths: vec![(
            "/home/user/.local/share/Trash/info/paru.trashinfo".into(),
            Default::default(),
        )],
        app_id: None,
    };
    let env = FixtureTree::new().env();
    let plan =
        crate::plan::build_clean_plan(&env, &[item], &crate::plan::PlanOptions::default()).unwrap();
    assert_eq!(plan.actions[0].scope, Scope::HomeTrashRoot);
    assert_eq!(plan.actions[1].scope, Scope::HomeTrash);
    assert_eq!(plan.actions[1].depends_on, Some(0));
    assert!(
        plan.notes.iter().any(|n| n == crate::plan::NOTE_TRASH_ROOT),
        "{:?}",
        plan.notes
    );
}
