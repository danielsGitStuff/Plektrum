#!/usr/bin/env bash
# Refresh po/plektrum.pot from the sources and merge it into every po/<lang>.po.
cd "$(dirname "$0")/.."
xgettext --from-code=UTF-8 -C --kde -ki18n:1 -ki18nc:1c,2 -ki18np:1,2 -ki18ncp:1c,2,3 \
    -o po/plektrum.pot qml/*.qml cpp/shim.cpp src/*.rs 2>&1 | grep -v "character constant" >&2
for po in po/*.po; do msgmerge -q --update --backup=none "$po" po/plektrum.pot; done
