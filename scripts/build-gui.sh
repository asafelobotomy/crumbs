#!/bin/sh
# Builds crumBS's window (gui/, Qt 6) on this machine and copies it, stripped, to
# dist/crumbs-gui-<version>-x86_64-linux, printing that path. It links the system's Qt, so the
# release builds it on Arch, for crum-bs-bin; crum-bs builds it from the source tarball.
# Needs cmake, ninja and Qt 6.7+ (qt6-base, qt6-declarative).
set -eu
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
build=${CRUMBS_GUI_BUILD_DIR:-target/gui-release}
cmake -S gui -B "$build" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCRUMBS_GUI_TESTS=OFF -DCMAKE_BUILD_WITH_INSTALL_RPATH=ON >&2
cmake --build "$build" >&2
mkdir -p dist
out=dist/crumbs-gui-$VERSION-x86_64-linux
cp "$build/crumbs-gui" "$out"
strip "$out"
chmod 755 "$out"
echo "$PWD/$out"
