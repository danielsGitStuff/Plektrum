use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let kf = ["KCoreAddons", "KI18n", "KI18nQml", "KCrash", "KConfigCore"];
    let builder = CxxQtBuilder::new_qml_module(QmlModule::new("org.kde.plektrum").qml_file("qml/Main.qml").qml_file("qml/TrackDialog.qml"))
        .qt_module("Quick")
        .qt_module("QuickControls2")
        .qt_module("Widgets")
        .files(["src/bridge.rs"])
        .cpp_file("cpp/shim.cpp")
        .qrc_resources(["data/plektrum.svg"]);
    let (qt_headers, kf6) = header_dirs();
    for m in ["KI18n/KLocalizedString", "KCoreAddons/KAboutData", "KCrash/KCrash", "KConfig/kconfig_version.h"] {
        assert!(kf6.join(m).exists(), "KDE Frameworks 6 headers are missing ({}): install the KF6 development packages (KCoreAddons, KI18n, KCrash, KConfig).", kf6.join(m).display());
    }
    let builder = unsafe {
        builder.cc_builder(|cc| {
            cc.include(qt_headers.join("QtQmlIntegration"));
            cc.include(kf6.join("KConfig"));
            for m in kf {
                cc.include(kf6.join(m));
            }
        })
    };
    builder.build();
    for m in kf {
        println!("cargo:rustc-link-lib=KF6{}", &m[1..]);
    }
    println!("cargo:rerun-if-changed=cpp/shim.cpp");
    // Translations: po/<lang>.po -> <target dir>/locale/<lang>/LC_MESSAGES/plektrum.mo (needs gettext's msgfmt).
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    // OUT_DIR is <profile>/build/<pkg>-<hash>/out, or deeper in newer cargo layouts: the profile
    // dir (where the binary goes) is the parent of the "build" folder.
    let bin_dir = out.ancestors().find(|a| a.file_name().is_some_and(|n| n == "build")).and_then(|b| b.parent())
        .expect("OUT_DIR is not inside a cargo build folder");
    println!("cargo:rerun-if-changed=po");
    for e in std::fs::read_dir("po").unwrap().flatten() {
        let path = e.path();
        if path.extension().is_some_and(|x| x == "po") {
            let lang = path.file_stem().unwrap().to_string_lossy().into_owned();
            let dir = bin_dir.join("locale").join(&lang).join("LC_MESSAGES");
            std::fs::create_dir_all(&dir).unwrap();
            let ok = std::process::Command::new("msgfmt").arg("-o").arg(dir.join("plektrum.mo")).arg(&path).status();
            assert!(ok.is_ok_and(|s| s.success()), "msgfmt failed for {} (is gettext installed?)", path.display());
        }
    }
}

/// Qt's header directory (from qmake, as cxx-qt-build finds Qt) and the KF6 one, so the build works
/// on any distribution and in the Flatpak SDK. Override with QMAKE or KF6_INCLUDE_DIR.
fn header_dirs() -> (std::path::PathBuf, std::path::PathBuf) {
    println!("cargo:rerun-if-env-changed=QMAKE");
    println!("cargo:rerun-if-env-changed=KF6_INCLUDE_DIR");
    let query = |q: &str| {
        let qmakes = std::env::var("QMAKE").map(|q| vec![q]).unwrap_or_else(|_| vec!["qmake6".into(), "qmake".into()]);
        qmakes.iter().find_map(|qm| {
            let out = std::process::Command::new(qm).args(["-query", q]).output().ok()?;
            out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
        }).expect("qmake6 not found: install the Qt 6 development packages, or set QMAKE")
    };
    let qt_headers = std::path::PathBuf::from(query("QT_INSTALL_HEADERS"));
    let prefix = std::path::PathBuf::from(query("QT_INSTALL_PREFIX"));
    let kf6 = std::env::var("KF6_INCLUDE_DIR").map(std::path::PathBuf::from).ok()
        .or_else(|| [prefix.join("include/KF6"), "/usr/include/KF6".into(), "/app/include/KF6".into()].into_iter().find(|d| d.is_dir()))
        .expect("KDE Frameworks 6 headers not found (looked in <Qt prefix>/include/KF6 and /usr/include/KF6): install the KF6 development packages, or set KF6_INCLUDE_DIR");
    (qt_headers, kf6)
}
