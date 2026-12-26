// One window: a second launch hands its `--tab` to the first over a local socket and exits.
#pragma once

#include <QLocalServer>
#include <QObject>
#include <QString>

namespace crumbsgui {

/// $CRUMBS_GUI_SOCKET (tests), else crumbs-gui.sock in the runtime folder.
QString socketPath();

/// True when a running window took the request.
bool raiseRunning(const QString &tab);

class InstanceServer : public QObject {
    Q_OBJECT

public:
    explicit InstanceServer(QObject *parent = nullptr);
    bool listen();

signals:
    void raiseRequested(const QString &tab);

private:
    QLocalServer m_server;
};

} // namespace crumbsgui
