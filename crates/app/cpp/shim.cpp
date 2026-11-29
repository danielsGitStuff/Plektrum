// KDE integration: QApplication, KAboutData, KI18n, KCrash, QML engine.
#include <QApplication>
#include <QIcon>
#include <QMessageBox>
#include <QQmlApplicationEngine>
#include <QQuickStyle>
#include <QtQml>

#include <KAboutData>
#include <KConfig>
#include <KConfigGroup>
#include <KSharedConfig>
#include <KCrash>
#include <KLocalizedQmlContext>
#include <KLocalizedString>

// UI language: the "Language" setting, or the system language if it is German or French, else British English.
static QString uiLanguage()
{
    const QString set = KConfig(QStringLiteral("plektrumrc")).group(QStringLiteral("General")).readEntry("Language", QString());
    if (!set.isEmpty()) {
        return set;
    }
    const QString sys = QLocale::system().name();
    return sys.startsWith(QLatin1String("de")) ? QStringLiteral("de") : sys.startsWith(QLatin1String("fr")) ? QStringLiteral("fr") : QStringLiteral("en_GB");
}

extern "C" int plektrum_run(int argc, char **argv)
{
    static int s_argc = argc;
    const QString lang = uiLanguage();
    qputenv("LANGUAGE", lang.toUtf8()); // also picks Qt's own translations (dialog buttons)
    QApplication app(s_argc, argv);
    // Catalogs next to the binary (built by build.rs); an installed copy in share/locale is found as usual.
    KLocalizedString::addDomainLocaleDir("plektrum", QCoreApplication::applicationDirPath() + QStringLiteral("/locale"));
    KLocalizedString::setLanguages({lang});
    KLocalizedString::setApplicationDomain("plektrum");

    KAboutData about(QStringLiteral("plektrum"),
                     i18n("Plektrum"),
                     QStringLiteral("0.1.0"),
                     i18n("Guitar tablature player and editor"),
                     KAboutLicense::GPL_V3,
                     i18n("© 2026 The Plektrum authors"));
    about.setDesktopFileName(QStringLiteral("io.github.danielsGitStuff.Plektrum"));
    about.setLicense(KAboutLicense::GPL_V3, KAboutLicense::OrLaterVersions); // as in Cargo.toml
    // No homepage and no bug tracker of its own yet; the default would send bugs to bugs.kde.org.
    about.setBugAddress(QByteArray());

    KAboutData::setApplicationData(about);
    // The installed theme icon if there is one, else the copy built into the program.
    QApplication::setWindowIcon(QIcon::fromTheme(QStringLiteral("io.github.danielsGitStuff.Plektrum"), QIcon(QStringLiteral(":/qt/qml/org/kde/plektrum/data/plektrum.svg"))));
    KCrash::initialize();

    if (qEnvironmentVariableIsEmpty("QT_QUICK_CONTROLS_STYLE")) {
        QQuickStyle::setStyle(QStringLiteral("org.kde.desktop"));
    }

    qmlRegisterSingletonType("org.kde.plektrum.about", 1, 0, "About", [](QQmlEngine *engine, QJSEngine *) -> QJSValue {
        return engine->toScriptValue(KAboutData::applicationData());
    });

    QQmlApplicationEngine engine;
    KLocalization::setupLocalizedContext(&engine);
    QStringList problems;
    QObject::connect(&engine, &QQmlEngine::warnings, [&](const QList<QQmlError> &ws) {
        for (const QQmlError &w : ws) problems << w.toString();
    });
    engine.loadFromModule("org.kde.plektrum", "Main");
    if (engine.rootObjects().isEmpty()) {
        // Usually a missing or too old QML module (Kirigami, Kirigami Addons, QQC2 Desktop Style).
        QMessageBox::critical(nullptr, i18n("Plektrum"),
                              i18n("Plektrum cannot show its window. A part of KDE Frameworks or Qt is probably missing or too old. "
                                   "Start Plektrum with plektrum.sh to see which packages to install.\n\n%1",
                                   problems.join(QLatin1Char('\n'))));
        return 1;
    }
    return app.exec();
}

// Tiny KConfig bridge for Rust: [General] group of plektrumrc.
extern "C" char *plektrum_config_get(const char *key)
{
    const QString v = KSharedConfig::openConfig()->group(QStringLiteral("General")).readEntry(key, QString());
    return v.isEmpty() ? nullptr : strdup(v.toUtf8().constData());
}

extern "C" void plektrum_config_set(const char *key, const char *value)
{
    KConfigGroup g = KSharedConfig::openConfig()->group(QStringLiteral("General"));
    g.writeEntry(key, QString::fromUtf8(value));
    g.sync();
}

extern "C" void plektrum_free(char *p)
{
    free(p);
}

// Translation for strings built in Rust, with %1… filled from args (caller frees the result).
extern "C" char *plektrum_i18n(const char *text, const char *const *args, int count)
{
    KLocalizedString s = ki18n(text);
    for (int i = 0; i < count; ++i) {
        s = s.subs(QString::fromUtf8(args[i]));
    }
    return strdup(s.toString().toUtf8().constData());
}
