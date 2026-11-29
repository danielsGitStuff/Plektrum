#!/usr/bin/env bash
# Install Plektrum for the current user (no root needed). Run it from the unpacked binary package.
set -euo pipefail
src="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)/plektrum"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
app="$data/plektrum"
bin="$HOME/.local/bin"
desktop="$data/applications/io.github.danielsGitStuff.Plektrum.desktop"
icon="$data/icons/hicolor/scalable/apps/io.github.danielsGitStuff.Plektrum.svg"

if [ ! -x "$src/plektrum.bin" ]; then
    echo "Run this script from the unpacked Plektrum package (plektrum.bin is missing here)." >&2
    exit 1
fi

# Same checks as at every start; stops here with install hints if something is missing.
"$src/plektrum" --check || exit 1

cat <<MSG

Plektrum will be installed for you ($USER):
  program       $app/
  command       $bin/plektrum
  menu entry    $desktop
  icon          $icon
Settings stay in ~/.config/plektrumrc. Remove everything again with: $app/uninstall.sh
MSG
read -r -p "Continue? [Y/n] " answer
case "${answer:-y}" in [yY]*|[jJ]*) ;; *) echo "Nothing installed."; exit 0 ;; esac

rm -rf "$app"
mkdir -p "$app" "$bin" "$(dirname "$desktop")" "$(dirname "$icon")"
cp -r "$src/plektrum.bin" "$src/plektrum" "$src/locale" "$src/../uninstall.sh" "$src/../README.md" "$app/"
ln -sfn "$app/plektrum" "$bin/plektrum"
cp "$src/io.github.danielsGitStuff.Plektrum.svg" "$icon"
# Absolute path: ~/.local/bin is not on every PATH.
sed "s|^Exec=.*|Exec=\"$app/plektrum\" %f|" "$src/io.github.danielsGitStuff.Plektrum.desktop" > "$desktop"

# Let the menu see the new entry right away.
command -v update-desktop-database >/dev/null && update-desktop-database -q "$(dirname "$desktop")" || true
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true

echo "Installed. Start Plektrum from the application menu or with: plektrum"
case ":$PATH:" in *":$bin:"*) ;; *) echo "Note: $bin is not on your PATH; until it is, use the menu or $bin/plektrum." ;; esac
