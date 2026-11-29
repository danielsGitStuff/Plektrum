#!/usr/bin/env bash
# Plektrum launcher. Checks that the shared libraries and QML modules Plektrum needs are present
# and new enough, and if not, says which packages to install. Arguments are passed through.
# In a binary package the program sits next to this script as plektrum.bin; in the source tree
# the newest build in target/ is used. "plektrum --check" only runs the checks.
here="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
if [ -x "$here/plektrum.bin" ]; then
    bin="$here/plektrum.bin"
else
    bin=$(ls -t "$here"/target/release/plektrum "$here"/target/debug/plektrum 2>/dev/null | head -n1)
fi
if [ -z "$bin" ]; then
    echo "Plektrum is not built yet. Run: cargo build -p plektrum" >&2
    exit 1
fi

# Component -> package, per distribution family. Libraries and QML modules map to components below.
# shortcut: package names for families other than Arch are from documentation, not tested on those systems.
pkg() {
    local comp=$1
    case "$family" in
    arch) case $comp in
        qtbase) echo qt6-base ;; qtdeclarative) echo qt6-declarative ;; coreaddons) echo kcoreaddons ;;
        i18n) echo ki18n ;; crash) echo kcrash ;; config) echo kconfig ;; fluidsynth) echo fluidsynth ;;
        kirigami) echo kirigami ;; kirigamiaddons) echo kirigami-addons ;; desktopstyle) echo qqc2-desktop-style ;;
        esac ;;
    debian) case $comp in
        qtbase) echo libqt6widgets6 ;; qtdeclarative) echo "libqt6quick6 qml6-module-qtquick-controls qml6-module-qtquick-dialogs qml6-module-qtquick-layouts" ;;
        coreaddons) echo libkf6coreaddons6 ;; i18n) echo "libkf6i18n6 libkf6i18nqml6" ;; crash) echo libkf6crash6 ;;
        config) echo libkf6configcore6 ;; fluidsynth) echo libfluidsynth3 ;; kirigami) echo qml6-module-org-kde-kirigami ;;
        kirigamiaddons) echo qml6-module-org-kde-kirigamiaddons-formcard ;; desktopstyle) echo qml6-module-org-kde-desktop ;;
        esac ;;
    fedora) case $comp in
        qtbase) echo qt6-qtbase-gui ;; qtdeclarative) echo qt6-qtdeclarative ;; coreaddons) echo kf6-kcoreaddons ;;
        i18n) echo kf6-ki18n ;; crash) echo kf6-kcrash ;; config) echo kf6-kconfig ;; fluidsynth) echo fluidsynth-libs ;;
        kirigami) echo kf6-kirigami ;; kirigamiaddons) echo kirigami-addons ;; desktopstyle) echo kf6-qqc2-desktop-style ;;
        esac ;;
    suse) case $comp in
        qtbase) echo "libQt6Widgets6 libQt6DBus6" ;; qtdeclarative) echo "libQt6Quick6 qt6-declarative-imports" ;;
        coreaddons) echo libKF6CoreAddons6 ;; i18n) echo "libKF6I18n6 kf6-ki18n-imports" ;; crash) echo libKF6Crash6 ;;
        config) echo libKF6ConfigCore6 ;; fluidsynth) echo libfluidsynth3 ;; kirigami) echo kf6-kirigami-imports ;;
        kirigamiaddons) echo kirigami-addons6 ;; desktopstyle) echo kf6-qqc2-desktop-style ;;
        esac ;;
    esac
}

component_of_lib() {
    case $1 in
    libQt6Qml*|libQt6Quick*) echo qtdeclarative ;; libQt6*) echo qtbase ;;
    libKF6CoreAddons*) echo coreaddons ;; libKF6I18n*) echo i18n ;; libKF6Crash*) echo crash ;;
    libKF6Config*) echo config ;; libfluidsynth*) echo fluidsynth ;;
    esac
}

# Distribution family from /etc/os-release (ID, then ID_LIKE).
family=""
if [ -r /etc/os-release ]; then
    . /etc/os-release
    for id in $ID $ID_LIKE; do
        case $id in
        arch) family=arch ;; debian|ubuntu) family=debian ;; fedora|rhel) family=fedora ;; opensuse*|suse) family=suse ;;
        esac
        [ -n "$family" ] && break
    done
fi

problems=()   # human-readable lines
comps=()      # components to install
add_comp() { [[ " ${comps[*]} " == *" $1 "* ]] || comps+=("$1"); }

# Shared libraries: missing files, and too-old versions ("version `Qt_6.9' not found").
while IFS= read -r line; do
    if [[ $line =~ ^[[:space:]]*([^[:space:]]+)\ =\>\ not\ found ]]; then
        lib=${BASH_REMATCH[1]}
        problems+=("missing library: $lib")
        c=$(component_of_lib "$lib"); [ -n "$c" ] && add_comp "$c"
    elif [[ $line =~ version\ \`([^\']+)\'\ not\ found.*\((.*)\) ]]; then
        ver=${BASH_REMATCH[1]}
        lib=$(basename "$(echo "$line" | sed -E 's/.*: ([^:]+): version .*/\1/')")
        problems+=("too old: $lib (needs $ver)")
        c=$(component_of_lib "$lib")
        if [ -n "$c" ]; then add_comp "$c"; elif [[ $ver == GLIBC_* ]]; then problems+=("  This build needs a newer system (glibc). Build Plektrum from source on this system instead."); fi
    elif [[ $line =~ undefined\ symbol:\ ([^[:space:]]+) ]]; then
        # A library is there but older than the one Plektrum was built against.
        sym=${BASH_REMATCH[1]}
        case $sym in
        *KLocalized*|*KI18n*|*KLocalization*) c=i18n ;; *KAboutData*|*KCoreAddons*) c=coreaddons ;; *KCrash*) c=crash ;;
        *KConfig*|*KSharedConfig*) c=config ;; fluid_*) c=fluidsynth ;; *Qml*|*Quick*) c=qtdeclarative ;; *) c=qtbase ;;
        esac
        [[ " ${comps[*]} " == *" $c "* ]] || problems+=("too old: $(p=$(pkg "$c"); echo "${p:-$c}") lacks $(echo "$sym" | c++filt 2>/dev/null || echo "$sym")")
        add_comp "$c"
    fi
done < <(LC_ALL=C ldd -r "$bin" 2>&1)

# QML modules (loaded at run time, so the linker cannot see them).
qml_dir=""
for d in /usr/lib/qt6/qml /usr/lib64/qt6/qml /usr/lib/*-linux-gnu/qt6/qml; do
    [ -d "$d/QtQuick" ] && { qml_dir=$d; break; }
done
if [ -n "$qml_dir" ]; then
    for m in "org/kde/kirigami:kirigami" "org/kde/kirigamiaddons/formcard:kirigamiaddons" \
             "org/kde/desktop:desktopstyle" "QtQuick/Dialogs:qtdeclarative" "QtQuick/Controls:qtdeclarative"; do
        found=""
        for d in "$qml_dir" ${QML_IMPORT_PATH//:/ } ${QML2_IMPORT_PATH//:/ }; do
            [ -d "$d/${m%%:*}" ] && found=1
        done
        if [ -z "$found" ]; then
            problems+=("missing QML module: ${m%%:*}" )
            add_comp "${m##*:}"
        fi
    done
fi

if [ ${#problems[@]} -gt 0 ]; then
    msg="Plektrum cannot start because some parts of the system are missing or too old:"$'\n'
    for p in "${problems[@]}"; do msg+="  $p"$'\n'; done
    if [ ${#comps[@]} -gt 0 ]; then
        pkgs=$(for c in "${comps[@]}"; do pkg "$c"; done | tr '\n' ' ' | sed 's/ *$//')
        case $family in
        arch) msg+=$'\n'"Install them with:"$'\n'"  sudo pacman -S --needed $pkgs" ;;
        debian) msg+=$'\n'"Install them with:"$'\n'"  sudo apt install $pkgs" ;;
        fedora) msg+=$'\n'"Install them with:"$'\n'"  sudo dnf install $pkgs" ;;
        suse) msg+=$'\n'"Install them with:"$'\n'"  sudo zypper install $pkgs" ;;
        *) msg+=$'\n'"Install the packages of your distribution that provide: ${comps[*]} (Qt 6, KDE Frameworks 6, FluidSynth)." ;;
        esac
        msg+=$'\n'"If they are installed and still too old, your distribution may be older than the system Plektrum was built on."
    fi
    echo "$msg" >&2
    # Started from a menu or file manager: also show it in a window.
    if [ ! -t 2 ]; then
        if command -v kdialog >/dev/null; then kdialog --title Plektrum --error "$msg"
        elif command -v zenity >/dev/null; then zenity --error --title=Plektrum --text="$msg"
        elif command -v notify-send >/dev/null; then notify-send -u critical Plektrum "$msg"
        fi
    fi
    exit 1
fi

[ "${1:-}" = "--check" ] && { echo "All libraries and QML modules Plektrum needs are present."; exit 0; }
exec "$bin" "$@"
