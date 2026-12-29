# crumBS

Lists installed apps across pacman, dpkg, rpm, Flatpak, Snap, AppImages and unmanaged `.desktop` entries, finds their leftovers and reclaimable space, and removes what the user picks (to the trash where possible, with a history and `crumbs restore`). CLI plus an MCP server (`crumbs mcp`) and a window (`crumbs-gui`). Rust 2024, workspace of two crates, GPL-3.0-or-later. `README.md` is the user manual; `docs/json-schema.md` is the JSON contract; the design lives in `docs/superpowers/specs/`.

## Commands
- Format: `cargo fmt --all` (CI runs `cargo fmt --check`).
- Lint: `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
- Test: `cargo test --workspace --all-features --locked`. Everything runs inside fixture trees (`crumbs_core::testing::FixtureTree`); no test touches the real home or package database.
- Release build check: `cargo build --workspace --release --locked` (release compiles out the test hooks).
- Licences: `scripts/check-licenses.sh`. Other distros: `scripts/distro-check.sh` (podman).
- Release artifacts: `scripts/release.sh <version>`; see README, "Releasing". Release without asking once user-facing changes are on `main` and CI is green: merge a pull request with the version bump and its `CHANGELOG.md` section, let `tag-release.yml` tag it, confirm `release.yml` succeeds, then push the workflow's `aur` artifact to both AUR packages.

## Layout
- `crates/crumbs-core`: inventory (`sources/`), rules (`rules/`, `data/rules/apps.toml`), leftovers and orphans (`leftovers/`), bloat scanners (`bloat/`), planning (`plan/`, `removal/`), safety checks (`safety/`), execution (`executor/`), privilege batch (`privilege/`), history and restore.
- `crates/crumbs-cli`: commands in `src/cmd/` (shared confirm-and-execute flow in `cmd/act/`), MCP server in `src/mcp/`, integration tests in `tests/cli.rs` and `tests/mcp.rs` with insta snapshots in `tests/snapshots/`.
- `gui/`: the window, `crumbs-gui` (C++ and Qt Quick, Qt 6.7+, CMake). It only runs the `crumbs … --json` commands of `uq/pages/crumbs/page.toml`, and shows that page's own sections and `.js` files, which it embeds: `gui/settings/` stands in for uQ's `org.uq.settings` module and `gui/style/` is its Qt Quick Controls style. So a change to the page changes the window: build and run `sh gui/tests/smoke.sh BUILD_DIR` after one, and add any new `org.uq.settings` type the page uses to `gui/settings/`. `uq/pages/crumbs/host.js` is the write logic both hosts share. The guided cleanup (`gui/qml/Wizard*.qml`, logic in `gui/qml/wizard.js`, tested by `gui/tests/wizard.test.mjs`) is the window's own: it runs page.toml's commands behind one question (`Commands.runPlan`), plus the three of `gui/wizard.toml`, which are page.toml's `clean` commands for several kinds in one run. Keep those three equal to page.toml's (the test compares them), and never let a change run before the question is answered. Build: `cmake -S gui -B build -G Ninja && cmake --build build`; tests: `ctest --test-dir build`, `node --test gui/tests/*.test.mjs`.
- `packaging/`: AUR (`crum-bs`, `crum-bs-bin`; the only install route), Dolphin service menu (`kio/`). `scripts/`: build and release.

## Conventions
- Minimum Rust is `rust-version` in `Cargo.toml` (1.99); CI pins the same toolchain.
- JSON output is versioned: within `schema_version` 1 fields may be added, never removed or renamed. Document every new field and exit-code case in `docs/json-schema.md`, and user-facing behaviour in `README.md` and `CHANGELOG.md` (`## Unreleased`).
- Every change to the filesystem goes through a plan, the safety checks and the history. Never add a path that deletes outside `safety/`'s scopes, and never weaken a protected path.
- Root steps run in one batch through run0, pkexec or sudo; the MCP server never uses sudo.
- Pin GitHub Actions by commit SHA with the version in a comment.

## uQ integration
crumBS ships as part of the uQ desktop (installed by bindle with uq, scdr and noti-fi).
- uQ's, scdr's, noti-fi's and appOFholding's own state are claimed by rules in `data/rules/apps.toml`, so they are never offered as leftovers or orphans. Keep those rules when the apps move their files.
- `model::UQ_PACKAGES` are the desktop's own packages: `App::part_of` is `"uQ"` for them and `uninstall` removes them only with a second confirmation or `--desktop` (`desktop: true` over MCP).
- `uq/` holds what crumBS adds to uQ, installed by its packages: the "Uninstall…" app action (`uq/launcher/actions/`), which runs `crumbs uninstall --desktop-id %d` in a terminal, and the Storage and cleanup Settings page (`uq/pages/crumbs/`: `page.toml`, `logic.js` and QML components). The page only runs `crumbs … --json` commands declared in its `page.toml`; it never passes `--force`, `--desktop`, `--permanent` or `-i`, and its category lists must equal `docs/json-schema.md` (`tests/uq/logic.test.mjs` fails when a category is added). Its tests are `node --test 'tests/uq/*.test.mjs'` and `tests/uq/tst_page.qml` (CI only: needs Qt 6); a package must install the whole `uq/` folder (`scripts/test-packaging.sh uq_files`). Keep `--desktop-id` exact (`inventory::find_app_by_desktop_id`) and validated before anything is read. Check the folder with `uqctl integrations check uq/`.
- appOFholding owns the AppImages in its library (`~/Applications` once its database exists): crumBS does not list, clean or uninstall them (`sources/appimage.rs`, `appofholding_library`).
- crumBS is GPL-3.0-or-later; uq and noti-fi are MIT and scdr is MPL-2.0. Do not copy crumBS code into them. uQ talks to crumBS through its CLI and JSON (`scan --json`, `clean --json`) and, later, a launcher provider.
