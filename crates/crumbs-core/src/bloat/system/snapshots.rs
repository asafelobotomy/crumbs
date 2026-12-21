//! `snapshots`: Timeshift and snapper snapshots beyond the newest
//! `snapshots_keep`. Opt-in. Both list their snapshots only to root and the scan never
//! escalates, so an item has no count or size; the root step asks the tool
//! for its list and deletes the oldest, by name, through the tool itself
//! ([`PRUNE_TIMESHIFT`], [`PRUNE_SNAPPER`]).

use super::super::{BloatItem, Category, ScanContext, Scanner};
use super::{not_installed, privileged_item};
use crate::command::resolve_trusted;
use crate::error::CoreError;

/// The root step, run as `sh -c PRUNE_TIMESHIFT crumbs-snapshots <keep>`
/// in the privileged batch (whose `PATH` holds only the trusted system
/// directories). Globbing is off (`set -f`), so a listed name is never
/// expanded against root's working directory. It lists Timeshift's snapshots, checks that every name is
/// Timeshift's `YYYY-MM-DD_HH-MM-SS` before deleting any, and deletes all
/// but the newest `<keep>` (at least 1), oldest first, with Timeshift.
pub const PRUNE_TIMESHIFT: &str = r#"set -f
keep=${1-}
case "$keep" in ''|*[!0-9]*) echo "crumbs: bad keep count '$keep'" >&2; exit 2 ;; esac
[ "$keep" -ge 1 ] || { echo "crumbs: keep at least 1 snapshot" >&2; exit 2; }
list=$(timeshift --list --scripted) || exit 1
names=$(printf '%s\n' "$list" | awk '$2 == ">" { print $3 }' | sort)
for n in $names; do
  case "$n" in
    [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]_[0-9][0-9]-[0-9][0-9]-[0-9][0-9]) ;;
    *) echo "crumbs: unexpected snapshot name '$n'; nothing deleted" >&2; exit 1 ;;
  esac
done
total=$(printf '%s\n' "$names" | grep -c .)
drop=$((total - keep))
[ "$drop" -gt 0 ] || exit 0
for n in $(printf '%s\n' "$names" | head -n "$drop"); do
  timeshift --delete --snapshot "$n" --scripted >/dev/null || exit 1
done
"#;

/// The root step for snapper, run as `sh -c PRUNE_SNAPPER crumbs-snapper
/// <keep> <config>...`. In each configuration it keeps the newest `<keep>`
/// (a before-and-after pair counts as one), and never deletes: a snapshot
/// with no cleanup rule (one made by hand), one marked `important=yes`, the
/// one mounted or the default to start from, or one the boot menu starts.
/// It checks every number before deleting any.
pub const PRUNE_SNAPPER: &str = r#"keep=${1-}
case "$keep" in ''|*[!0-9]*) echo "crumbs: bad keep count '$keep'" >&2; exit 2 ;; esac
[ "$keep" -ge 1 ] || { echo "crumbs: keep at least 1 snapshot" >&2; exit 2; }
shift
boot=$(cat /boot/loader/entries/*.conf /efi/loader/entries/*.conf /boot/efi/loader/entries/*.conf /boot/grub/grub.cfg /proc/cmdline 2>/dev/null)
set -f
for c in "$@"; do
  list=$(LC_ALL=C snapper --csvout --no-headers --separator '|' -c "$c" list --disable-used-space --columns number,type,pre-number,default,active,cleanup,userdata) || exit 1
  drop=$(printf '%s\n' "$list" | sort -t '|' -k1,1nr | awk -F '|' -v keep="$keep" '
    $1 == "" || $1 == "0" { next }
    { unit = ($2 == "post" && $3 != "") ? $3 : $1
      if ($6 == "" || $7 ~ /important=yes/) next
      if (!(unit in seen)) { seen[unit] = 1; units++ }
      if (units > keep && $4 != "yes" && $5 != "yes") print $1 }')
  for n in $drop; do
    case "$n" in *[!0-9]*) echo "crumbs: unexpected snapshot '$n' in $c; nothing deleted" >&2; exit 1 ;; esac
  done
  for n in $drop; do
    if printf '%s\n' "$boot" | grep -Eq "(bindle\.snapshot=|\.snapshots/)$n([^0-9]|\$)"; then continue; fi
    snapper -c "$c" delete "$n" || exit 1
  done
done
"#;

/// Timeshift's settings; without them it was never set up.
const TIMESHIFT_CONFIG: &str = "/etc/timeshift/timeshift.json";
/// One file per snapper configuration; the names are listed to anyone.
const SNAPPER_CONFIGS: &str = "/etc/snapper/configs";

/// The names of snapper's configurations, sorted. A name with anything but
/// letters, digits, `-`, `_` and `.` is left out.
fn snapper_configs(cx: &ScanContext) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(cx.env.sys(SNAPPER_CONFIGS))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| {
            !n.starts_with(['-', '.'])
                && n.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        })
        .collect();
    out.sort();
    out
}

fn prune_item(label: String, script: &str, name: &str, args: Vec<String>) -> BloatItem {
    let mut argv = vec!["-c".into(), script.into(), name.into()];
    argv.extend(args);
    let mut item = privileged_item(Category::Snapshots, label, None, None, "sh", argv);
    // Opt-in: a snapshot is a way back.
    item.preselected = false;
    item
}

pub struct SnapshotsScanner;

impl Scanner for SnapshotsScanner {
    fn category(&self) -> Category {
        Category::Snapshots
    }

    fn unavailable(&self, cx: &ScanContext) -> Option<String> {
        ["timeshift", "snapper"]
            .iter()
            .all(|t| resolve_trusted(cx.env, t).is_none())
            .then(|| not_installed("timeshift or snapper"))
    }

    fn scan(&self, cx: &ScanContext) -> Result<Vec<BloatItem>, CoreError> {
        let keep = cx.cfg.snapshots_keep.max(1);
        let mut out = Vec::new();
        // Both list them only to root: which and how many show when the
        // root step runs.
        if resolve_trusted(cx.env, "timeshift").is_some() && cx.env.sys(TIMESHIFT_CONFIG).is_file()
        {
            out.push(prune_item(
                format!(
                    "Timeshift snapshots beyond the newest {keep}, oldest first (counted when cleaned)"
                ),
                PRUNE_TIMESHIFT,
                "crumbs-snapshots",
                vec![keep.to_string()],
            ));
        }
        let configs = snapper_configs(cx);
        if resolve_trusted(cx.env, "snapper").is_some() && !configs.is_empty() {
            let mut item = prune_item(
                format!(
                    "snapper snapshots beyond the newest {keep} of {} (counted when cleaned)",
                    configs.join(", ")
                ),
                PRUNE_SNAPPER,
                "crumbs-snapper",
                std::iter::once(keep.to_string()).chain(configs).collect(),
            );
            item.note = Some(
                "keeps those made by hand, marked important, in use or in the boot menu".into(),
            );
            out.push(item);
        }
        Ok(out)
    }
}
