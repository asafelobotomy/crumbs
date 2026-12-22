//! `crumbs advice`: space crumbs sees but leaves to you or another app.

use std::io::Write;
use std::process::ExitCode;

use crumbs_core::Env;
use crumbs_core::advice::advice;
use serde_json::json;

use super::context::load_cfg;
use super::problems::print_notes;
use super::render::{sanitise, shown_path};
use crate::output::{fmt_size, print_json_entries};

pub fn run(env: &Env, json: bool) -> anyhow::Result<ExitCode> {
    let (cfg, notes) = load_cfg(env)?;
    let list = advice(env, &cfg, env.now());
    if json {
        print_json_entries("advice", &json!({ "advice": list }), &notes)?;
        return Ok(ExitCode::SUCCESS);
    }
    let mut out = anstream::stdout().lock();
    if list.is_empty() {
        writeln!(out, "Nothing worth pointing out.")?;
    }
    for a in &list {
        let size = a.bytes.map_or_else(String::new, fmt_size);
        writeln!(out, "{size:>10}  {}", sanitise(&a.title))?;
        writeln!(out, "            {}", sanitise(&a.detail))?;
        if let Some(p) = &a.path {
            writeln!(out, "            {}", shown_path(env, p))?;
        }
        if let Some(c) = &a.command {
            writeln!(out, "            $ {}", sanitise(c))?;
        }
    }
    drop(out);
    print_notes(&notes)?;
    Ok(ExitCode::SUCCESS)
}
