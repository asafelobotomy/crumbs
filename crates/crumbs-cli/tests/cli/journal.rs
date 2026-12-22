//! What a background run (a systemd service) writes: coded lines uQ can explain.

use std::os::unix::fs::MetadataExt;

use super::*;

/// Runs `args` with stderr in a file, named by `JOURNAL_STREAM` when `journal`; what it holds.
fn stderr_of(t: &FixtureTree, args: &[&str], journal: bool) -> String {
    let path = t.dir.path().join("stderr");
    let file = std::fs::File::create(&path).unwrap();
    let meta = file.metadata().unwrap();
    // Another stream: what a program started by a service inherits.
    let ino = if journal { meta.ino() } else { 1 };
    std::process::Command::new(assert_cmd::cargo::cargo_bin!("crumbs"))
        .args(args)
        .env("CRUMBS_ROOT", t.dir.path())
        .env("JOURNAL_STREAM", format!("{}:{ino}", meta.dev()))
        .stdout(std::process::Stdio::null())
        .stderr(file)
        .status()
        .unwrap();
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn a_background_run_logs_codes_and_a_person_reads_plain_errors() {
    let t = FixtureTree::new();
    t.write("/home/user/.config/crumbs/config.toml", b"nonsense");
    let args = ["upkeep", "--run"];
    let log = stderr_of(&t, &args, true);
    assert!(
        log.starts_with("<3>crumbs: [CRUMBS-002] config.toml:"),
        "{log}"
    );
    assert!(log.lines().all(|l| l.starts_with("<3>")), "{log}");
    let text = stderr_of(&t, &args, false);
    assert!(text.starts_with("error: config.toml:"), "{text}");
}

#[test]
fn a_source_that_failed_is_a_coded_warning() {
    let t = fixture(FLATPAK_FAIL);
    let log = stderr_of(&t, &["upkeep", "--run"], true);
    assert!(log.contains("<4>crumbs: [CRUMBS-003] flatpak:"), "{log}");
}
