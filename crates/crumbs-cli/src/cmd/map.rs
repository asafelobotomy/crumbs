//! `crumbs map`: which folders take the space, and which grew.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Args;
use crumbs_core::Env;
use crumbs_core::map::{Folder, MapOptions, folder_map};

use super::act::Out;
use super::build::expand_home;
use super::render::shown_path;
use crate::output::{fmt_size, print_json_entries, print_table};

#[derive(Args, Debug)]
pub struct MapArgs {
    /// The folder to look at (default: your home folder)
    pub path: Option<PathBuf>,
    /// Machine-readable output: every big folder below, not only the first level
    #[arg(long)]
    pub json: bool,
}

/// `+1.2 GiB`, `-300.0 MiB`, or nothing when it is about the same.
fn change(f: &Folder) -> String {
    const SMALLEST: u64 = 1024 * 1024;
    match f.before {
        Some(b) if f.size >= b + SMALLEST => format!("+{}", fmt_size(f.size - b)),
        Some(b) if b >= f.size + SMALLEST => format!("-{}", fmt_size(b - f.size)),
        _ => String::new(),
    }
}

pub fn run(env: &Env, args: &MapArgs) -> anyhow::Result<ExitCode> {
    let out = Out {
        command: "map",
        json: args.json,
    };
    let root = match &args.path {
        Some(path) => expand_home(env, path),
        None => env.unsys(&env.home),
    };
    let map = match folder_map(env, &root, env.now(), MapOptions::default()) {
        Ok(map) => map,
        Err(e) => return out.fail(2, &e.to_string()),
    };
    if args.json {
        print_json_entries("map", &map, &[])?;
        return Ok(ExitCode::SUCCESS);
    }
    let day = |t: &str| t.get(..10).unwrap_or(t).to_string();
    let rows: Vec<Vec<String>> = map
        .folders
        .iter()
        .filter(|f| f.path.parent() == Some(&root))
        .map(|f| vec![fmt_size(f.size), change(f), shown_path(env, &f.path)])
        .collect();
    print_table(&["SIZE", "CHANGE", "FOLDER"], &rows)?;
    let mut to = anstream::stdout().lock();
    if let Some(all) = map.folders.iter().find(|f| f.path == root) {
        writeln!(to, "\n{} in {}", fmt_size(all.size), shown_path(env, &root))?;
    }
    match &map.since {
        None => writeln!(to, "what grew: compared from now on, starting tomorrow")?,
        Some(t) if map.grew.is_empty() => writeln!(to, "nothing grew much since {}", day(t))?,
        Some(t) => {
            writeln!(to, "grew most since {}:", day(t))?;
            for f in map
                .grew
                .iter()
                .filter_map(|p| map.folders.iter().find(|f| f.path == *p))
            {
                writeln!(to, "    {}  {}", change(f), shown_path(env, &f.path))?;
            }
        }
    }
    if map.unread > 0 {
        writeln!(to, "{} folders could not be read", map.unread)?;
    }
    Ok(ExitCode::SUCCESS)
}
