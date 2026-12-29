// What the window's QML gets from C++: uQ's theme, the crumbs program to run, the page's command
// table, files to follow, and a request from a second launch to come to the front.
#pragma once

#include "runner.h"
#include "uqtheme.h"

#include <QFileSystemWatcher>
#include <QObject>
#include <QString>
#include <QStringList>
#include <QTimer>

namespace crumbsgui {

/// $CRUMBS_GUI_UQ_TOKENS, else uQ's tokens.json. Without uQ the window uses uQ's Graphite palette.
inline QString tokensPath() { return uqtheme::tokensPath("CRUMBS_GUI_UQ_TOKENS"); }

/// The tabs `--tab` and a second launch may name.
QStringList tabNames();

class Host : public QObject {
    Q_OBJECT
    Q_PROPERTY(uqtheme::Watcher *theme READ theme CONSTANT)
    Q_PROPERTY(crumbsgui::Runner *runner READ runner CONSTANT)
    Q_PROPERTY(QString version READ version CONSTANT)
    Q_PROPERTY(QString program READ program CONSTANT)
    Q_PROPERTY(bool programFound READ programFound CONSTANT)
    Q_PROPERTY(QString home READ home CONSTANT)
    Q_PROPERTY(QString startTab READ startTab CONSTANT)

public:
    explicit Host(QObject *parent = nullptr);

    uqtheme::Watcher *theme() { return &m_theme; }
    Runner *runner() { return &m_runner; }
    QString version() const;
    /// The crumbs program: $CRUMBS_GUI_CRUMBS (tests, a build tree), else the one beside this
    /// program, else /usr/bin/crumbs.
    QString program() const { return m_program; }
    bool programFound() const;
    QString home() const;
    QString startTab() const { return m_startTab; }
    void setStartTab(const QString &tab) { m_startTab = tab; }

    /// page.toml, the one list of commands the window may run (the Settings page's own).
    Q_INVOKABLE QString commandTable() const;
    /// The guided cleanup's own commands (gui/wizard.toml), in page.toml's form.
    Q_INVOKABLE QString ownCommands() const;
    /// Follows a file (`~/` is the home folder): `filesChanged` when it, or its folder, changes.
    Q_INVOKABLE void follow(const QString &path);

signals:
    void filesChanged();
    /// A second launch: come to the front, and open `tab` when it names one.
    void raiseRequested(const QString &tab);

private:
    void rewatch();

    uqtheme::Watcher m_theme;
    Runner m_runner;
    QString m_program;
    QString m_startTab;
    QStringList m_followed;
    QFileSystemWatcher m_watcher;
    QTimer m_settle;
};

} // namespace crumbsgui
