//! `uninstall --file PATH`: the app that is this file, as a file manager's
//! "Uninstall with crumbs" passes it. Only exact matches: an AppImage (or an
//! unmanaged app's program) whose own file is PATH, or a launcher PATH in an
//! `applications` folder, by its desktop id.

use super::*;

pub(super) fn resolve_file<'a>(
    env: &Env,
    inv: &'a Inventory,
    file: &Path,
) -> Result<&'a App, Refusal> {
    let shown = sanitise(&file.to_string_lossy());
    let Some(real) = canonical(env, file) else {
        return Err(Refusal::new(2, format!("can't open {shown}")));
    };
    if file.extension().is_some_and(|e| e == "desktop") {
        let in_menu = file
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|d| d == "applications");
        let id = file.file_name().map(|n| n.to_string_lossy().into_owned());
        return match id {
            Some(id) if in_menu => resolve_desktop_id(inv, &id),
            _ => Err(Refusal::new(
                2,
                format!(
                    "{shown} is not an installed launcher (those are in an applications folder)"
                ),
            )),
        };
    }
    let is_it = |p: &Option<PathBuf>| {
        p.as_deref()
            .and_then(|p| canonical(env, p))
            .is_some_and(|p| p == real)
    };
    let hits: Vec<&App> = inv
        .apps
        .iter()
        .filter(|a| is_it(&a.location) || (a.source == SourceKind::Unmanaged && is_it(&a.program)))
        .collect();
    match hits.as_slice() {
        [app] => Ok(app),
        [] => Err(Refusal::new(
            2,
            format!(
                "no installed app is {shown}. crumbs knows AppImages in ~/Applications, \
                 ~/.local/bin, ~/Downloads and the folders in appimage_dirs"
            ),
        )),
        many => Err(Refusal::new(
            2,
            format!("several apps are {shown}; name the one to remove:"),
        )
        .with_details(
            many.iter()
                .map(|a| format!("{}  {}  {}", a.id, a.display_name, a.source.as_str()))
                .collect(),
        )),
    }
}

/// `path` as the system sees it (inside a test's root), links resolved. A
/// relative path is taken from the current folder.
fn canonical(env: &Env, path: &Path) -> Option<PathBuf> {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(path)
    };
    env.sys_path(&abs).canonicalize().ok()
}
