//! Space crumbs can see but should not clean by itself (`crumbs advice`):
//! each entry says what it is, how much it holds and who can deal with it.
//! Read-only.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::Serialize;

use crate::bloat::build::{project_roots, repositories};
use crate::config::Config;
use crate::env::Env;
use crate::mounts::drive_mounts;
use crate::size::{disk_usage, fmt_size};

/// A repository's `.git` from this size is worth packing.
const BIG_GIT: u64 = 1024 * 1024 * 1024;
/// Kernels beyond the one you run and one to fall back on.
const KERNELS_KEPT: usize = 2;
/// Days a safety copy is left unmentioned.
const COPY_DAYS: u64 = 14;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Advice {
    /// `git-large`, `swap-beside-zram`, `kernels`, `flatpak-runtimes`,
    /// `app-trash` or `safety-copy`.
    pub id: &'static str,
    pub title: String,
    pub detail: String,
    /// What it holds, when known; not all of it may come back.
    pub bytes: Option<u64>,
    /// The folder or file it is about.
    pub path: Option<PathBuf>,
    /// The app that deals with it, by command name.
    pub app: Option<&'static str>,
    /// A command to run by hand.
    pub command: Option<String>,
}

fn names(real: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(real)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    v.sort();
    v
}

/// `a`, `a and b`, `a, b and c`.
fn join(list: &[String]) -> String {
    match list {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn large_repositories(env: &Env, cfg: &Config) -> Vec<Advice> {
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut out = Vec::new();
    for root in project_roots(env, cfg) {
        for repo in repositories(&env.sys_path(&root)) {
            let git = env.unsys(&repo.join(".git"));
            if seen.contains(&git) || !env.sys_path(&git).is_dir() {
                continue;
            }
            seen.push(git.clone());
            let bytes = disk_usage(env, &git).bytes;
            if bytes < BIG_GIT {
                continue;
            }
            let repo = env.unsys(&repo);
            let name = repo.file_name().unwrap_or_default().to_string_lossy();
            out.push(Advice {
                id: "git-large",
                title: format!("The git history of {name} is large"),
                detail: "Packing it can shrink it a lot, and loses nothing you committed.".into(),
                bytes: Some(bytes),
                command: Some(format!(
                    "git -C {} gc",
                    shell_quote(&repo.to_string_lossy())
                )),
                path: Some(git),
                app: None,
            });
        }
    }
    out
}

fn swap_beside_zram(env: &Env) -> Option<Advice> {
    let swaps = fs::read_to_string(env.sys("/proc/swaps")).ok()?;
    let rows: Vec<Vec<&str>> = swaps
        .lines()
        .skip(1)
        .map(|l| l.split_whitespace().collect())
        .collect();
    if !rows
        .iter()
        .any(|r| r.first().is_some_and(|p| p.starts_with("/dev/zram")))
    {
        return None;
    }
    // A computer that hibernates needs its swap file.
    let cmdline = fs::read_to_string(env.sys("/proc/cmdline")).unwrap_or_default();
    if cmdline
        .split_whitespace()
        .any(|a| a.starts_with("resume=") || a.starts_with("resume_offset="))
    {
        return None;
    }
    let row = rows.iter().find(|r| r.get(1) == Some(&"file"))?;
    let bytes = row.get(2)?.parse::<u64>().ok()?.saturating_mul(1024);
    let used = row.get(3)?.parse::<u64>().ok()?.saturating_mul(1024);
    Some(Advice {
        id: "swap-beside-zram",
        title: "A swap file beside compressed memory".into(),
        detail: format!(
            "Swapping goes to compressed memory (zram) first; {} of this file is in use. Keep it if you hibernate, or if memory runs out now and then.",
            fmt_size(used)
        ),
        bytes: Some(bytes),
        path: row.first().map(PathBuf::from),
        app: Some("xzram"),
        command: None,
    })
}

fn kernels(env: &Env) -> Option<Advice> {
    let base = env.sys("/usr/lib/modules");
    // Only a folder a package put there names its package.
    let found: Vec<(String, String)> = names(&base)
        .into_iter()
        .filter_map(|v| {
            let package = fs::read_to_string(base.join(&v).join("pkgbase")).ok()?;
            Some((v, package.trim().to_string()))
        })
        .collect();
    if found.len() <= KERNELS_KEPT {
        return None;
    }
    let bytes = found
        .iter()
        .map(|(v, _)| disk_usage(env, &Path::new("/usr/lib/modules").join(v)).bytes)
        .sum();
    let list: Vec<String> = found.into_iter().map(|(_, p)| p).collect();
    Some(Advice {
        id: "kernels",
        title: format!("{} kernels are installed", list.len()),
        detail: format!(
            "{}. One to run and one to fall back on is enough for most; remove a package you don't start.",
            join(&list)
        ),
        bytes: Some(bytes),
        path: None,
        app: None,
        command: None,
    })
}

fn flatpak_runtimes(env: &Env) -> Option<Advice> {
    let mut versions: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut bytes = 0u64;
    let user = env.unsys(&env.data_home).join("flatpak/runtime");
    for base in [PathBuf::from("/var/lib/flatpak/runtime"), user] {
        for id in names(&env.sys_path(&base)) {
            // Translations and drivers follow their runtime.
            if !(id.ends_with(".Platform") || id.ends_with(".Sdk")) {
                continue;
            }
            for arch in names(&env.sys_path(&base.join(&id))) {
                let dir = base.join(&id).join(&arch);
                let mut branches = names(&env.sys_path(&dir));
                if branches.len() < 2 {
                    continue;
                }
                // The newest stays whatever happens: names sort by version.
                branches.pop();
                for b in &branches {
                    bytes += disk_usage(env, &dir.join(b)).bytes;
                }
                let list = versions.entry(id.clone()).or_default();
                list.extend(branches);
                list.sort();
                list.dedup();
            }
        }
    }
    if versions.is_empty() {
        return None;
    }
    let list: Vec<String> = versions
        .iter()
        .map(|(id, v)| format!("{id} {}", v.join(", ")))
        .collect();
    Some(Advice {
        id: "flatpak-runtimes",
        title: "Older versions of Flatpak runtimes".into(),
        detail: format!(
            "{}. An app still uses each; they go when that app moves to a newer one, or is uninstalled.",
            join(&list)
        ),
        bytes: Some(bytes),
        path: None,
        app: None,
        command: None,
    })
}

/// What apps set aside on your drives and only you or they can judge:
/// RomForge's own trash, and copies doesbie makes before a big change.
fn set_aside(env: &Env, now: SystemTime) -> Vec<Advice> {
    let mut out = Vec::new();
    let mut tops = drive_mounts(env);
    tops.retain(|m| !["/boot", "/efi", "/var"].iter().any(|s| m.starts_with(s)));
    let mut seen: Vec<PathBuf> = Vec::new();
    for top in tops {
        for name in names(&env.sys_path(&top)) {
            let dir = top.join(&name);
            if seen.contains(&dir) {
                continue;
            }
            seen.push(dir.clone());
            let trash = dir.join(".romforge-trash");
            if env.sys_path(&trash).is_dir() {
                let bytes = disk_usage(env, &trash).bytes;
                if bytes > 0 {
                    out.push(Advice {
                        id: "app-trash",
                        title: "RomForge's own trash".into(),
                        detail: "What RomForge set aside when it tidied your games. Empty it in RomForge once you are happy with the result.".into(),
                        bytes: Some(bytes),
                        path: Some(trash),
                        app: Some("romforge"),
                        command: None,
                    });
                }
            }
            if name.starts_with("doesbie-safety-") || name.starts_with("doesbie-pre-undo-") {
                let old = fs::symlink_metadata(env.sys_path(&dir))
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| now.duration_since(t).ok())
                    .is_some_and(|d| d.as_secs() / 86_400 >= COPY_DAYS);
                if old {
                    out.push(Advice {
                        id: "safety-copy",
                        title: format!("A safety copy: {name}"),
                        detail: "doesbie made it before a big change. Delete it yourself if you no longer need the way back.".into(),
                        bytes: Some(disk_usage(env, &dir).bytes),
                        path: Some(dir),
                        app: None,
                        command: None,
                    });
                }
            }
        }
    }
    out
}

/// Everything worth a look, the biggest first.
pub fn advice(env: &Env, cfg: &Config, now: SystemTime) -> Vec<Advice> {
    let mut out = large_repositories(env, cfg);
    out.extend(swap_beside_zram(env));
    out.extend(kernels(env));
    out.extend(flatpak_runtimes(env));
    out.extend(set_aside(env, now));
    out.sort_by_key(|a| std::cmp::Reverse(a.bytes));
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::testing::FixtureTree;
    use std::time::Duration;

    const SWAPS: &str =
        "Filename\t\t\tType\t\tSize\t\tUsed\t\tPriority\n/swap/swapfile file 8388608 54476 10\n";

    #[test]
    fn a_swap_file_matters_only_beside_zram_and_without_hibernation() {
        let t = FixtureTree::new();
        t.write("proc/swaps", SWAPS.as_bytes());
        assert!(swap_beside_zram(&t.env()).is_none());
        let both = format!("{SWAPS}/dev/zram0 partition 8000000 100 100\n");
        t.write("proc/swaps", both.as_bytes());
        let a = swap_beside_zram(&t.env()).unwrap();
        assert_eq!(a.bytes, Some(8 * 1024 * 1024 * 1024));
        assert_eq!(a.path.as_deref(), Some(Path::new("/swap/swapfile")));
        assert!(
            a.detail.contains("53.2 MiB of this file is in use"),
            "{}",
            a.detail
        );
        t.write("proc/cmdline", b"root=/dev/a resume=/dev/b quiet\n");
        assert!(swap_beside_zram(&t.env()).is_none());
    }

    #[test]
    fn a_third_kernel_is_mentioned() {
        let t = FixtureTree::new();
        for (v, p) in [("7.1-arch", "linux"), ("7.1-zen", "linux-zen")] {
            t.write(&format!("usr/lib/modules/{v}/pkgbase"), p.as_bytes());
        }
        t.mkdir("usr/lib/modules/6.0-leftover");
        assert!(kernels(&t.env()).is_none());
        t.write("usr/lib/modules/6.18-lts/pkgbase", b"linux-lts\n");
        let a = kernels(&t.env()).unwrap();
        assert!(
            a.detail.starts_with("linux-lts, linux and linux-zen."),
            "{}",
            a.detail
        );
    }

    #[test]
    fn older_runtimes_leave_out_the_newest() {
        let t = FixtureTree::new();
        let base = "var/lib/flatpak/runtime";
        for (id, b) in [
            ("org.x.Platform", "24.08"),
            ("org.x.Platform", "25.08"),
            ("org.x.Platform.Locale", "24.08"),
            ("org.x.Platform.Locale", "25.08"),
            ("org.y.Platform", "50"),
        ] {
            t.write(&format!("{base}/{id}/x86_64/{b}/files"), &[1u8; 9000]);
        }
        let a = flatpak_runtimes(&t.env()).unwrap();
        assert!(
            a.detail.starts_with("org.x.Platform 24.08."),
            "{}",
            a.detail
        );
        assert!(a.bytes.unwrap() >= 9000);
    }

    #[test]
    fn what_apps_set_aside_on_a_drive() {
        let t = FixtureTree::new();
        t.write("mnt/storage/RomForge/.romforge-trash/x", &[1u8; 9000]);
        t.write("mnt/storage/doesbie-safety-1/x", &[1u8; 20_000]);
        t.write(
            "proc/self/mountinfo",
            b"31 1 0:40 / /mnt/storage rw - btrfs /dev/b rw\n",
        );
        let ids = |days: u64| -> Vec<&str> {
            let now = SystemTime::now() + Duration::from_secs(days * 86_400);
            advice(&t.env(), &Config::default(), now)
                .iter()
                .map(|a| a.id)
                .collect()
        };
        assert_eq!(ids(0), ["app-trash"], "a fresh copy is left alone");
        assert_eq!(ids(20), ["safety-copy", "app-trash"]);
    }
}
