# Plektrum

A guitar tablature player and editor for KDE, in the spirit of Guitar Pro 5.
Rust core, Kirigami (QML) desktop UI via cxx-qt, FluidSynth for sound.

- Opens and plays `.gp3`, `.gp4`, `.gp5`; saves `.gp5`
- Tab editing with keyboard and an edit palette (durations, dynamics, effects),
  range selection, undo/redo
- Track panel with mute/solo, volume, pan, bar overview; track dialog
  (instrument, strings, tuning, capo, sound)
- Optional standard notation above the tab, zoom, light/dark tab colours

## Build and run

Needs Rust, Qt 6, KDE Frameworks 6 (Kirigami, Kirigami Addons, KI18n, KConfig,
KCrash, KCoreAddons), FluidSynth and a General MIDI SoundFont
(e.g. `soundfont-fluid`).

```bash
cargo build -p plektrum
./plektrum.sh path/to/song.gp5
```

`cargo test` runs the reader/writer, sequencer and editing tests.

`plektrum.sh` checks the shared libraries and QML modules first and, if something is missing or
too old, names the packages to install (Arch, Debian/Ubuntu, Fedora, openSUSE). Building also
needs gettext (`msgfmt`) for the translations.

### Binary package

```bash
packaging/binary.sh
```

builds `dist/plektrum-<version>-<arch>.tar.gz`: the program, its translations and the checking
launcher `plektrum`. It runs on systems with the same or newer libraries than the build machine.
Inside the unpacked package, `./install.sh` checks the libraries and installs for the current user
(`~/.local/share/plektrum`, `~/.local/bin/plektrum`, menu entry and icon as `io.github.danielsGitStuff.Plektrum`);
`uninstall.sh` removes it again and keeps the settings.

### Releases

Pushing a tag such as `2026.11.29.0` makes the GitHub workflow build the Flatpak and the binary package
and attach both to a release of that tag:

```bash
git tag 2026.11.29.0 && git push origin 2026.11.29.0
```

## Keys (selection)

| Key | Action |
|---|---|
| Arrows, Home/End, Ctrl+←/→ | Move the edit cursor (Shift extends the selection) |
| Home/End, Ctrl+Home/End | Start/end of the bar, start/end of the song; playback moves along |
| 0–9 | Enter a fret (two quick digits = 10–99) |
| Del | Delete note(s) |
| + / − / . | Longer / shorter / dotted |
| R, X, O, L | Rest, dead note, ghost note, tie |
| Ins / Shift+Del | Insert / delete beat |
| Ctrl+Z / Ctrl+Shift+Z | Undo / redo |
| Space | Play / pause |
| Ctrl++ / Ctrl+− / Ctrl+0 | Zoom |

The full list is in the Edit and Note menus.

License: GPL-3.0-or-later (see `LICENSE`).
