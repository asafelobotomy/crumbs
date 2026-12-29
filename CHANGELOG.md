# Changelog

## Unreleased

## 0.15.0

- **Guided cleanup.** A new tab in the window takes you through it step by step: your files, the system's, big files, duplicates and leftovers. On each step you mark what should go, and what crumBS cleans by itself is already marked. The last step lists everything you marked and what happens to each thing. Then you are asked once, and it is all cleaned in one go. The system's files ask for your password once, not once for each kind.
- Nothing is removed before that one answer, and the tabs for each tool still work as before. Uninstalling apps stays on the Apps tab.
- `crumbs-gui --tab wizard` opens the window on it, and the dashboard has a button for it.

## 0.14.1

- The files that build and check crumBS are updated. Nothing changes in how it looks or works.

## 0.14.0

- **crumBS has its own window.** Open "crumBS" from your app menu, or run `crumbs-gui`. A dashboard shows how full each drive is, how much you can free, what crumBS suggests and your last cleanups. Beside it there is a tab for every tool: Clean up, System, Big files, Folders, Duplicates, Apps, Leftovers, History and Preferences. It does what the page in uQ Settings does, with the same questions before anything is removed, and it works on any desktop.
- `crumbs-gui --tab big` (or `clean`, `apps`, …) opens the window on that tab. A second launch brings the open window forward instead of opening another.
- The packages now need Qt 6 (`qt6-base`, `qt6-declarative`, `qt6-svg`) for the window. The `crumbs` command itself has not changed.
- **AI agents can use the storage tools.** `crumbs mcp` now also shows how full your drives are, your biggest files, which folders take the space and which grew, duplicates, and crumBS's advice. An agent can prepare moving a big file or a spare copy to the trash, or storing duplicates once, and nothing happens until you say yes to that plan. A copy goes to the trash only while the other one is still there and the same.
- **A new signing key.** Releases from this one on are signed with a new minisign key (`minisign.pub`, id `7AE21963C7B61E5F`). The key for 0.3.0 to 0.12.3 is kept in `docs/keys/`.
- 0.13.0 was never released; what it held is in this release.

## 0.12.3

- **Screen readers say what every field is** on crumBS's page in uQ Settings.

## 0.12.2

- The libraries crumBS is built on are updated. Nothing looks or works differently.

## 0.12.1

- **Changed settings stand out.** In Preferences on crumBS's page in uQ Settings, a setting that isn't at its default is tinted, and a button beside it says what the default is and puts it back.
- **Problems have codes.** What goes wrong in the daily upkeep or the low-space warning is logged with a code (`CRUMBS-001` to `CRUMBS-005`) that uQ's Settings › Problems explains, and a crash leaves a record there. What you see in a terminal has not changed.
- The low-space warning says so in the log when its notification can't be shown. It used to say nothing.

## 0.12.0

- **Duplicates.** A new tab lists files that are the same, byte for byte. On Btrfs and XFS, "Keep all, store once" frees the space and leaves every copy where it is; the kernel compares the content itself before it does. Or one copy goes to the trash. `crumbs dupes` does the same.
- **Folders.** A new tab shows which folders take the space, level by level, and which grew since about a week ago. `crumbs map` in a terminal.
- **Clean up by itself.** Switch it on in Preferences: once a day crumBS deletes what has been in the trash for 30 days and caches nothing has used for 90 (`upkeep_trash_days`, `upkeep_cache_days`). Nothing else, and it is off until you switch it on. On a drive mounted with `noatime` it leaves caches alone, as nothing tells which are used. `crumbs upkeep` shows what it would take.
- **Containers:** Docker's build cache and stopped containers are listed too. A Distrobox or Toolbox box never is.
- **Old AI model versions** from Hugging Face and downloads that never finished are a new kind, `ai-models`. The current version of a model is never listed.
- **Steam:** shader caches (`game-cache`), and the Windows folders of games you removed (`game-data`). Those can hold saves, so crumBS never picks one itself and they go to the trash.
- `crumbs clean --item` also takes the label of an item that is no file, such as a volume.

## 0.11.0

- **Big files.** A new tab lists your biggest files on every drive, with their kind and when you last opened them. Each can be shown in its folder, and one in your home folder can go to the trash. crumBS never picks one itself, and leaves Documents, Videos, hidden folders and other drives to you. `crumbs big` does the same.
- **Your drives** are on the overview, with a bar each and a mark on one that is almost full. `crumbs drives` in a terminal.
- **A warning before a drive is full.** Switch it on in Preferences: crumBS looks once a minute and shows a notification when less than 10% is free (`low_space_percent`). Off until you switch it on. `crumbs watch --enable` does the same.
- **Worth a look** names space that crumBS sees but leaves to you or another app, such as a big git history, a swap file beside zram, or another app's trash. `crumbs advice` in a terminal.
- **Old AI coding chats** are a new kind, `agent-history`: sessions of Claude Code and Codex unused for 30 days (`history_age_days`). They go to the trash, and the kind is off until you switch it on. Settings, memory and sign-ins are never touched.
- **A Rust project you are still working on can be cleaned in part.** A build profile unused for `build_age_days` goes on its own, and the biggest parts of the rest are listed for you to pick.
- Trash on another drive that holds folders only root can delete is held back, instead of being emptied part-way.
- Cleaning up interrupted pacman downloads holds pacman's own lock, so an update started at that moment waits.
- Run as root on btrfs, sizes leave out what snapshots hold too.
- Refresh on the overview also sizes the switched-off kinds again.

## 0.10.0

- **Old snapper snapshots can be cleaned up,** not only Timeshift's. `snapshots` keeps the newest `snapshots_keep` of each snapper configuration, and never deletes one you made by hand, one marked important, the one in use, the default, or one your boot menu can start. As before, only when you ask for it by name.
- **"Freed" is what the disk gets back.** On btrfs and XFS, space that a snapshot or a copy still holds is no longer counted in an item's size. It is named separately, in the terminal, in the JSON (`size_shared`, `total_shared`) and on the Settings page.
- **The trash on every drive.** `trash` also lists what you threw away on other mounted drives (`.Trash-<uid>`).
- **Package build folders.** `aur-build` lists what bindaru and Bindle built packages from, one package at a time, and `src`, `pkg` and old packages in `~/aur`. Bindle's copy of the Arch installer, kept for a factory restore, is held back.
- **More caches:** rustup, bun, node-gyp, Yarn, NuGet and Gradle's own downloads, Cargo's git copies, each separate profile of an app built on a browser, the folders an interrupted pacman download leaves, and the system libguestfs keeps to look inside virtual disks.
- **AI models from Hugging Face are held back.** They sit in `~/.cache`, but a model that has been taken down cannot be downloaded again.

## 0.9.7

- **The Preferences tab shows what crumBS really does.** Empty folder lists name the built-in folders crumBS looks in, every kind of file says what it is and how much space it holds, system kinds have switches of their own, and a value you changed has a button that says what it goes back to. "Reset all" puts everything back at once.
- **Changing a number no longer locks the page at every click.** The arrows can be pressed as often as you like; crumBS saves once, when you stop. The system log limit is a number with MB or GB beside it, saved the same way.
- **Folders can be picked** instead of typed, in every folder list. "Leave out of cleanups" says that it takes patterns.
- **The overview shows what is switched off,** with its size and an Include button, so developer caches no longer look like nothing.
- **Every kind of file can show what is in it,** biggest first, with why crumBS holds an item back, and one item can be cleaned on its own. A tile now says how much "Clean up" really frees when it holds items back. `crumbs clean --item <path> <category>` does the same.
- **A new git project under `~/.cache` is held back too.** One made with `git init` with nothing staged yet was not recognised as someone's work, so a cleanup could have deleted it for good.
- `crumbs scan --switched-off` scans only the categories that are switched off. `crumbs config show --json` adds `defaults`, `looks_in` and each number's `min`. `snapshots_keep` is a count, not days.

## 0.9.6

- **Settings page looks like uQ's own.** The 0.9.6 release carries the Settings page change, since the last one stopped before publishing (its changelog heading was in the wrong form).

## 0.9.5

- **Settings page looks like uQ's own.** An icon on every setting row in its uQ Settings page, and the page laid out like uQ's own.

## 0.9.4

- **Developer caches include GutCheck's copies of your uncloned repos** (`~/.config/GutCheck/remote-cache`). GutCheck keeps shallow clones of GitHub repos that are not in your workspace to check their files, and downloads them again when needed (uQ limits them to 2 GB). Like the other developer caches, it is listed only when `dev-cache` is turned on. Build folders inside your projects stay with `build-output`.

## 0.9.3

- **Emptying the trash no longer stops at a folder of yours that cannot be listed.** makepkg leaves a build's `pkg/` folder at mode 0311, so a trashed `paru` or `makepkg` cache failed with "refusing: cannot check ... for other filesystems: Permission denied" and the Trash row said "Some items couldn't be removed". Your own folders get their owner's permissions back before that check, as they already did before the delete, and that never reaches past the filesystem the folder is on.

## 0.9.2

- **Emptying the trash no longer stops at folders owned by root.** A folder built as root (a `paru` or `makepkg` build tree, say) and then moved to the trash could not be deleted as you, so the Trash row said "Some items couldn't be removed" and the entry stayed. crumbs now spots such folders when it scans the trash and deletes them with administrator rights (one password prompt), from inside your checked `Trash/files` folder; their `.trashinfo` is still deleted as you. The plan says so in a note, and the JSON scope is `home-trash-root`.

## 0.9.1

- Security: serde_json 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650).
- The uQ Settings page is checked against uQ 0.3.85, with that release's kit checks.

## 0.9.0

- **Cleaning caches frees the space now.** App caches, thumbnails, browser caches, developer caches and the caches of web-based apps are deleted for good instead of moved to the trash: they rebuild themselves, and in the trash they kept taking the same disk space, so a cleanup looked like it did nothing. In uQ Settings these rows now say "Deleted for good" and ask under that question. Old logs, old AppImage versions and build folders still go to the trash and can be put back.

## 0.8.9

- **`crumbs` finds Telegram by its desktop id.** Telegram's id is `org.telegram.desktop` (file `org.telegram.desktop.desktop`); a query that already ended in `.desktop` was only compared as a file name, so `crumbs uninstall org.telegram.desktop` found nothing. The query is now compared with `.desktop` added too.

## 0.8.8

- **The AUR is the only install route.** Releases no longer build an AppImage, `.deb` or `.rpm`; they ship the static binary and the source tarball the AUR packages `crum-bs-bin` and `crum-bs` use. crumbs itself still finds and removes apps on Debian, Ubuntu and Fedora as before.

## 0.8.7

- **Uninstall with crumbs, from Dolphin.** Right-click an AppImage, or a launcher in an `applications` folder, and pick *Uninstall with crumbs…*: a terminal opens with crumbs' usual preview and `Proceed?`. The packages install the entry to `/usr/share/kio/servicemenus/crumbs-uninstall.desktop` (`packaging/kio/`).
- **`crumbs uninstall --file PATH`** takes the app that is that file: an AppImage crumbs lists (by its own file), an unmanaged app's program, or a launcher in an `applications` folder (by its desktop id, like `--desktop-id`). Anything else is refused with exit 2 before anything changes.

## 0.8.6

- **File writes and path decoding come from uQ's shared kit.** The settings write and the decoding of `file://` paths now use uQ's `uq-fs` kit (`crates/crumbs-core/src/uq_fs.rs`, pinned in `uq/native.toml`), the same code the other uQ apps use. Nothing changes in how crumbs looks or behaves.

## 0.8.5

- **Settings are written safely:** `crumbs config` syncs the new `config.toml` to disk before it replaces the old one, so a crash or power cut leaves the old file or the new one, never an empty one.

## 0.8.4

- **uQ page:** Uninstall… opens a dialog that shows what goes (Everything, Keep Settings & Data, or Leftovers, with the files each removes), then a progress bar, then what was removed and what stayed. An open app is still never forced.
- Tick several apps and use "Uninstall selected…" to remove them one after another, with "Stop after this one".
- The overview shows a ring chart of the space you can free by kind, with sizes and shares.
- The page refreshes when uQ shows it again from its cache.

## 0.8.3

- The desktop entry lists one main menu category (`System;Filesystem;`), so menus no longer show crumbs twice.

## 0.8.2

- **No more endless "Working…":** without a terminal (uQ's Storage page, `crumbs mcp`), a privileged run now gives up when the password prompt gets no answer within 2 minutes: the escalation program is stopped, polkit drops its dialog, and crumbs reports exit 5 ("no answer to the password prompt") instead of waiting for ever. Once the root shell runs, there is still no limit. While an uninstall or system cleanup runs, the page also says to enter your password in the dialog.

## 0.8.1

- **System leftovers no longer include software in use:** `orphans --system` (and uQ's "System leftovers") listed every unowned folder in `/opt`, so a hand-installed SDK or runtime linked from `/usr/local/bin` (`gcloud -> /opt/google-cloud-sdk/...`), named by a link in `/opt` itself (`/opt/gradle -> gradle-8.14.3`), on your `PATH` (`/opt/node22/bin`) or running right now was offered for deletion as root. Those are now left out.
- **Snap data:** `~/snap/<name>` is matched to the installed snap of that name. Before, it was never matched: an installed snap's data was listed as an orphan ("does not match any installed app", with `--show-low`) and `uninstall snap:<name>` left it behind.
- **uQ Settings:** a "Put back" that finds nothing to restore now says why ("Couldn't put this back: no matching history entry") instead of "Something went wrong". The page's tests follow uQ v0.3.21's test kit, and CI checks the page with that release's `uqctl`.

## 0.8.0

- **uQ Settings, Apps tab redesigned:** apps are sorted into menu categories (Internet, Multimedia, Graphics, Office, Games, Development, Utilities, System, Other), each folding away with its app count and size; the biggest opens first and a search opens them all. Each app is a framed tile with its icon, name, source, size and its own Uninstall… button inside the frame (no more button at the far edge of a wide row, next to the wrong app), two tiles to a line on a wide window. An open preview takes the whole line. Needs crumbs with `category` (below); with an older crumbs the apps are sorted by source instead.
- **uQ Settings, the other tabs:** Overview, Leftovers and History rows are framed tiles too, with the size and the button together on one side of the tile, so a button is always next to what it acts on.
- **`category` on every app (JSON):** `apps list` and `apps show` carry `category`, the menu group of the first launcher whose `Categories=` names one (null when none does).

## 0.7.0

- **Uninstalling an app that is open:** `uninstall --close-running` asks a running app to quit (SIGTERM, never SIGKILL), waits up to 10 seconds and refuses as before if it stays up. uQ's Storage and cleanup page keeps the uninstall preview open when crumBS refuses, says plainly that the app is open (a tray app such as CopyQ always is) and offers "Close it and uninstall", instead of closing the preview and leaving the person with nothing to do.

- **Sizes on compressed btrfs:** btrfs reports compressed files at their uncompressed size, so a Rust `target` folder could be listed at three times the space it takes. `scan` now marks such sizes `≤` with a note, and `clean`, `uninstall` and `orphans --clean` previews say the space freed can be smaller. JSON: `size_uncompressed` on a BloatItem, `uncompressed_sizes` on a CategoryReport and `uncompressed` in a Finding's `size`, each present only when set. Running as root, crumbs reads the real on-disk size, as `compsize` does.
- **`build-output`:** also finds electron-builder's `dist` (beside its config file) and Godot's `.godot` import cache (beside `project.godot`).
- **Orphans:** no longer lists data of installed software under another name: folders named after an installed program (`~/.config/gh`, `~/.cargo`, `~/.npm`), AUR variants' files under the plain name (`paru-bin`), the apps in appOFholding's library (GutCheck's settings, say), the desktop's shared files (`kdeglobals`, `recently-used.xbel`, `user-places.xbel`, `pki`) and the `containers` storage. Go's build cache and settings and the NVIDIA shader cache are now their packages' leftovers.
- **uQ:** `~/.local/share/uq` and uq-dev's `~/.local/share/uq-dev` (uq), and `~/.local/share/notifd.prev`, `~/.local/state/notifd` and `~/.local/state/notify` (noti-fi) are claimed, so they are never offered as orphans.

## 0.6.0

- **`crumbs config`:** `show`, `set`, `add`, `remove` and `reset` read and change `~/.config/crumbs/config.toml` one key at a time, refusing a value the config would not accept before anything is written. With `--json` the result lists every value in effect and every key with the kind of value it takes, so uQ's Storage and cleanup page can offer the settings.
- **App icons:** apps in `apps list` and `apps show` (JSON) carry `icon`, the `Icon=` of their launcher (a Flatpak app's id when it has none).
- **uQ Settings page, rebuilt:** Storage and cleanup now has the tabs and cards of Settings' own pages (Overview, Apps, Leftovers, History, Preferences) and needs a uQ with `uq_api = 2`. Every long read shows a progress bar; the space you can free shows a share bar per category; apps show their icons. Uninstall… first shows what would be removed, grouped and saying what goes to the trash and what goes for good, and lets you keep your settings and data or remove only the leftovers. New: system leftovers in `/opt` (deleted with your password), and a Preferences tab for crumBS's own settings through `crumbs config`.
- **Uninstall groups:** each action of an `uninstall` or `orphans --clean` plan carries `group` in JSON (`app`, `data`, `settings`, `cache` or `launchers`), so a preview can say plainly what goes.

## 0.5.0

- **uQ Settings page:** Storage and cleanup (`uq/pages/crumbs/`), under Apps in uQ Settings: space you can free (user files, and the system on request) with a Clean up button per category, leftovers of removed apps, recent cleanups with Put back, and your apps by size with Uninstall…. It runs the existing `crumbs … --json` commands, asks before every change, never forces one, and shows crumBS's own refusals as they are. The `crum-bs` and `crum-bs-bin` packages install it (the `.deb` and `.rpm` do not: uQ is Arch-only); `crum-bs-bin` now also installs the "Uninstall…" action, and builds from the release's source tarball for that.
- **`uninstall --desktop-id <id>`:** removes the app that owns a launcher, named by its desktop file id (`firefox.desktop`) and nothing else. An id that is not a plain desktop file id, or that no app or several apps own, is refused with exit 2. The usual preview, `Proceed?` and the second question for uQ's own packages still apply.
- **uQ:** an "Uninstall…" app action (`uq/launcher/actions/crumbs-uninstall.appaction`) on every app row in uQ's launcher, running `crumbs uninstall --desktop-id` in a terminal. The `crum-bs` package and the `.deb` install it to `/usr/share/uq/launcher/actions/`.

## 0.4.0

- **`build-output`** (off by default): build folders git ignores in your projects: Cargo's `target`, `node_modules` and web bundler caches, Gradle's and CMake's `build`, a project's `.gradle`, Python `.venv`s. Recent ones and any in a repository a process works in are not preselected. New config keys `project_dirs` and `build_age_days`.
- **`containers`:** podman's and Docker's untagged images (pruned by the engine) and unused volumes (never preselected).
- **`aur-build`:** pamac's build trees in `/var/tmp` (or its `BuildDirectory`), deleted permanently while no process works in them.
- **`app-cache`:** the Chromium caches of Electron apps in `~/.config` (Discord, VS Code, Cursor, Claude, ...), held back while the app runs.
- **`pkg-cache`:** also every cached version of packages no longer installed (`paccache -ruk0`).
- **Deleting** a tree that holds read-only folders of yours (Go's module cache) now completes: their write permission is restored first, by file descriptor, never outside the tree.
- **`snapshots`** (system, opt-in): Timeshift snapshots beyond the newest `snapshots_keep` (3), deleted by Timeshift in the root step.

## 0.3.0

- **uQ:** never offers uQ's, scdr's, noti-fi's or appOFholding's own files as leftovers or orphans. A package that is part of the uQ desktop (uq, uq-hyprland-pin, scdr, noti-fi, crum-bs) is removed only when asked twice: a second question at a terminal, `--desktop` otherwise (`desktop: true` over MCP). `apps show` and the JSON `part_of` field say which packages those are.
- **appOFholding:** once it is in use, the AppImages in its library (`~/Applications`) are its own: crumbs no longer lists them, offers their old versions to `appimage-old` or uninstalls them.
- **Releases:** `SHA256SUMS` is signed with minisign (`SHA256SUMS.minisig`, key in `minisign.pub`), and the release build pins appimagetool and the AppImage runtime by version and checksum.
- **Cache safety:** a folder in `~/.cache` that holds a git working tree, or that a running process works in, is no longer preselected (`contains a git checkout (...)`, `in use by cargo (pid ...)`); a git checkout is not counted as rebuildable.
- **`clean --exclude <pattern>`:** leaves out what a pattern matches for one run, as the config's `exclude` does; `preview_clean` takes `exclude` over MCP.
- **Full disks:** over 90% full, a clean that would move things to the trash says it frees nothing until the trash is emptied and points at `--permanent`.
- **Measured cleanup:** what `paccache`, `pacman -Sc`, `apt-get clean`, `dnf clean`, `journalctl --vacuum-*`, `systemd-tmpfiles --clean` and `flatpak uninstall --unused` free is measured and reported (`freed` on the result in JSON).
- **`flatpak-unused`:** lists the runtimes Flatpak would remove, by name, and nothing when there are none, instead of an item of unknown size every time.

## 0.2.0

The first public release.

- **Apps:** lists apps from pacman, dpkg, rpm, Flatpak, Snap, AppImages and unmanaged installs, with their sizes and leftovers (`crumbs apps list`, `crumbs apps show`).
- **Uninstall:** removes an app with its leftovers, after a preview, through the system package manager. Root steps run as one batch with a single prompt (run0, pkexec or sudo).
- **Clean:** finds and removes caches, logs, trash, temp files and system bloat such as package caches and orphan packages (`crumbs scan`, `crumbs clean`, `crumbs orphans`).
- **Safety:** every deletion is checked against safety scopes, moved to the trash where possible, recorded in the history and can be restored (`crumbs restore`).
- **MCP:** `crumbs mcp` serves the read and preview tools over stdio; `apply` asks you to confirm each plan.
- **Distros:** Arch and Manjaro, Debian and Ubuntu, and Fedora.
- **Packages:** an AppImage that needs no libfuse2, `.deb` and `.rpm` packages, the AUR packages `crum-bs` and `crum-bs-bin`, and a static x86_64 binary.
