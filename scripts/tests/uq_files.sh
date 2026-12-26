# shellcheck shell=sh
# What the AUR packages install under /usr/share/uq equals the uq/ folder (its launcher action
# and every file of the Settings page). This runs each PKGBUILD's package() in a scratch tree:
# no makepkg or container needed, so CI can run it too. scripts/tests/aur.sh checks the same of
# the built packages. Both also install the Dolphin entry (packaging/kio/).
. "$(dirname "$0")/lib.sh"
SCRATCH=$HOME/.cache/crumbs-test/uq-files
rm -rf "$SCRATCH"

want() {
    (cd uq && find diag launcher pages -type f | sort) |
        sed -e 's|^diag/|usr/share/uq/diag/|' -e 's|^launcher/|usr/share/uq/launcher/|' -e 's|^pages/|usr/share/uq/settings/pages/|' | sort
}
[ -n "$(want)" ] || fail "uq/ holds no files"

for pkg in crum-bs crum-bs-bin; do
    check "${pkg}_package_installs_the_uq_folder"
    src=$SCRATCH/$pkg/src
    out=$SCRATCH/$pkg/pkg
    mkdir -p "$src/crumbs-$VERSION" "$out"
    cp -r LICENSE README.md uq gui "$src/crumbs-$VERSION/"
    mkdir -p "$src/crumbs-$VERSION/packaging"
    cp -r packaging/kio packaging/systemd "$src/crumbs-$VERSION/packaging/"
    # What the build leaves for package(): the release binary, or the downloaded static one.
    mkdir -p "$src/crumbs-$VERSION/target/release"
    echo '#!/bin/sh' > "$src/crumbs-$VERSION/target/release/crumbs"
    echo '#!/bin/sh' > "$src/crumbs-$VERSION-x86_64-linux-musl"
    # The window: built by build(), or downloaded beside the static binary.
    mkdir -p "$src/crumbs-$VERSION/gui-build"
    echo '#!/bin/sh' > "$src/crumbs-$VERSION/gui-build/crumbs-gui"
    echo '#!/bin/sh' > "$src/crumbs-gui-$VERSION-x86_64-linux"
    # shellcheck disable=SC2016 # $srcdir and $pkgdir are expanded by the inner shell
    bash -euc 'cd "$1"; srcdir=$1; pkgdir=$2; CARCH=x86_64; . "$3"; package' _ "$src" "$out" "$PWD/packaging/aur/$pkg/PKGBUILD" ||
        fail "$pkg: package() failed"
    got=$(cd "$out" && find usr/share/uq -type f | sort)
    [ "$got" = "$(want)" ] || fail "$pkg installs under usr/share/uq: $(echo "$got" | tr '\n' ' '); want: $(want | tr '\n' ' ')"
    [ -f "$out/usr/bin/crumbs" ] || fail "$pkg: no /usr/bin/crumbs"
    [ -x "$out/usr/bin/crumbs-gui" ] || fail "$pkg: no /usr/bin/crumbs-gui"
    for f in applications/io.github.asafelobotomy.crumbs.desktop metainfo/io.github.asafelobotomy.crumbs.metainfo.xml \
        icons/hicolor/scalable/apps/io.github.asafelobotomy.crumbs.svg; do
        [ -f "$out/usr/share/$f" ] || fail "$pkg: the window's $f is not installed"
    done
    [ -f "$out/usr/share/kio/servicemenus/crumbs-uninstall.desktop" ] || fail "$pkg: no Dolphin entry"
    [ -f "$out/usr/lib/systemd/user/crumbs-watch.service" ] || fail "$pkg: no low-space warning service"
    for unit in crumbs-upkeep.service crumbs-upkeep.timer; do
        [ -f "$out/usr/lib/systemd/user/$unit" ] || fail "$pkg: no $unit"
    done
    [ -f "$out/usr/share/licenses/$pkg/LICENSE" ] || fail "$pkg: no licence"
done

rm -rf "$SCRATCH"
pass
