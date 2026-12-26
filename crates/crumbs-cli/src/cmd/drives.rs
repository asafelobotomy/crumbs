//! `crumbs drives`: the mounted drives and how full each is.

use std::process::ExitCode;

use crumbs_core::Env;
use crumbs_core::drives::{Drive, drives};
use serde_json::json;

use super::context::load_cfg;
use super::problems::print_notes;
use super::render::sanitise;
use crate::output::{fmt_size, print_json_entries, print_table};

/// `drives --json` data.
pub(super) fn json_data(list: &[Drive], low_space_percent: u32) -> serde_json::Value {
    json!({ "drives": list, "low_space_percent": low_space_percent })
}

pub fn run(env: &Env, json: bool) -> anyhow::Result<ExitCode> {
    let (cfg, notes) = load_cfg(env)?;
    let list = drives(env, u64::from(cfg.low_space_percent));
    if json {
        let data = json_data(&list, cfg.low_space_percent);
        print_json_entries("drives", &data, &notes)?;
        return Ok(ExitCode::SUCCESS);
    }
    let rows: Vec<Vec<String>> = list
        .iter()
        .map(|d| {
            vec![
                sanitise(&d.mount.to_string_lossy()),
                fmt_size(d.used),
                fmt_size(d.available),
                fmt_size(d.total),
                format!("{}%", 100 - d.free_percent().min(100)),
                if d.low { "low on space" } else { "" }.into(),
            ]
        })
        .collect();
    print_table(&["DRIVE", "USED", "FREE", "TOTAL", "FULL", ""], &rows)?;
    print_notes(&notes)?;
    Ok(ExitCode::SUCCESS)
}
