//! When to warn that a drive is filling up (`crumbs watch`). Pure: the CLI
//! reads the drives and shows the warnings.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::drives::Drive;

/// What was last said about each drive.
#[derive(Debug, Default)]
pub struct Watch {
    /// The free percentage at the last warning, by mount point.
    warned: HashMap<PathBuf, u64>,
}

impl Watch {
    /// The drives to warn about now: one that just became low, and one that
    /// lost another whole percent since its last warning. A drive that has
    /// room again starts afresh.
    pub fn due(&mut self, drives: &[Drive]) -> Vec<Drive> {
        self.warned
            .retain(|mount, _| drives.iter().any(|d| d.low && d.mount == *mount));
        let mut out = Vec::new();
        for d in drives.iter().filter(|d| d.low) {
            let free = d.free_percent();
            if self.warned.get(&d.mount).is_none_or(|last| free < *last) {
                self.warned.insert(d.mount.clone(), free);
                out.push(d.clone());
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive(mount: &str, free: u64) -> Drive {
        Drive {
            mount: mount.into(),
            also: Vec::new(),
            device: String::new(),
            fstype: String::new(),
            total: 1000,
            available: free * 10,
            used: 1000 - free * 10,
            low: free < 10,
        }
    }

    #[test]
    fn warns_once_then_after_each_further_percent() {
        let mut w = Watch::default();
        let n = |w: &mut Watch, free| w.due(&[drive("/", free), drive("/mnt", 50)]).len();
        assert_eq!(n(&mut w, 12), 0);
        assert_eq!(n(&mut w, 9), 1);
        assert_eq!(n(&mut w, 9), 0, "nothing new to say");
        assert_eq!(n(&mut w, 8), 1);
        assert_eq!(n(&mut w, 9), 0, "a little better is not news");
        assert_eq!(n(&mut w, 8), 0);
        assert_eq!(n(&mut w, 11), 0);
        assert_eq!(n(&mut w, 9), 1, "low again after it had room");
    }
}
