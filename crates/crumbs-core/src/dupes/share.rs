//! Storing several identical files once. The kernel does it
//! (`FIDEDUPERANGE`): it locks both files, compares the bytes itself, and
//! only then lets one use the other's storage. Each file keeps its content,
//! name, dates and permissions, and changing one later leaves the others
//! alone. A file that differs is left as it was.

use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rustix::ioctl::{Opcode, Updater, ioctl, opcode};
use serde::Serialize;

use super::{Copy, Group};
use crate::config::{Config, glob_match};
use crate::env::Env;
use crate::error::CoreError;
use crate::executor::files::open_regular_nofollow;
use crate::history::{HistoryAction, HistoryEntry, KIND_DUPES, append, next_batch_id, now_rfc3339};

/// At most this much per call: the most btrfs takes, and a multiple of
/// every block size.
const STEP: u64 = 16 * 1024 * 1024;

/// `struct file_dedupe_range` with its one `file_dedupe_range_info`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Request {
    src_offset: u64,
    src_length: u64,
    dest_count: u16,
    reserved1: u16,
    reserved2: u32,
    dest_fd: i64,
    dest_offset: u64,
    bytes_deduped: u64,
    status: i32,
    reserved: u32,
}

const _: () = assert!(size_of::<Request>() == 24 + 32);

/// `FIDEDUPERANGE`: `_IOWR(0x94, 54, struct file_dedupe_range)`, sized by
/// the header alone (24 bytes).
const FIDEDUPERANGE: Opcode = opcode::read_write::<[u64; 3]>(0x94, 54);
/// `FILE_DEDUPE_RANGE_DIFFERS`.
const DIFFERS: i32 = 1;

/// What was done, in the shape of the JSON of any other action.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename = "share")]
pub struct ShareAction {
    pub path: PathBuf,
    /// The copy whose storage it uses now.
    pub with: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct Shared {
    pub action: ShareAction,
    pub ok: bool,
    pub error: Option<String>,
    pub history_id: String,
    pub freed: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ShareReport {
    pub batch: String,
    pub results: Vec<Shared>,
    pub freed: u64,
}

/// Lets `dest` use `src`'s storage for all `len` bytes both hold.
fn share_all(src: &File, dest: &File, len: u64) -> Result<(), String> {
    let mut at = 0;
    while at < len {
        let mut request = Request {
            src_offset: at,
            src_length: STEP.min(len - at),
            dest_count: 1,
            dest_fd: i64::from(dest.as_raw_fd()),
            dest_offset: at,
            ..Request::default()
        };
        // SAFETY: `FIDEDUPERANGE` is the kernel's opcode for `struct
        // file_dedupe_range`, whose layout with one destination `Request`
        // repeats (size checked above). The kernel reads `dest_count` = 1
        // destinations and writes only their results.
        unsafe { ioctl(src, Updater::<FIDEDUPERANGE, Request>::new(&mut request)) }
            .map_err(|e| io::Error::from(e).to_string())?;
        match request.status {
            0 if request.bytes_deduped > 0 => at += request.bytes_deduped,
            0 => return Err("the filesystem did nothing".into()),
            DIFFERS => return Err("it changed and is not the same any more".into()),
            e => return Err(io::Error::from_raw_os_error(-e).to_string()),
        }
    }
    Ok(())
}

/// Why crumbs leaves the file's storage alone, or `None`.
fn kept_out(env: &Env, cfg: &Config, path: &Path, file: &File) -> Option<&'static str> {
    let shown = path.to_string_lossy();
    if cfg.protect.iter().any(|p| path.starts_with(p))
        || cfg.exclude.iter().any(|p| glob_match(p, &shown))
    {
        Some("in a folder you protected")
    } else if !file.metadata().is_ok_and(|m| m.uid() == env.uid) {
        Some("not your file")
    } else {
        None
    }
}

fn share_one(env: &Env, cfg: &Config, len: u64, src: &Path, dest: &Path) -> Result<(), String> {
    let open = |p: &Path| {
        let file = open_regular_nofollow(&env.sys_path(p)).map_err(|e| e.to_string())?;
        if let Some(why) = kept_out(env, cfg, p, &file) {
            return Err(why.to_string());
        }
        if !file.metadata().is_ok_and(|m| m.len() == len) {
            return Err("it changed and is not the same any more".to_string());
        }
        Ok(file)
    };
    share_all(&open(src)?, &open(dest)?, len)
}

/// Stores the content of each group once per filesystem that can, keeping
/// every file.
pub fn share(env: &Env, cfg: &Config, groups: &[Group]) -> Result<ShareReport, CoreError> {
    let mut report = ShareReport {
        batch: next_batch_id(env),
        results: Vec::new(),
        freed: 0,
    };
    for group in groups {
        let mut pools: Vec<&str> = Vec::new();
        for pool in group.copies.iter().filter_map(|c| c.spot.pool.as_deref()) {
            if !pools.contains(&pool) {
                pools.push(pool);
            }
        }
        for pool in pools {
            let mut copies: Vec<&Copy> = group
                .copies
                .iter()
                .filter(|c| c.spot.pool.as_deref() == Some(pool))
                .collect();
            // The others take the storage of the copy that would free least.
            copies.sort_by_key(|c| c.size);
            let Some((keep, others)) = copies.split_first() else {
                continue;
            };
            for c in others.iter().filter(|c| !c.spot.same(&keep.spot)) {
                let done = share_one(env, cfg, group.len, &keep.path, &c.path);
                let one = Shared {
                    action: ShareAction {
                        path: c.path.clone(),
                        with: keep.path.clone(),
                    },
                    ok: done.is_ok(),
                    freed: if done.is_ok() { c.size } else { 0 },
                    error: done.err(),
                    history_id: format!("{}-{}", report.batch, report.results.len()),
                };
                append(env, &[entry(&report.batch, &one)])?;
                report.freed += one.freed;
                report.results.push(one);
            }
        }
    }
    Ok(report)
}

fn entry(batch: &str, done: &Shared) -> HistoryEntry {
    HistoryEntry {
        id: done.history_id.clone(),
        batch: batch.into(),
        time: now_rfc3339(),
        action: HistoryAction::Share,
        path: done.action.path.clone(),
        trashed: None,
        backup: None,
        size: done.freed,
        ok: done.ok,
        error: done.error.clone(),
        app_id: None,
        restores: None,
        argv: None,
        packages: None,
        source: None,
        kind: Some(KIND_DUPES.into()),
        scope: None,
    }
}
