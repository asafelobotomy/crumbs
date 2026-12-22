//! `crumbs upkeep`: empties what has been in the trash for a while and
//! caches nothing has used for longer. `--enable` lets it run once a day,
//! by the user timer `crumbs-upkeep`; it is off until then.

use std::io::Write;
use std::process::ExitCode;

use clap::Args;
use crumbs_core::Env;
use crumbs_core::bloat::{ScanContext, scan_all};
use crumbs_core::command::SystemRunner;
use crumbs_core::history::{HistoryEntry, KIND_UPKEEP, read_history};
use crumbs_core::map::{MapOptions, folder_map};
use crumbs_core::plan::{PlanOptions, build_clean_plan};
use crumbs_core::upkeep::{CACHES, categories, pick, records_use};
use serde_json::json;

use super::act::{ActFlags, Out, Target, apply};
use super::context::{ScanSetup, load_cfg, unit};
use super::problems::print_notes;
use crate::output::{ErrorEntry, fmt_size, print_json_entries};
use crate::uq_problem;

const UNIT: &str = "crumbs-upkeep.timer";
const NO_RECORD: &str = "caches are left alone: the drive with your caches does not record when a \
                         file is opened (noatime)";
const NOTHING: &str = "nothing is old enough yet";

#[derive(Args, Debug)]
pub struct UpkeepArgs {
    /// Do it once a day from now on, without asking
    #[arg(long, conflicts_with_all = ["disable", "status", "run"])]
    pub enable: bool,
    /// Stop doing it
    #[arg(long, conflicts_with_all = ["status", "run"])]
    pub disable: bool,
    /// Say whether it is on, and what it did last
    #[arg(long, conflicts_with = "run")]
    pub status: bool,
    /// Do it now (without this, only show what is old enough)
    #[arg(long)]
    pub run: bool,
    /// Machine-readable output
    #[arg(long)]
    pub json: bool,
}

pub fn run(env: &Env, args: &UpkeepArgs) -> anyhow::Result<ExitCode> {
    let out = Out {
        command: "upkeep",
        json: args.json,
    };
    if args.enable || args.disable || args.status {
        return switch(env, args, out);
    }
    let setup = ScanSetup::load(env)?;
    let mut errors: Vec<ErrorEntry> = setup.inv.errors.iter().map(ErrorEntry::from).collect();
    let mut which = categories(&setup.cfg);
    if !errors.is_empty() {
        // Without the whole list of apps, one that runs could be missed.
        which.retain(|c| !CACHES.contains(c));
        errors.push(ErrorEntry::new(
            "upkeep",
            "caches are left alone: not every app could be listed".into(),
        ));
    }
    if !tracked(env) {
        which.retain(|c| !CACHES.contains(c));
        if uq_problem::journal() {
            // Every day the same on such a drive: said, but no problem to look at.
            // uq-diag: passed on
            uq_problem::problem(uq_problem::Level::Info, "crumbs", NO_RECORD);
        } else {
            errors.push(ErrorEntry::new("upkeep", NO_RECORD.into()));
        }
    }
    let cx = ScanContext {
        env,
        cfg: &setup.cfg,
        inv: &setup.inv,
        runner: &SystemRunner::new(),
        now: env.now(),
    };
    let mut items = Vec::new();
    for report in scan_all(&cx, &which).categories {
        errors.extend(
            report
                .error
                .map(|m| ErrorEntry::new(report.category.as_str(), m)),
        );
        items.extend(report.items);
    }
    errors.extend(setup.notes);
    let items = pick(env, &setup.cfg, env.now(), items);
    if args.run {
        // Something to compare with when you ask what grew.
        let home = env.unsys(&env.home);
        if let Err(e) = folder_map(env, &home, env.now(), MapOptions::default()) {
            errors.push(ErrorEntry::new("map", e.to_string()));
        }
    }
    if items.is_empty() {
        if args.json {
            let report = if args.run { json!([]) } else { json!(null) };
            print_json_entries("upkeep", &json!({ "plans": [], "report": report }), &errors)?;
        } else {
            writeln!(anstream::stdout().lock(), "{NOTHING}")?;
            print_notes(&errors)?;
        }
        return Ok(ExitCode::SUCCESS);
    }
    let mut plan = build_clean_plan(env, &items, &PlanOptions::default())?;
    plan.kind = Some(KIND_UPKEEP.into());
    let targets = [Target {
        heading: "Upkeep".into(),
        app: None,
        plan,
    }];
    let act = ActFlags {
        interactive: false,
        dry_run: !args.run,
        yes: args.run,
        permanent: false,
        force: false,
        close_running: false,
        json: args.json,
    };
    apply(env, &setup.cfg, &errors, out, &targets, &act, &[])
}

/// Whether it can be told which caches are unused.
fn tracked(env: &Env) -> bool {
    // A home without caches yet is judged by its drive.
    let home = env.unsys(&env.home);
    let caches = env.unsys(&env.cache_home);
    records_use(
        env,
        if env.cache_home.is_dir() {
            &caches
        } else {
            &home
        },
    )
}

/// The entries of the newest upkeep batch.
fn last(env: &Env) -> Vec<HistoryEntry> {
    let (mut entries, _) = read_history(env).unwrap_or_default();
    entries.retain(|e| e.kind.as_deref() == Some(KIND_UPKEEP));
    if let Some(batch) = entries.last().map(|e| e.batch.clone()) {
        entries.retain(|e| e.batch == batch);
    }
    entries
}

/// Turns the user timer on or off, and says which it is.
fn switch(env: &Env, args: &UpkeepArgs, out: Out) -> anyhow::Result<ExitCode> {
    let (cfg, notes) = load_cfg(env)?;
    let want = (args.enable || args.disable).then_some(args.enable);
    let on = match unit(env, UNIT, want) {
        Ok(on) => on,
        Err(why) => return out.fail(1, &why),
    };
    let last = last(env);
    let freed: u64 = last.iter().filter(|e| e.ok).map(|e| e.size).sum();
    if args.json {
        let data = json!({
            "enabled": on,
            "trash_days": cfg.upkeep_trash_days,
            "cache_days": cfg.upkeep_cache_days,
            "tracks_use": tracked(env),
            "last": last.first().map(|e| json!({ "time": e.time, "freed": freed })),
        });
        print_json_entries("upkeep", &data, &notes)?;
        return Ok(ExitCode::SUCCESS);
    }
    let mut to = anstream::stdout().lock();
    if on {
        writeln!(
            to,
            "Upkeep is on: once a day it deletes what has been in the trash for {} days and \
             caches unused for {} days.",
            cfg.upkeep_trash_days, cfg.upkeep_cache_days
        )?;
    } else {
        writeln!(to, "Upkeep is off.")?;
    }
    if !tracked(env) {
        writeln!(to, "Note: {NO_RECORD}.")?;
    }
    if let Some(e) = last.first() {
        writeln!(to, "It last freed {} ({}).", fmt_size(freed), e.time)?;
    }
    drop(to);
    print_notes(&notes)?;
    Ok(ExitCode::SUCCESS)
}
