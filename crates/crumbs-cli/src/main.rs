mod cmd;
#[cfg(feature = "mcp")]
mod mcp;
mod output;
mod prompt;
#[rustfmt::skip]
#[allow(dead_code)]
mod uq_problem; // uQ's native/uq-diag, vendored unchanged

#[cfg(debug_assertions)]
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use crumbs_core::Env;

#[derive(Parser)]
#[command(
    name = "crumbs",
    version,
    about = "Uninstall Linux apps and their leftovers"
)]
struct Cli {
    /// Treat this directory as the filesystem root (debug builds only)
    #[cfg(debug_assertions)]
    #[arg(long, env = "CRUMBS_ROOT", hide = true, global = true)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List and inspect installed apps
    #[command(subcommand)]
    Apps(cmd::apps::AppsCmd),
    /// Remove apps and their leftovers (to the trash by default)
    Uninstall(cmd::uninstall::UninstallArgs),
    /// List per-user files that belong to no installed app, or clean them
    Orphans(cmd::orphans::OrphansArgs),
    /// Show past removals, newest first
    History {
        /// Number of batches to show
        #[arg(long, default_value_t = 20)]
        limit: usize,
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Undo removals: a batch id, an entry id or an original path
    Restore {
        /// Batch ids, entry ids or absolute original paths
        #[arg(required = true)]
        selectors: Vec<String>,
        /// Check what would be restored and stop
        #[arg(long)]
        dry_run: bool,
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Find reclaimable space: caches, trash, temp files and more (read-only)
    Scan(cmd::scan::ScanArgs),
    /// Free reclaimable space (to the trash by default)
    Clean(cmd::clean::CleanArgs),
    /// Show the mounted drives and how full each is
    Drives {
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// List your biggest files, or move one to the trash
    Big(cmd::big::BigArgs),
    /// Show which folders take the space, and which grew
    Map(cmd::map::MapArgs),
    /// Find files you have more than once, and store their content once
    Dupes(cmd::dupes::DupesArgs),
    /// Point out space that crumbs sees but leaves to you or another app
    Advice {
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Warn when a drive runs low on space (runs until stopped)
    Watch(cmd::watch::WatchArgs),
    /// Empty old trash and caches nothing uses, by themselves (off until switched on)
    Upkeep(cmd::upkeep::UpkeepArgs),
    /// Show or change the settings in ~/.config/crumbs/config.toml
    #[command(subcommand)]
    Config(cmd::config::ConfigCmd),
    /// Check which sources and tools crumbs can use
    Doctor {
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Serve crumbs to AI agents: an MCP server on stdin and stdout
    #[cfg(feature = "mcp")]
    Mcp,
}

fn run(cli: Cli) -> anyhow::Result<ExitCode> {
    #[cfg(debug_assertions)]
    let env = match &cli.root {
        Some(root) => Env::fake(root)?,
        None => Env::from_system()?,
    };
    #[cfg(not(debug_assertions))]
    let env = Env::from_system()?;
    // The server keeps stdout for the protocol and sends warnings to the
    // client instead.
    #[cfg(feature = "mcp")]
    if matches!(cli.command, Command::Mcp) {
        return mcp::serve(env);
    }
    for w in crumbs_core::history::harden_files(&env) {
        cmd::problems::history(&cmd::render::sanitise(&w));
    }
    match cli.command {
        Command::Apps(c) => cmd::apps::run(c, &env),
        Command::Uninstall(args) => cmd::uninstall::run(&env, &args),
        Command::Orphans(args) => cmd::orphans::run(&env, &args),
        Command::History { limit, json } => cmd::history::run(&env, limit, json),
        Command::Restore {
            selectors,
            dry_run,
            json,
        } => cmd::restore::run(&env, &selectors, dry_run, json),
        Command::Scan(args) => cmd::scan::run(&env, &args),
        Command::Clean(args) => cmd::clean::run(&env, &args),
        Command::Drives { json } => cmd::drives::run(&env, json),
        Command::Big(args) => cmd::big::run(&env, &args),
        Command::Map(args) => cmd::map::run(&env, &args),
        Command::Dupes(args) => cmd::dupes::run(&env, &args),
        Command::Advice { json } => cmd::advice::run(&env, json),
        Command::Watch(args) => cmd::watch::run(&env, &args),
        Command::Upkeep(args) => cmd::upkeep::run(&env, &args),
        Command::Doctor { json } => cmd::doctor::run(&env, json),
        Command::Config(c) => cmd::config::run(c, &env),
        #[cfg(feature = "mcp")]
        Command::Mcp => unreachable!("served above"),
    }
}

/// The envelope `command` of an invocation that asked for `--json`.
fn json_command(command: &Command) -> Option<&'static str> {
    match command {
        Command::Apps(cmd::apps::AppsCmd::List { json: true, .. }) => Some("apps list"),
        Command::Apps(cmd::apps::AppsCmd::Show { json: true, .. }) => Some("apps show"),
        Command::Uninstall(a) if a.act.json => Some("uninstall"),
        Command::Orphans(a) if a.act.json => Some("orphans"),
        Command::History { json: true, .. } => Some("history"),
        Command::Restore { json: true, .. } => Some("restore"),
        Command::Scan(a) if a.json => Some("scan"),
        Command::Clean(a) if a.act.json => Some("clean"),
        Command::Drives { json: true } => Some("drives"),
        Command::Big(a) if a.act.json => Some("big"),
        Command::Map(a) if a.json => Some("map"),
        Command::Dupes(a) if a.act.json => Some("dupes"),
        Command::Advice { json: true } => Some("advice"),
        Command::Watch(a) if a.json => Some("watch"),
        Command::Upkeep(a) if a.json => Some("upkeep"),
        Command::Doctor { json: true } => Some("doctor"),
        Command::Config(c) if c.json() => Some(c.json_name()),
        _ => None,
    }
}

/// Why a release build refuses to start: the variables that point a debug
/// build at a fixture tree or a test stand-in would be silently ignored,
/// so the run would act on the real system instead.
#[cfg(any(test, not(debug_assertions)))]
const DEBUG_ONLY_ENV: &str = "CRUMBS_ROOT and CRUMBS_TEST_* are honoured only by debug builds";

/// Whether any of `names` is `CRUMBS_ROOT` or starts with `CRUMBS_TEST_`.
#[cfg(any(test, not(debug_assertions)))]
fn has_debug_only_env<I: IntoIterator<Item = std::ffi::OsString>>(names: I) -> bool {
    use std::os::unix::ffi::OsStrExt;
    names.into_iter().any(|k| {
        let k = k.as_bytes();
        k == b"CRUMBS_ROOT" || k.starts_with(b"CRUMBS_TEST_")
    })
}

fn main() -> ExitCode {
    uq_problem::install_panic_hook("crumbs", env!("CARGO_PKG_VERSION"));
    let cli = Cli::parse();
    let json_command = json_command(&cli.command);
    #[cfg(not(debug_assertions))]
    if has_debug_only_env(std::env::vars_os().map(|(k, _)| k)) {
        eprintln!("error: {DEBUG_ONLY_ENV}");
        if let Some(command) = json_command {
            let entry = output::ErrorEntry::new("cli", DEBUG_ONLY_ENV.to_string());
            let _ = output::print_json_entries(command, &serde_json::Value::Null, &[entry]);
        }
        return ExitCode::from(2);
    }
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            let broken_pipe = e.chain().any(|c| {
                c.downcast_ref::<std::io::Error>()
                    .is_some_and(|io| io.kind() == std::io::ErrorKind::BrokenPipe)
            });
            if broken_pipe {
                return ExitCode::SUCCESS;
            }
            let _ = cmd::problems::error(&format!("{e:#}"));
            if let Some(command) = json_command {
                let source = if e.is::<cmd::context::ConfigError>() {
                    "config"
                } else {
                    "cli"
                };
                let entry = output::ErrorEntry::new(source, format!("{e:#}"));
                if output::print_json_entries(command, &serde_json::Value::Null, &[entry]).is_err()
                {
                    return ExitCode::from(1);
                }
            }
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_only_env_names() {
        let names = |v: &[&str]| v.iter().map(std::ffi::OsString::from).collect::<Vec<_>>();
        assert!(has_debug_only_env(names(&["HOME", "CRUMBS_ROOT"])));
        assert!(has_debug_only_env(names(&["CRUMBS_TEST_PRIV_RUNNER"])));
        assert!(has_debug_only_env(names(&["CRUMBS_TEST_"])));
        assert!(!has_debug_only_env(names(&["CRUMBS_ROOTS", "CRUMBS_TEST"])));
        assert!(!has_debug_only_env(names(&[
            "CRUMBS_ALLOW_REAL_ESCALATION"
        ])));
        assert!(!has_debug_only_env(names(&[])));
        assert!(DEBUG_ONLY_ENV.contains("debug builds"));
    }
}
