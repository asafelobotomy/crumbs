//! What the storage commands (`drives`, `big`, `map`, `dupes`, `advice`)
//! report and plan, for the `mcp` server.

use std::path::{Path, PathBuf};

use crumbs_core::Env;
use crumbs_core::advice::advice;
use crumbs_core::big::{self, big_files};
use crumbs_core::config::Config;
use crumbs_core::dupes::{self, Group, dupes};
use crumbs_core::map::{MapOptions, folder_map};
use serde_json::{Value, json};

use super::{Built, Refusal, expand_home, failed, not_found, value};
use crate::cmd::act::Target;
use crate::cmd::context::load_cfg;
use crate::cmd::{big as big_cmd, drives as drives_cmd, dupes as dupes_cmd};
use crate::output::ErrorEntry;

type Data = Result<(Value, Vec<ErrorEntry>), Refusal>;

fn config(env: &Env) -> Result<(Config, Vec<ErrorEntry>), Refusal> {
    load_cfg(env).map_err(failed)
}

/// `p` in the system, `~` expanded. The server has no folder of its own to
/// take a relative path from.
fn absolute(env: &Env, p: &str) -> Result<PathBuf, Refusal> {
    let path = expand_home(env, Path::new(p));
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(Refusal::new(
            2,
            format!("not a full path (it starts with / or ~/): {p}"),
        ))
    }
}

/// A size as the CLI's `--min` takes it, or `default`.
fn size(min: Option<&str>, default: u64) -> Result<u64, Refusal> {
    min.map_or(Ok(default), |s| {
        big_cmd::size(s).map_err(|e| Refusal::new(2, format!("min: {e}")))
    })
}

fn argv(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_string()).collect()
}

/// `drives --json` data and errors.
pub fn drives_data(env: &Env) -> Data {
    let (cfg, notes) = config(env)?;
    let list = crumbs_core::drives::drives(env, u64::from(cfg.low_space_percent));
    Ok((drives_cmd::json_data(&list, cfg.low_space_percent), notes))
}

/// `advice --json` data and errors.
pub fn advice_data(env: &Env) -> Data {
    let (cfg, notes) = config(env)?;
    Ok((json!({ "advice": advice(env, &cfg, env.now()) }), notes))
}

/// `big --json` data and errors.
pub fn big_data(env: &Env, min: Option<&str>, unused_days: u64, limit: usize) -> Data {
    let (cfg, notes) = config(env)?;
    let opts = big::Options {
        min: size(min, big::DEFAULT_MIN)?,
        unused_days,
        limit,
    };
    Ok((value(&big_files(env, &cfg, env.now(), &opts))?, notes))
}

/// `dupes --json` data and errors.
pub fn dupes_data(env: &Env, min: Option<&str>, limit: usize) -> Data {
    let (cfg, notes) = config(env)?;
    let opts = dupes::Options {
        min: size(min, dupes::DEFAULT_MIN)?,
        limit,
        of: None,
    };
    let report = dupes(env, &cfg, env.now(), &opts).map_err(|e| Refusal::new(2, e.to_string()))?;
    Ok((value(&report)?, notes))
}

/// `map --json` data, with only the `limit` biggest folders and those that
/// `grew` names: the whole list is too long for an agent.
pub fn map_data(env: &Env, path: Option<&str>, limit: usize) -> Data {
    let root = match path {
        Some(p) => absolute(env, p)?,
        None => env.unsys(&env.home),
    };
    let mut map = folder_map(env, &root, env.now(), MapOptions::default())
        .map_err(|e| Refusal::new(2, e.to_string()))?;
    let grew = &map.grew;
    let mut listed = 0;
    map.folders.retain(|f| {
        listed += 1;
        listed <= limit || f.path == root || grew.contains(&f.path)
    });
    Ok((value(&map)?, Vec::new()))
}

fn built(target: Target, errors: Vec<ErrorEntry>, cli_command: Vec<String>) -> Built {
    Built {
        targets: vec![target],
        errors,
        after_preview: Vec::new(),
        cli_command,
    }
}

/// `big --trash`: only a file that the listing from `min` holds.
pub fn big_trash(env: &Env, path: &str, min: Option<&str>) -> Result<Built, Refusal> {
    let (cfg, notes) = config(env)?;
    let min = size(min, big::DEFAULT_MIN)?;
    let file = absolute(env, path)?;
    let plan =
        big::trash_plan(env, &cfg, &file, false).map_err(|e| Refusal::new(2, e.to_string()))?;
    let opts = big::Options {
        min,
        unused_days: 0,
        limit: usize::MAX,
    };
    let listed = big_files(env, &cfg, env.now(), &opts);
    if !listed.files.iter().any(|f| f.path == file) {
        return Err(not_found(path));
    }
    let command = argv(&["crumbs", "big", "--trash", &file.to_string_lossy()]);
    Ok(built(big_cmd::target(plan), notes, command))
}

/// A copy to trash, and the one that has to stay.
pub struct TrashCopy {
    path: PathBuf,
    keep: PathBuf,
}

impl TrashCopy {
    /// Refused unless `keep` still holds the same bytes. The user's yes can
    /// come minutes after the preview, and another plan may have taken
    /// `keep` meanwhile.
    pub fn check(&self, env: &Env, cfg: &Config) -> Result<(), Refusal> {
        dupes::trash_plan(env, cfg, &self.path, &self.keep, false)
            .map(|_| ())
            .map_err(|e| Refusal::new(2, format!("{e}; nothing was run, preview again")))
    }
}

/// `dupes --trash`.
pub fn dupes_trash(env: &Env, path: &str, keep: &str) -> Result<(Built, TrashCopy), Refusal> {
    let (cfg, notes) = config(env)?;
    let copy = TrashCopy {
        path: absolute(env, path)?,
        keep: absolute(env, keep)?,
    };
    let plan = dupes::trash_plan(env, &cfg, &copy.path, &copy.keep, false)
        .map_err(|e| Refusal::new(2, e.to_string()))?;
    let (path, keep) = (copy.path.to_string_lossy(), copy.keep.to_string_lossy());
    let command = argv(&["crumbs", "dupes", "--trash", &path, &keep]);
    Ok((built(dupes_cmd::target(plan), notes, command), copy))
}

/// Copies to store once.
pub struct ShareDraft {
    pub groups: Vec<Group>,
    pub preview_text: String,
    pub errors: Vec<ErrorEntry>,
    pub cli_command: Vec<String>,
}

/// `dupes --share` of `path`, or `--share-all` without one.
pub fn dupes_share(
    env: &Env,
    path: Option<&str>,
    min: Option<&str>,
) -> Result<ShareDraft, Refusal> {
    let (cfg, errors) = config(env)?;
    let of = path.map(|p| absolute(env, p)).transpose()?;
    let min_bytes = size(min, dupes::DEFAULT_MIN)?;
    let mut cli_command = argv(&["crumbs", "dupes"]);
    match &of {
        Some(p) => cli_command.extend(argv(&["--share", &p.to_string_lossy()])),
        None => {
            cli_command.push("--share-all".into());
            if let Some(min) = min {
                cli_command.extend(argv(&["--min", min]));
            }
        }
    }
    let report = dupes_cmd::shareable(env, &cfg, of, min_bytes)?;
    Ok(ShareDraft {
        preview_text: dupes_cmd::share_text(env, &report),
        groups: report.groups,
        errors,
        cli_command,
    })
}
