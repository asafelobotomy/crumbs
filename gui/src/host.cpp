#include "host.h"

#include <QCoreApplication>
#include <QDir>
#include <QFile>
#include <QFileInfo>

namespace crumbsgui {

QStringList tabNames()
{
    return {QStringLiteral("dashboard"), QStringLiteral("wizard"), QStringLiteral("clean"), QStringLiteral("system"),
            QStringLiteral("big"), QStringLiteral("folders"), QStringLiteral("duplicates"),
            QStringLiteral("apps"), QStringLiteral("leftovers"), QStringLiteral("history"),
            QStringLiteral("preferences")};
}

static QString findProgram()
{
    const QString named = qEnvironmentVariable("CRUMBS_GUI_CRUMBS");
    if (!named.isEmpty() && QDir::isAbsolutePath(named))
        return named;
    const QString beside = QCoreApplication::applicationDirPath() + QStringLiteral("/crumbs");
    if (QFileInfo(beside).isExecutable())
        return beside;
    return QStringLiteral("/usr/bin/crumbs");
}

Host::Host(QObject *parent) : QObject(parent), m_theme(tokensPath()), m_program(findProgram())
{
    m_settle.setSingleShot(true);
    m_settle.setInterval(300);
    connect(&m_settle, &QTimer::timeout, this, [this] {
        rewatch();
        emit filesChanged();
    });
    connect(&m_watcher, &QFileSystemWatcher::fileChanged, &m_settle, qOverload<>(&QTimer::start));
    connect(&m_watcher, &QFileSystemWatcher::directoryChanged, &m_settle, qOverload<>(&QTimer::start));
}

QString Host::version() const { return QStringLiteral(CRUMBS_GUI_VERSION); }

bool Host::programFound() const { return QFileInfo(m_program).isExecutable(); }

QString Host::home() const { return QDir::homePath(); }

QString Host::commandTable() const
{
    QFile f(QStringLiteral(":/crumbs/page/page.toml"));
    return f.open(QIODevice::ReadOnly) ? QString::fromUtf8(f.readAll()) : QString();
}

QString Host::ownCommands() const
{
    QFile f(QStringLiteral(":/crumbs/wizard.toml"));
    return f.open(QIODevice::ReadOnly) ? QString::fromUtf8(f.readAll()) : QString();
}

void Host::follow(const QString &path)
{
    QString p = path;
    if (p.startsWith(QLatin1String("~/")))
        p = QDir::homePath() + p.mid(1);
    if (!QDir::isAbsolutePath(p) || m_followed.contains(p))
        return;
    m_followed.append(p);
    rewatch();
}

// A save that writes a new file and renames it over the old one drops the watch on the file, and
// a file that doesn't exist yet can't be watched: the folder is followed too, or the nearest one
// above it that exists.
void Host::rewatch()
{
    QStringList want;
    for (const QString &p : std::as_const(m_followed)) {
        if (QFileInfo::exists(p))
            want.append(p);
        QDir dir = QFileInfo(p).dir();
        while (!dir.exists() && dir.cdUp()) {}
        if (dir.exists())
            want.append(dir.absolutePath());
    }
    want.removeDuplicates();
    const QStringList have = m_watcher.files() + m_watcher.directories();
    for (const QString &p : have)
        if (!want.contains(p))
            m_watcher.removePath(p);
    for (const QString &p : std::as_const(want))
        if (!have.contains(p))
            m_watcher.addPath(p);
}

} // namespace crumbsgui
