//! `crumbs big`: your biggest files, and moving one of them to the trash.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Args;
use crumbs_core::Env;
use crumbs_core::big::{DEFAULT_MIN, Options, big_files, trash_plan};
use crumbs_core::config::journal_size_bytes;
use crumbs_core::plan::Plan;

use super::act::{ActFlags, Out, Target, apply, precheck};
use super::build::expand_home;
use super::context::load_cfg;
use super::problems::print_notes;
use super::render::shown_path;
use crate::output::{fmt_size, print_json_entries, print_table};

#[derive(Args, Debug)]
pub struct BigArgs {
    /// Smallest size to list: digits and an optional K, M, G or T
    #[arg(long, value_name = "SIZE", default_value = "100M", value_parser = size)]
    pub min: u64,
    /// Only files not opened or changed for this many days
    #[arg(long, value_name = "DAYS", default_value_t = 0)]
    pub unused: u64,
    /// Number of files to list
    #[arg(long, default_value_t = 50)]
    pub limit: usize,
    /// Move this file to the trash instead of listing (home folder only)
    #[arg(long, value_name = "PATH")]
    pub trash: Option<PathBuf>,
    #[command(flatten)]
    pub act: ActFlags,
}

pub(super) fn size(s: &str) -> Result<u64, String> {
    journal_size_bytes(s)
        .filter(|b| *b > 0)
        .ok_or_else(|| "use digits and an optional K, M, G or T, such as 500M".into())
}

pub fn run(env: &Env, args: &BigArgs) -> anyhow::Result<ExitCode> {
    let act = &args.act;
    let out = Out {
        command: "big",
        json: act.json,
    };
    if act.interactive {
        return out.fail(2, "big has no checklist: name a file with --trash");
    }
    let Some(path) = &args.trash else {
        if act.dry_run || act.yes || act.permanent || act.force || act.close_running {
            return out.fail(2, "--dry-run, --yes, --permanent and --force need --trash");
        }
        return list(env, args);
    };
    if let Some(code) = precheck(out, act)? {
        return Ok(code);
    }
    let (cfg, notes) = load_cfg(env)?;
    let path = expand_home(env, path);
    let plan = match trash_plan(env, &cfg, &path, act.permanent) {
        Ok(plan) => plan,
        Err(e) => return out.fail(2, &e.to_string()),
    };
    let targets = [target(plan)];
    apply(env, &cfg, &notes, out, &targets, act, &[])
}

/// The plan that trashes the file, under its preview heading.
pub(super) fn target(plan: Plan) -> Target {
    Target {
        heading: "Big file".into(),
        app: None,
        plan,
    }
}

fn list(env: &Env, args: &BigArgs) -> anyhow::Result<ExitCode> {
    let (cfg, notes) = load_cfg(env)?;
    let report = big_files(
        env,
        &cfg,
        env.now(),
        &Options {
            min: args.min,
            unused_days: args.unused,
            limit: args.limit,
        },
    );
    if args.act.json {
        print_json_entries("big", &report, &notes)?;
        return Ok(ExitCode::SUCCESS);
    }
    let rows: Vec<Vec<String>> = report
        .files
        .iter()
        .map(|f| {
            vec![
                fmt_size(f.size + f.size_shared),
                match f.unused_days {
                    0 => "today".into(),
                    n => format!("{n}d ago"),
                },
                f.kind.into(),
                shown_path(env, &f.path),
            ]
        })
        .collect();
    print_table(&["SIZE", "LAST USED", "KIND", "PATH"], &rows)?;
    writeln!(
        anstream::stdout().lock(),
        "\n{} files of {} or more, {}",
        report.found,
        fmt_size(if args.min == 0 { DEFAULT_MIN } else { args.min }),
        fmt_size(report.total)
    )?;
    print_notes(&notes)?;
    Ok(ExitCode::SUCCESS)
}
