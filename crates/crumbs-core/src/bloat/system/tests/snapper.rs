//! snapper's part of `snapshots`, and pacman's interrupted downloads.

use super::*;
use crate::bloat::system::pkg_cache::CLEAN_DOWNLOADS;
use crate::bloat::system::snapshots::PRUNE_SNAPPER;

/// Runs the root step against a fake `snapper` that lists `listing` and
/// logs every delete as `<config> <number>`.
fn prune(listing: &str, args: &[&str]) -> (bool, Vec<String>) {
    let t = FixtureTree::new();
    let log = t.dir.path().join("deleted");
    t.write_exec(
        "bin/snapper",
        format!(
            "#!/bin/sh\nfor a in \"$@\"; do [ \"$p\" = -c ] && c=$a; p=$a; done\ncase \" $* \" in\n*' list '*) printf '%s' '{listing}' ;;\n*' delete '*) echo \"$c $p\" >> '{}' ;;\nesac\n",
            log.display()
        )
        .as_bytes(),
    );
    let status = std::process::Command::new("/bin/sh")
        .args(["-c", PRUNE_SNAPPER, "crumbs-snapper"])
        .args(args)
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", t.dir.path().join("bin").display()),
        )
        .status()
        .unwrap();
    let log = std::fs::read_to_string(&log).unwrap_or_default();
    (status.success(), log.lines().map(String::from).collect())
}

// number|type|pre-number|default|active|cleanup|userdata
const LIST: &str = "0|single||no|no||
1|single||no|no|timeline|
2|single||no|yes|timeline|
3|single||yes|no|number|
4|single||no|no||
5|single||no|no|number|important=yes
6|pre||no|no|number|
7|post|6|no|no|number|
8|single||no|no|timeline|
9|pre||no|no|number|
10|post|9|no|no|number|
";

#[test]
fn snapper_keeps_the_newest_and_the_protected() {
    // The newest: the pair 9 and 10. 2 is in use, 3 the default, 4 made by
    // hand, 5 important.
    let (ok, gone) = prune(LIST, &["1", "root"]);
    assert!(ok);
    assert_eq!(gone, ["root 8", "root 7", "root 6", "root 1"]);
    let (ok, gone) = prune(LIST, &["3", "root", "home"]);
    assert!(ok);
    assert_eq!(gone, ["root 1", "home 1"]);
    let (ok, gone) = prune(LIST, &["20", "root"]);
    assert!(ok && gone.is_empty(), "{gone:?}");
}

#[test]
fn snapper_step_refuses_odd_input() {
    let odd = "1|single||no|no|timeline|\n2*|single||no|no|timeline|\n9|single||no|no|number|\n";
    let (ok, gone) = prune(odd, &["1", "root"]);
    assert!(!ok && gone.is_empty(), "{gone:?}");
    for bad in ["0", "-1", "x", ""] {
        let (ok, gone) = prune(LIST, &[bad, "root"]);
        assert!(!ok && gone.is_empty(), "keep {bad:?}");
    }
}

#[test]
fn snapshots_offers_snapper_pruning() {
    let t = FixtureTree::new();
    t.write_exec("usr/bin/snapper", b"#!/bin/sh\n");
    t.write_exec("usr/bin/sh", b"#!/bin/sh\n");
    // Installed but never set up.
    let rep = scan(&t, &FakeRunner::new(), Category::Snapshots);
    assert!(rep.unavailable.is_none() && rep.items.is_empty(), "{rep:?}");
    t.write("etc/snapper/configs/root", b"");
    t.write("etc/snapper/configs/home", b"");
    t.write("etc/snapper/configs/odd name", b"");
    t.write("etc/snapper/configs/-c", b"");
    let rep = scan(&t, &FakeRunner::new(), Category::Snapshots);
    assert_eq!(rep.items.len(), 1);
    let i = &rep.items[0];
    assert_eq!(
        i.label,
        "snapper snapshots beyond the newest 3 of home, root (counted when cleaned)"
    );
    assert!(!i.preselected, "opt-in");
    assert_eq!(
        i.action,
        priv_action(
            "sh",
            &["-c", PRUNE_SNAPPER, "crumbs-snapper", "3", "home", "root"]
        )
    );
}

#[test]
fn interrupted_downloads_are_offered_unless_pacman_runs() {
    let t = FixtureTree::new();
    t.write_exec("usr/bin/pacman", b"#!/bin/sh\n");
    t.write_exec("usr/bin/sh", b"#!/bin/sh\n");
    t.mkdir("var/cache/pacman/pkg/download-aB3xYz");
    t.mkdir("var/cache/pacman/pkg/download-other-folder");
    t.write("var/cache/pacman/pkg/download-123456", b"a file");
    let of = |rep: CategoryReport| {
        rep.items
            .into_iter()
            .find(|i| i.label.contains("interrupted"))
    };
    let i = of(scan(&t, &FakeRunner::new(), Category::PkgCache)).unwrap();
    assert_eq!(i.label, "1 interrupted pacman download");
    assert!(i.preselected && i.size.is_none());
    assert_eq!(
        i.action,
        priv_action("sh", &["-c", CLEAN_DOWNLOADS, "crumbs-downloads"])
    );
    t.write("var/lib/pacman/db.lck", b"");
    let i = of(scan(&t, &FakeRunner::new(), Category::PkgCache)).unwrap();
    assert!(!i.preselected);
    assert_eq!(i.note.as_deref(), Some("pacman is running"));
}
