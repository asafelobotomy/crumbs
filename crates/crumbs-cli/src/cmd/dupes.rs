//! `crumbs dupes`: files you have more than once. `--share` keeps every
//! copy and stores the content once; `--trash` moves one copy to the trash.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Args;
use crumbs_core::Env;
use crumbs_core::config::Config;
use crumbs_core::dupes::{Group, Options, dupes, share, trash_plan};
use crumbs_core::plan::NOTE_UNCOMPRESSED;
use serde_json::json;

use super::act::{ActFlags, Out, Target, apply, precheck};
use super::big::size;
use super::build::expand_home;
use super::context::load_cfg;
use super::problems::print_notes;
use super::render::{sanitise, shown_path};
use crate::output::{ErrorEntry, fmt_size, print_json_entries};
use crate::prompt;

const NOTHING: &str = "no copies here can be stored once: that needs a Btrfs or XFS drive";

#[derive(Args, Debug)]
pub struct DupesArgs {
    /// Smallest size to compare: digits and an optional K, M, G or T
    #[arg(long, value_name = "SIZE", default_value = "1M", value_parser = size)]
    pub min: u64,
    /// Number of groups to list
    #[arg(long, default_value_t = 50)]
    pub limit: usize,
    /// Keep every copy of this file and store the content once (Btrfs, XFS)
    #[arg(long, value_name = "PATH", conflicts_with_all = ["share_all", "trash"])]
    pub share: Option<PathBuf>,
    /// The same for every file you have more than once
    #[arg(long, conflicts_with = "trash")]
    pub share_all: bool,
    /// Move a copy to the trash (home folder only) while KEEP, another copy,
    /// stays; the two are compared first
    #[arg(long, num_args = 2, value_names = ["PATH", "KEEP"])]
    pub trash: Option<Vec<PathBuf>>,
    #[command(flatten)]
    pub act: ActFlags,
}

pub fn run(env: &Env, args: &DupesArgs) -> anyhow::Result<ExitCode> {
    let act = &args.act;
    let out = Out {
        command: "dupes",
        json: act.json,
    };
    if act.interactive {
        return out.fail(2, "dupes has no checklist: name a file");
    }
    let sharing = args.share.is_some() || args.share_all;
    if !sharing && args.trash.is_none() {
        if act.dry_run || act.yes || act.permanent || act.force || act.close_running {
            return out.fail(2, "these flags need --share, --share-all or --trash");
        }
        return list(env, args);
    }
    if sharing && act.permanent {
        return out.fail(
            2,
            "sharing removes nothing, so --permanent means nothing here",
        );
    }
    if let Some(code) = precheck(out, act)? {
        return Ok(code);
    }
    let (cfg, notes) = load_cfg(env)?;
    if let Some([path, keep]) = args.trash.as_deref() {
        let (path, keep) = (expand_home(env, path), expand_home(env, keep));
        let plan = match trash_plan(env, &cfg, &path, &keep, act.permanent) {
            Ok(plan) => plan,
            Err(e) => return out.fail(2, &e.to_string()),
        };
        let targets = [Target {
            heading: "Duplicate file".into(),
            app: None,
            plan,
        }];
        return apply(env, &cfg, &notes, out, &targets, act, &[]);
    }
    store_once(env, args, &cfg, &notes, out)
}

/// `--share` and `--share-all`.
fn store_once(
    env: &Env,
    args: &DupesArgs,
    cfg: &Config,
    notes: &[ErrorEntry],
    out: Out,
) -> anyhow::Result<ExitCode> {
    let opts = Options {
        min: args.min,
        limit: usize::MAX,
        of: args.share.as_ref().map(|p| expand_home(env, p)),
    };
    let mut report = match dupes(env, cfg, env.now(), &opts) {
        Ok(report) => report,
        Err(e) => return out.fail(2, &e.to_string()),
    };
    if args.share.is_some() && report.groups.is_empty() {
        return out.fail(1, "found no other copy of this file");
    }
    report.groups.retain(|g| g.can_share);
    if report.groups.is_empty() {
        return out.fail(1, NOTHING);
    }
    if !out.json {
        print_groups(env, &report.groups)?;
        writeln!(
            anstream::stdout().lock(),
            "every copy stays; storing each once frees {}",
            fmt_size(report.share_saves)
        )?;
        print_uncompressed(&report.groups)?;
        print_notes(notes)?;
    }
    if args.act.dry_run {
        if out.json {
            print_json_entries(
                "dupes",
                &json!({ "groups": report.groups, "report": null }),
                notes,
            )?;
        }
        return Ok(ExitCode::SUCCESS);
    }
    if !args.act.yes && !prompt::confirm("Proceed?")? {
        return Ok(ExitCode::from(1));
    }
    let done = share(env, cfg, &report.groups)?;
    let failed: Vec<_> = done.results.iter().filter(|f| !f.ok).collect();
    if out.json {
        print_json_entries(
            "dupes",
            &json!({ "groups": report.groups, "report": [done] }),
            notes,
        )?;
    } else {
        for f in &failed {
            anstream::eprintln!(
                "failed: {}: {}",
                shown_path(env, &f.action.path),
                sanitise(f.error.as_deref().unwrap_or("unknown"))
            );
        }
        writeln!(
            anstream::stdout().lock(),
            "freed {}; every file is still there",
            fmt_size(done.freed)
        )?;
    }
    Ok(ExitCode::from(if failed.is_empty() { 0 } else { 3 }))
}

fn print_groups(env: &Env, groups: &[Group]) -> anyhow::Result<()> {
    let mut to = anstream::stdout().lock();
    for g in groups {
        writeln!(
            to,
            "{} each, {} copies, {} extra",
            fmt_size(g.len),
            g.copies.len(),
            fmt_size(g.extra)
        )?;
        for c in &g.copies {
            let shares = if c.shares {
                "  (stored once already)"
            } else {
                ""
            };
            writeln!(to, "    {}{shares}", shown_path(env, &c.path))?;
        }
    }
    Ok(())
}

fn print_uncompressed(groups: &[Group]) -> std::io::Result<()> {
    if groups.iter().any(|g| g.size_uncompressed) {
        writeln!(anstream::stdout().lock(), "note: {NOTE_UNCOMPRESSED}")?;
    }
    Ok(())
}

fn list(env: &Env, args: &DupesArgs) -> anyhow::Result<ExitCode> {
    let (cfg, notes) = load_cfg(env)?;
    let opts = Options {
        min: args.min,
        limit: args.limit,
        of: None,
    };
    let report = dupes(env, &cfg, env.now(), &opts)?;
    if args.act.json {
        print_json_entries("dupes", &report, &notes)?;
        return Ok(ExitCode::SUCCESS);
    }
    print_groups(env, &report.groups)?;
    let mut to = anstream::stdout().lock();
    writeln!(
        to,
        "\n{} files of {} or more are here more than once; the extra copies take {}",
        report.found,
        fmt_size(args.min),
        fmt_size(report.extra)
    )?;
    if report.share_saves > 0 {
        writeln!(
            to,
            "`crumbs dupes --share-all` keeps every copy and frees {}",
            fmt_size(report.share_saves)
        )?;
    }
    drop(to);
    print_uncompressed(&report.groups)?;
    print_notes(&notes)?;
    Ok(ExitCode::SUCCESS)
}
