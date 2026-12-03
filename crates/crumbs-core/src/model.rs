use std::path::PathBuf;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SourceKind {
    Pacman,
    Dpkg,
    Rpm,
    Flatpak,
    Snap,
    #[serde(rename = "appimage")]
    AppImage,
    Unmanaged,
}

impl SourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SourceKind::Pacman => "pacman",
            SourceKind::Dpkg => "dpkg",
            SourceKind::Rpm => "rpm",
            SourceKind::Flatpak => "flatpak",
            SourceKind::Snap => "snap",
            SourceKind::AppImage => "appimage",
            SourceKind::Unmanaged => "unmanaged",
        }
    }
}

impl FromStr for SourceKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pacman" => Ok(SourceKind::Pacman),
            "dpkg" => Ok(SourceKind::Dpkg),
            "rpm" => Ok(SourceKind::Rpm),
            "flatpak" => Ok(SourceKind::Flatpak),
            "snap" => Ok(SourceKind::Snap),
            "appimage" => Ok(SourceKind::AppImage),
            "unmanaged" => Ok(SourceKind::Unmanaged),
            other => Err(format!(
                "unknown source '{other}' (expected pacman, dpkg, rpm, flatpak, snap, appimage or unmanaged)"
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Installation {
    User,
    System,
    /// A named Flatpak installation other than the user and system ones.
    Custom(String),
}

impl Installation {
    /// `user`, `system` or `custom:<name>`; also the JSON form.
    pub fn label(&self) -> String {
        match self {
            Installation::User => "user".into(),
            Installation::System => "system".into(),
            Installation::Custom(name) => format!("custom:{name}"),
        }
    }
}

impl Serialize for Installation {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.label())
    }
}

/// An installed application. Paths are in-system (`env.unsys` applied).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct App {
    pub id: String,
    pub name: String,
    pub display_name: String,
    pub version: Option<String>,
    pub description: Option<String>,
    pub source: SourceKind,
    pub installation: Installation,
    pub install_size: Option<u64>,
    pub location: Option<PathBuf>,
    pub desktop_ids: Vec<String>,
    pub rdns_id: Option<String>,
    pub exec_names: Vec<String>,
    pub wm_classes: Vec<String>,
    pub has_gui: bool,
    /// The icon of the app's first launcher that names one (`Icon` in its
    /// desktop entry): a theme icon name or an absolute path. A Flatpak
    /// without one falls back to its rDNS id, which Flatpak exports icons
    /// under.
    pub icon: Option<String>,
    /// The menu group of the app's first launcher that has one: `Internet`, `Development`,
    /// `Games`, `Graphics`, `Multimedia`, `Office`, `System` or `Utilities`; null when no
    /// launcher says (see [`crate::desktop::menu_group`]).
    pub category: Option<String>,
    /// The desktop this package is a part of (`uQ`), if any. Removing it
    /// takes an extra confirmation; see [`desktop_of`].
    pub part_of: Option<String>,
    /// An unmanaged app's canonical program (symlinks followed), in-system.
    #[serde(skip)]
    pub program: Option<PathBuf>,
    /// The path the program was reached through, when it differs from
    /// `program` (a symlink such as `/usr/bin/foo`).
    #[serde(skip)]
    pub program_link: Option<PathBuf>,
}

impl App {
    /// Builds an app whose `id` is `<source>:<name>`; sources fill in the rest.
    pub fn new(source: SourceKind, name: &str) -> App {
        App {
            id: format!("{}:{name}", source.as_str()),
            name: name.to_string(),
            display_name: name.to_string(),
            version: None,
            description: None,
            source,
            installation: Installation::System,
            install_size: None,
            location: None,
            desktop_ids: Vec::new(),
            rdns_id: None,
            exec_names: Vec::new(),
            wm_classes: Vec::new(),
            has_gui: false,
            icon: None,
            category: None,
            part_of: desktop_of(source, name).map(str::to_string),
            program: None,
            program_link: None,
        }
    }
}

/// Packages that make up the uQ desktop: its shell, the pinned Hyprland,
/// and the apps it is built around. Removing one breaks the session or a
/// part of it, so `uninstall` asks twice (see `--desktop`). The `-bin`
/// names are the prebuilt packages Bindle installs in their place.
pub const UQ_PACKAGES: [&str; 9] = [
    "uq",
    "uq-bin",
    "uq-hyprland-pin",
    "scdr",
    "scdr-bin",
    "noti-fi",
    "noti-fi-bin",
    "crum-bs",
    "crum-bs-bin",
];

/// The desktop a package belongs to, by its package manager name. Flatpaks,
/// AppImages and unmanaged apps are never part of one.
pub fn desktop_of(source: SourceKind, name: &str) -> Option<&'static str> {
    let package = matches!(
        source,
        SourceKind::Pacman | SourceKind::Dpkg | SourceKind::Rpm
    );
    (package && UQ_PACKAGES.contains(&name)).then_some("uQ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uq_packages_are_part_of_the_desktop() {
        assert_eq!(
            App::new(SourceKind::Pacman, "uq").part_of.as_deref(),
            Some("uQ")
        );
        assert_eq!(
            App::new(SourceKind::Pacman, "crum-bs").part_of.as_deref(),
            Some("uQ")
        );
        assert_eq!(App::new(SourceKind::Pacman, "firefox").part_of, None);
        // Only a package is: an AppImage or Flatpak of the same name is not.
        assert_eq!(App::new(SourceKind::AppImage, "uq").part_of, None);
        assert_eq!(App::new(SourceKind::Flatpak, "scdr").part_of, None);
    }

    #[test]
    fn app_id_is_source_qualified() {
        assert_eq!(App::new(SourceKind::Pacman, "firefox").id, "pacman:firefox");
        assert_eq!(
            App::new(SourceKind::Flatpak, "org.mozilla.firefox").id,
            "flatpak:org.mozilla.firefox"
        );
        let app = App::new(SourceKind::AppImage, "GutCheck-0.19.0-x86_64.AppImage");
        assert_eq!(app.id, "appimage:GutCheck-0.19.0-x86_64.AppImage");
        assert_eq!(app.display_name, "GutCheck-0.19.0-x86_64.AppImage");
        assert_eq!(
            App::new(SourceKind::Unmanaged, "foo.desktop").id,
            "unmanaged:foo.desktop"
        );
    }

    #[test]
    fn source_kind_round_trips_from_str() {
        for kind in [
            SourceKind::Pacman,
            SourceKind::Dpkg,
            SourceKind::Rpm,
            SourceKind::Flatpak,
            SourceKind::Snap,
            SourceKind::AppImage,
            SourceKind::Unmanaged,
        ] {
            assert_eq!(kind.as_str().parse::<SourceKind>(), Ok(kind));
        }
        assert!("zypper".parse::<SourceKind>().is_err());
    }

    #[test]
    fn app_serializes_source_names() {
        let json = |k| serde_json::to_value(App::new(k, "x")).unwrap()["source"].clone();
        assert_eq!(json(SourceKind::Pacman), "pacman");
        assert_eq!(json(SourceKind::Flatpak), "flatpak");
        assert_eq!(json(SourceKind::AppImage), "appimage");
        assert_eq!(json(SourceKind::Unmanaged), "unmanaged");
    }
}
