//! `dev-cache`: build-tool caches that the tool recreates on demand.

use std::fs;
use std::path::PathBuf;

use super::{BloatItem, Category, ScanContext, Scanner, cache::new_item};
use crate::env::Env;
use crate::error::CoreError;

/// `(tool, path relative to home)`.
const DEV_CACHES: [(&str, &str); 23] = [
    ("cargo", ".cargo/registry/cache"),
    ("cargo", ".cargo/registry/src"),
    ("cargo", ".cargo/git/checkouts"),
    ("cargo", ".cargo/git/db"),
    ("rustup", ".rustup/downloads"),
    ("rustup", ".rustup/tmp"),
    ("npm", ".npm/_cacache"),
    ("bun", ".bun/install/cache"),
    ("node-gyp", ".node-gyp"),
    ("yarn", ".yarn/berry/cache"),
    ("pnpm", ".local/share/pnpm/store"),
    ("pnpm", ".cache/pnpm"),
    ("yarn", ".cache/yarn"),
    ("pip", ".cache/pip"),
    ("go", ".cache/go-build"),
    ("go", "go/pkg/mod/cache"),
    ("gradle", ".gradle/caches"),
    ("gradle", ".gradle/wrapper/dists"),
    ("maven", ".m2/repository"),
    ("nuget", ".nuget/packages"),
    ("ccache", ".cache/ccache"),
    ("ccache", ".ccache"),
    // GutCheck's shallow copies of GitHub repos you have not cloned; it downloads them again.
    ("gutcheck", ".config/GutCheck/remote-cache"),
];

/// Every table entry as `(tool, in-system path)`, whether or not it exists.
pub(super) fn dev_cache_paths(env: &Env) -> Vec<(&'static str, PathBuf)> {
    let home = env.unsys(&env.home);
    DEV_CACHES
        .iter()
        .map(|(tool, rel)| (*tool, home.join(rel)))
        .collect()
}

pub struct DevCacheScanner;

impl Scanner for DevCacheScanner {
    fn category(&self) -> Category {
        Category::DevCache
    }

    fn scan(&self, cx: &ScanContext) -> Result<Vec<BloatItem>, CoreError> {
        Ok(dev_cache_paths(cx.env)
            .into_iter()
            .filter(|(_, p)| fs::symlink_metadata(cx.env.sys_path(p)).is_ok())
            .filter_map(|(tool, p)| new_item(cx, Category::DevCache, p, tool.to_string(), true))
            .collect())
    }
}
