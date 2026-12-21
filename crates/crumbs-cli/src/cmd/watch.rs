//! `crumbs watch`: looks at the drives once a minute and shows a
//! notification when one runs low. `--enable` keeps it running in your
//! session, as the user service `crumbs-watch`; it is off until then.

use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

use clap::Args;
use crumbs_core::Env;
use crumbs_core::command::resolve_trusted;
use crumbs_core::config::load_config;
use crumbs_core::drives::{Drive, drives};
use crumbs_core::watch::Watch;
use serde_json::json;

use super::act::Out;
use crate::output::{fmt_size, print_json_entries};

const UNIT: &str = "crumbs-watch.service";
const EVERY: Duration = Duration::from_secs(60);

#[derive(Args, Debug)]
pub struct WatchArgs {
    /// Keep watching from now on, at every login
    #[arg(long, conflicts_with_all = ["disable", "status"])]
    pub enable: bool,
    /// Stop watching
    #[arg(long, conflicts_with = "status")]
    pub disable: bool,
    /// Say whether it is on
    #[arg(long)]
    pub status: bool,
    /// Machine-readable output (with --enable, --disable or --status)
    #[arg(long)]
    pub json: bool,
}

pub fn run(env: &Env, args: &WatchArgs) -> anyhow::Result<ExitCode> {
    let out = Out {
        command: "watch",
        json: args.json,
    };
    if args.enable || args.disable || args.status {
        return service(env, args, out);
    }
    if args.json {
        return out.fail(2, "--json needs --enable, --disable or --status");
    }
    if resolve_trusted(env, "notify-send").is_none() {
        return out.fail(1, "notify-send is not installed (libnotify)");
    }
    let mut watch = Watch::default();
    loop {
        // Read every time, so a changed setting counts from the next look.
        let percent = load_config(env).unwrap_or_default().low_space_percent;
        for drive in watch.due(&drives(env, u64::from(percent))) {
            warn(env, &drive);
        }
        std::thread::sleep(EVERY);
    }
}

/// `(title, text)` of the warning for `drive`.
fn words(drive: &Drive) -> (String, String) {
    let name = if drive.mount == Path::new("/") {
        "Your system drive".to_string()
    } else {
        drive
            .mount
            .file_name()
            .map_or_else(|| "A drive".into(), |n| n.to_string_lossy().into_owned())
    };
    (
        format!("{name} is almost full"),
        format!(
            "{} free of {}.",
            fmt_size(drive.available),
            fmt_size(drive.total)
        ),
    )
}

/// Shows the warning. Its button opens the Storage and cleanup page, where
/// uQ is there to show it. The wait for a click is on a thread of its own.
fn warn(env: &Env, drive: &Drive) {
    let Some(notify) = resolve_trusted(env, "notify-send") else {
        return;
    };
    let settings = resolve_trusted(env, "uq-settings");
    let (title, text) = words(drive);
    std::thread::spawn(move || {
        let mut cmd = Command::new(notify);
        cmd.args([
            "--app-name=crumBS",
            "--icon=drive-harddisk",
            "--category=device",
        ]);
        if settings.is_some() {
            cmd.arg("--action=open=See what to free");
        }
        let answer = cmd
            .args(["--", &title, &text])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output();
        if let (Some(settings), Ok(answer)) = (settings, answer)
            && String::from_utf8_lossy(&answer.stdout).trim() == "open"
            && let Ok(mut child) = Command::new(settings)
                .args(["--page", "crumbs"])
                .stdin(Stdio::null())
                .spawn()
        {
            let _ = child.wait();
        }
    });
}

/// Turns the user service on or off, or says which it is.
fn service(env: &Env, args: &WatchArgs, out: Out) -> anyhow::Result<ExitCode> {
    let Some(systemctl) = resolve_trusted(env, "systemctl") else {
        return out.fail(1, "systemctl is not installed");
    };
    let call = |words: &[&str]| {
        Command::new(&systemctl)
            .arg("--user")
            .args(words)
            .arg(UNIT)
            .stdin(Stdio::null())
            .output()
    };
    if args.enable || args.disable {
        let done = call(&[if args.enable { "enable" } else { "disable" }, "--now"])?;
        if !done.status.success() {
            let said = String::from_utf8_lossy(&done.stderr);
            let last = said.lines().last().unwrap_or("systemctl failed");
            return out.fail(1, last);
        }
    }
    let on = call(&["is-enabled", "--quiet"])?.status.success();
    if args.json {
        print_json_entries("watch", &json!({ "enabled": on }), &[])?;
    } else {
        writeln!(
            anstream::stdout().lock(),
            "The low-space warning is {}.",
            if on { "on" } else { "off" }
        )?;
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_name_the_drive_and_what_is_left() {
        let mut d = Drive {
            mount: "/".into(),
            also: Vec::new(),
            device: String::new(),
            fstype: String::new(),
            total: 100 << 30,
            available: 5 << 30,
            used: 95 << 30,
            low: true,
        };
        assert_eq!(
            words(&d),
            (
                "Your system drive is almost full".into(),
                "5.0 GiB free of 100.0 GiB.".into()
            )
        );
        d.mount = "/mnt/storage".into();
        assert_eq!(words(&d).0, "storage is almost full");
    }
}
