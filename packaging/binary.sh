#!/usr/bin/env bash
# Build a binary package: dist/plektrum-<version>-<arch>.tar.gz with README, install.sh and
# uninstall.sh on top and the program, translations, launcher, menu entry and icon in plektrum/.
# Runs on systems with the same or newer libraries than the build machine; the launcher says
# what is missing otherwise.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release -p plektrum
# VERSION (CI: the release tag) names the package; otherwise the Cargo version.
ver=${VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)}
name="plektrum-$ver-$(uname -m)"
out="dist/$name"
rm -rf "$out"
# Top level: what a person reads or runs first. Everything else in plektrum/.
mkdir -p "$out/plektrum"
cp README.md packaging/install.sh packaging/uninstall.sh "$out/"
cp target/release/plektrum "$out/plektrum/plektrum.bin"
strip "$out/plektrum/plektrum.bin"
cp -r target/release/locale "$out/plektrum/"
cp plektrum.sh "$out/plektrum/plektrum"
cp crates/app/data/io.github.danielsGitStuff.Plektrum.desktop "$out/plektrum/"
cp crates/app/data/plektrum.svg "$out/plektrum/io.github.danielsGitStuff.Plektrum.svg"
tar -C dist -czf "dist/$name.tar.gz" "$name"
echo "dist/$name.tar.gz"
