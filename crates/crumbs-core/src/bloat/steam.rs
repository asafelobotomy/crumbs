//! `game-cache` and `game-data`: what Steam keeps per game beside the game
//! itself. A shader cache is made or downloaded again. A Proton folder is
//! the game's own Windows, which can hold saves that are nowhere else, so
//! only those of games you removed are listed, never picked, and they go to
//! the trash.
//!
//! Only libraries in the home folder are cleaned; a library on another
//! drive still tells which games are installed.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::cache::new_item;
use super::{BloatItem, Category, ScanContext, Scanner};
use crate::error::CoreError;

pub struct GameCacheScanner;
pub struct GameDataScanner;

/// Steam's folders, below home: its own, and the Flatpak's.
const ROOTS: [&str; 2] = [
    ".local/share/Steam",
    ".var/app/com.valvesoftware.Steam/.local/share/Steam",
];

/// Ids from here on are of games you added yourself: Steam keeps no record
/// of them here, so nothing tells whether one is gone.
const ADDED_BY_HAND: u64 = 1 << 31;

/// The value of the first `"key"  "value"` line of a Steam text file.
fn value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let mut parts = line.trim().split('"');
    let (_, k, _, v) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    k.eq_ignore_ascii_case(key).then_some(v)
}

struct Libraries {
    /// In-system `steamapps` folders.
    steamapps: Vec<PathBuf>,
    /// Installed games: id to name.
    games: BTreeMap<u64, String>,
    /// Every library could be read, so a game not in `games` is gone.
    complete: bool,
}

/// The Steam at the in-system folder `root`; `None` when there is none.
fn libraries(cx: &ScanContext, root: &Path) -> Option<Libraries> {
    let list = root.join("steamapps/libraryfolders.vdf");
    let text = fs::read_to_string(cx.env.sys_path(&list)).ok()?;
    let mut folders = vec![root.to_path_buf()];
    for path in text.lines().filter_map(|l| value(l, "path")) {
        let path = PathBuf::from(path.replace("\\\\", "\\"));
        // `~/.steam/root` and the like are the same folder by another name.
        let same = |a: &Path| fs::canonicalize(cx.env.sys_path(a)).ok();
        if !folders
            .iter()
            .any(|f| *f == path || same(f).is_some() && same(f) == same(&path))
        {
            folders.push(path);
        }
    }
    let mut lib = Libraries {
        steamapps: Vec::new(),
        games: BTreeMap::new(),
        complete: true,
    };
    for folder in folders {
        let apps = folder.join("steamapps");
        let Ok(rd) = fs::read_dir(cx.env.sys_path(&apps)) else {
            lib.complete = false;
            continue;
        };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Some(id) = name
                .strip_prefix("appmanifest_")
                .and_then(|n| n.strip_suffix(".acf"))
                .and_then(|n| n.parse().ok())
            else {
                continue;
            };
            let text = fs::read_to_string(e.path()).unwrap_or_default();
            let game = text.lines().find_map(|l| value(l, "name"));
            lib.games
                .insert(id, game.map_or_else(|| format!("game {id}"), String::from));
        }
        lib.steamapps.push(apps);
    }
    Some(lib)
}

/// The per-game folders `steamapps/<kind>/<id>` of every library.
fn per_game(cx: &ScanContext, lib: &Libraries, kind: &str) -> Vec<(u64, PathBuf)> {
    let mut out = Vec::new();
    for apps in &lib.steamapps {
        let dir = apps.join(kind);
        for e in fs::read_dir(cx.env.sys_path(&dir))
            .into_iter()
            .flatten()
            .flatten()
        {
            let id = e.file_name().to_str().and_then(|n| n.parse::<u64>().ok());
            if let Some(id) = id.filter(|id| (1..ADDED_BY_HAND).contains(id))
                && e.file_type().is_ok_and(|t| t.is_dir())
            {
                out.push((id, dir.join(e.file_name())));
            }
        }
    }
    out.sort();
    out
}

fn steams(cx: &ScanContext) -> Vec<Libraries> {
    let home = cx.env.unsys(&cx.env.home);
    ROOTS
        .iter()
        .filter_map(|r| libraries(cx, &home.join(r)))
        .collect()
}

/// A process working in the library's folder: Steam is updating it, or a
/// game runs from it.
fn in_use(cx: &ScanContext, path: &Path) -> Option<String> {
    crate::executor::process_working_in(cx.env, path)
        .map(|(pid, comm)| format!("in use by {comm} (pid {pid})"))
}

impl Scanner for GameCacheScanner {
    fn category(&self) -> Category {
        Category::GameCache
    }

    fn scan(&self, cx: &ScanContext) -> Result<Vec<BloatItem>, CoreError> {
        let mut out = Vec::new();
        for lib in steams(cx) {
            for (id, path) in per_game(cx, &lib, "shadercache") {
                let game = lib.games.get(&id);
                let label = match game {
                    Some(name) => format!("{name}: shader cache"),
                    None => format!("removed game {id}: shader cache"),
                };
                let busy = in_use(cx, &path);
                let Some(mut item) = new_item(cx, Category::GameCache, path, label, true) else {
                    continue;
                };
                item.preselected = game.is_none() && lib.complete && busy.is_none();
                item.note = busy.or_else(|| {
                    game.map(|_| "still installed: it can stutter until this is made again".into())
                });
                out.push(item);
            }
        }
        Ok(out)
    }
}

impl Scanner for GameDataScanner {
    fn category(&self) -> Category {
        Category::GameData
    }

    fn scan(&self, cx: &ScanContext) -> Result<Vec<BloatItem>, CoreError> {
        let mut out = Vec::new();
        for lib in steams(cx) {
            // A library on a drive that isn't plugged in may hold the game.
            if !lib.complete {
                continue;
            }
            for (id, path) in per_game(cx, &lib, "compatdata") {
                if lib.games.contains_key(&id) {
                    continue;
                }
                let busy = in_use(cx, &path);
                let label = format!("removed game {id}: its Windows folder");
                let Some(mut item) = new_item(cx, Category::GameData, path, label, false) else {
                    continue;
                };
                item.preselected = false;
                item.note = Some(busy.unwrap_or_else(|| {
                    "can hold saved games that are not in the Steam Cloud".into()
                }));
                out.push(item);
            }
        }
        Ok(out)
    }
}
