//! Errors and warnings on stderr. In a terminal, or for a program that reads
//! them, they are `error: …` and `warning: …`. A background run (the upkeep
//! timer, the low-space warning) writes to the journal, where each one gets a
//! code from `uq/diag/crumbs.toml`, so uQ can explain it.

use std::io::Write;

use super::context::{note_line, notes_text};
use crate::output::ErrorEntry;
use crate::uq_problem;

/// `msg` (sanitised by the caller) as the error that stopped the command.
pub fn error(msg: &str) -> std::io::Result<()> {
    if uq_problem::journal() {
        uq_problem::error("crumbs", &format!("[CRUMBS-002] {msg}"));
        return Ok(());
    }
    writeln!(anstream::stderr().lock(), "error: {msg}")
}

/// Notes as `warning: <source>: <message>`, or for `config` as
/// `warning: <message>`.
pub fn print_notes(notes: &[ErrorEntry]) -> std::io::Result<()> {
    if uq_problem::journal() {
        for n in notes {
            uq_problem::warn("crumbs", &format!("[CRUMBS-003] {}", note_line(n)));
        }
        return Ok(());
    }
    anstream::stderr()
        .lock()
        .write_all(notes_text(notes).as_bytes())
}

/// The history could not be made private.
pub fn history(msg: &str) {
    if uq_problem::journal() {
        uq_problem::warn("crumbs", &format!("[CRUMBS-001] history: {msg}"));
    } else {
        let _ = writeln!(anstream::stderr().lock(), "warning: history: {msg}");
    }
}

/// After a background run whose report names what failed.
pub fn not_all_removed(failed: usize) {
    if uq_problem::journal() {
        uq_problem::warn(
            "crumbs",
            &format!("[CRUMBS-004] not deleted: {failed} (see the lines above)"),
        );
    }
}

/// The low-space warning `title` could not be shown.
pub fn not_shown(title: &str, why: &str) {
    uq_problem::warn("crumbs", &format!("[CRUMBS-005] {title}: {why}"));
}
