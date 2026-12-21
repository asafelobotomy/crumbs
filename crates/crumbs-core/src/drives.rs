//! The mounted drives and how full each is (`crumbs drives`).

use std::path::PathBuf;

use serde::Serialize;

use crate::env::Env;
use crate::mounts::{DriveMount, drive_mount_table};

/// Smaller filesystems (an EFI partition, a USB stick's boot part) are
/// listed but never called low: they are full by design.
const LOW_FROM: u64 = 4 * 1024 * 1024 * 1024;

/// One mounted drive. A drive mounted in several places (btrfs subvolumes)
/// is one, named by its shortest mount point.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Drive {
    pub mount: PathBuf,
    /// Its other mount points.
    pub also: Vec<PathBuf>,
    pub device: String,
    pub fstype: String,
    /// What the filesystem has in all, in bytes.
    pub total: u64,
    /// What you can still write, in bytes.
    pub available: u64,
    /// Everything else: files, and what the filesystem keeps for itself.
    pub used: u64,
    /// Less than `low_space_percent` is available.
    pub low: bool,
}

impl Drive {
    /// Whole percent of the drive that is still available, rounded down.
    pub fn free_percent(&self) -> u64 {
        percent(self.available, self.total)
    }
}

fn percent(part: u64, whole: u64) -> u64 {
    if whole == 0 {
        return 0;
    }
    u64::try_from(u128::from(part) * 100 / u128::from(whole)).unwrap_or(100)
}

/// The mounted drives, `/` first, then by mount point. One whose space
/// cannot be read is left out.
pub fn drives(env: &Env, low_percent: u64) -> Vec<Drive> {
    let mut groups: Vec<(String, Vec<DriveMount>)> = Vec::new();
    for m in drive_mount_table(env) {
        match groups.iter_mut().find(|(id, _)| *id == m.id) {
            Some((_, list)) => list.push(m),
            None => groups.push((m.id.clone(), vec![m])),
        }
    }
    let mut out: Vec<Drive> = groups
        .into_iter()
        .filter_map(|(_, mut list)| {
            list.sort_by_key(|m| (m.mount.components().count(), m.mount.clone()));
            let first = list.first()?.clone();
            let (available, total) = env.fs_space(&first.mount)?;
            if total == 0 {
                return None;
            }
            let mut also: Vec<PathBuf> = list.into_iter().skip(1).map(|m| m.mount).collect();
            also.dedup();
            Some(Drive {
                low: total >= LOW_FROM && percent(available, total) < low_percent,
                used: total.saturating_sub(available),
                mount: first.mount,
                also,
                device: first.device,
                fstype: first.fstype,
                total,
                available,
            })
        })
        .collect();
    out.sort_by(|a, b| a.mount.cmp(&b.mount));
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::testing::FixtureTree;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn fixture(info: &str, space: (u64, u64)) -> (FixtureTree, Env) {
        let t = FixtureTree::new();
        t.write("proc/self/mountinfo", info.as_bytes());
        let mut env = t.env();
        env.set_fs_space(Some(space));
        (t, env)
    }

    const INFO: &str = "\
30 1 0:28 /@home /home rw shared:1 - btrfs /dev/nvme0n1p2 rw
31 1 0:28 /@ / rw shared:1 - btrfs /dev/nvme0n1p2 rw
32 1 0:40 / /mnt/big\\040disk rw - ext4 /dev/sda1 rw
33 1 0:5 / /proc rw - proc proc rw
34 1 0:50 / /mnt/nas rw - nfs4 nas:/x rw
";

    #[test]
    fn subvolumes_are_one_drive_and_only_disks_are_listed() {
        let (_t, env) = fixture(INFO, (30 * GIB, 100 * GIB));
        let d = drives(&env, 10);
        let names: Vec<_> = d.iter().map(|d| d.mount.to_str().unwrap()).collect();
        assert_eq!(names, ["/", "/mnt/big disk"]);
        assert_eq!(d[0].also, [PathBuf::from("/home")]);
        assert_eq!(d[0].device, "/dev/nvme0n1p2");
        assert_eq!((d[0].used, d[0].free_percent()), (70 * GIB, 30));
        assert!(!d[0].low);
    }

    #[test]
    fn low_below_the_percentage_but_not_for_a_tiny_partition() {
        let (_t, env) = fixture(INFO, (9 * GIB, 100 * GIB));
        assert!(drives(&env, 10).iter().all(|d| d.low));
        assert!(drives(&env, 9).iter().all(|d| !d.low));
        let (_t, env) = fixture(INFO, (1, GIB));
        assert!(drives(&env, 10).iter().all(|d| !d.low));
    }
}
