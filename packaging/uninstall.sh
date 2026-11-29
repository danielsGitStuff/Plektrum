#!/usr/bin/env bash
# Remove a per-user Plektrum installation made by install.sh. Settings (~/.config/plektrumrc) stay.
set -euo pipefail
data="${XDG_DATA_HOME:-$HOME/.local/share}"
app="$data/plektrum"
link="$HOME/.local/bin/plektrum"
desktop="$data/applications/io.github.danielsGitStuff.Plektrum.desktop"
icon="$data/icons/hicolor/scalable/apps/io.github.danielsGitStuff.Plektrum.svg"

echo "This removes:"
for f in "$app/" "$link" "$desktop" "$icon"; do [ -e "$f" ] || [ -L "$f" ] && echo "  $f"; done
read -r -p "Continue? [y/N] " answer
case "${answer:-n}" in [yY]*|[jJ]*) ;; *) echo "Nothing removed."; exit 0 ;; esac

# Only remove the command if it is our link.
[ -L "$link" ] && [ "$(readlink "$link")" = "$app/plektrum" ] && rm -f "$link"
rm -f "$desktop" "$icon"
rm -rf "$app"
command -v update-desktop-database >/dev/null && update-desktop-database -q "$(dirname "$desktop")" || true
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
echo "Plektrum removed. Your settings in ~/.config/plektrumrc are kept."
