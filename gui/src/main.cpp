// crumBS's window: a dashboard and a tab for each way of freeing space. It is a front end for
// the `crumbs` command line and runs only the commands of the Settings page's page.toml.
#include "host.h"
#include "iconprovider.h"
#include "instance.h"
#include "uqdiag.h"
#include "uqwheel.h"

#include <QFont>
#include <QGuiApplication>
#include <QIcon>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickStyle>
#include <QTextStream>

static const char *const Usage =
    "usage: crumbs-gui [--tab TAB] [--new-window]\n"
    "       crumbs-gui --version | --help\n\n"
    "Opens crumBS's window, or brings the open one to the front.\n"
    "TAB is one of: dashboard, wizard, clean, system, big, folders, duplicates, apps, leftovers,\n"
    "history, preferences.\n";

int main(int argc, char **argv)
{
    // uQ's log format and crash records (uQ's native/uq-diag).
    uqdiag::init("crumbs-gui", CRUMBS_GUI_VERSION);
    QStringList args;
    for (int i = 1; i < argc; ++i)
        args.append(QString::fromLocal8Bit(argv[i]));

    QString tab;
    bool newWindow = false;
    for (int i = 0; i < args.size(); ++i) {
        const QString &a = args.at(i);
        if (a == QLatin1String("--version") || a == QLatin1String("-V")) {
            QTextStream(stdout) << "crumbs-gui " << CRUMBS_GUI_VERSION << '\n';
            return 0;
        }
        if (a == QLatin1String("--help") || a == QLatin1String("-h")) {
            QTextStream(stdout) << Usage;
            return 0;
        }
        if (a == QLatin1String("--new-window")) {
            newWindow = true;
        } else if (a == QLatin1String("--tab") && i + 1 < args.size()
                   && crumbsgui::tabNames().contains(args.at(i + 1))) {
            tab = args.at(++i);
        } else {
            QTextStream(stderr) << Usage;
            return 2;
        }
    }

    QGuiApplication gui(argc, argv);
    // The mouse wheel only scrolls: it never changes a drop-down box or number box the pointer
    // is over (uQ's uq-wheel kit).
    uqwheel::guardQuick();
    QGuiApplication::setApplicationName(QStringLiteral("crumbs-gui"));
    QGuiApplication::setApplicationDisplayName(QStringLiteral("crumBS"));
    QGuiApplication::setApplicationVersion(QStringLiteral(CRUMBS_GUI_VERSION));
    QGuiApplication::setDesktopFileName(QStringLiteral("io.github.asafelobotomy.crumbs"));
    QGuiApplication::setWindowIcon(QIcon::fromTheme(QStringLiteral("io.github.asafelobotomy.crumbs"),
                                                    QIcon(QStringLiteral(":/qt/qml/Crumbs/icons/crumbs.svg"))));
    // Card and row icons come from the desktop's icon theme; a session that names none (or only
    // the empty default) still finds Breeze's where it is installed.
    if (QIcon::themeName().isEmpty() || QIcon::themeName() == QLatin1String("hicolor"))
        QIcon::setThemeName(QStringLiteral("breeze"));
    // The window's own controls style (gui/style), over Basic for what it doesn't draw.
    if (qEnvironmentVariableIsEmpty("QT_QUICK_CONTROLS_STYLE")) {
        QQuickStyle::setStyle(QStringLiteral("CrumbsStyle"));
        QQuickStyle::setFallbackStyle(QStringLiteral("Basic"));
    }

    crumbsgui::InstanceServer server;
    if (!newWindow) {
        if (crumbsgui::raiseRunning(tab))
            return 0;
        server.listen();
    }

    crumbsgui::Host host;
    host.setStartTab(tab);
    // Every label takes the app's font, so uQ's font and size are set here (and followed), not
    // on each label: a label that sets its own pixel size would then have two sizes.
    const auto applyFont = [&host] {
        const QVariantMap tokens = host.theme()->tokens();
        QFont font = QGuiApplication::font();
        const QString family = tokens.value(QStringLiteral("fontUi")).toString();
        const qreal size = tokens.value(QStringLiteral("fontSize")).toReal();
        if (!family.isEmpty())
            font.setFamily(family);
        if (size > 0)
            font.setPointSizeF(size);
        QGuiApplication::setFont(font);
    };
    applyFont();
    QObject::connect(host.theme(), &uqtheme::Watcher::tokensChanged, &gui, applyFont);
    QObject::connect(&server, &crumbsgui::InstanceServer::raiseRequested, &host, &crumbsgui::Host::raiseRequested);

    QQmlApplicationEngine engine;
    engine.addImageProvider(QStringLiteral("themeicon"), new crumbsgui::IconProvider);
    qmlRegisterSingletonInstance("Crumbs.Host", 1, 0, "Host", &host);
    qmlRegisterUncreatableType<uqtheme::Watcher>("Crumbs.Host", 1, 0, "ThemeWatcher", QStringLiteral("from Host"));
    qmlRegisterUncreatableType<crumbsgui::Runner>("Crumbs.Host", 1, 0, "Runner", QStringLiteral("from Host"));
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &gui,
                     [] { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.loadFromModule("Crumbs", "Main");
    if (engine.rootObjects().isEmpty())
        return 1;
    return QGuiApplication::exec();
}
