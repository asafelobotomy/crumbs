#include "instance.h"

#include "host.h"

#include <QFile>
#include <QLocalSocket>
#include <QStandardPaths>

namespace crumbsgui {

QString socketPath()
{
    const QString named = qEnvironmentVariable("CRUMBS_GUI_SOCKET");
    if (!named.isEmpty())
        return named;
    QString dir = QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation);
    if (dir.isEmpty())
        dir = QStandardPaths::writableLocation(QStandardPaths::TempLocation);
    return dir + QStringLiteral("/crumbs-gui.sock");
}

bool raiseRunning(const QString &tab)
{
    QLocalSocket socket;
    socket.connectToServer(socketPath());
    if (!socket.waitForConnected(500))
        return false;
    socket.write(QByteArrayLiteral("show ") + tab.toUtf8() + '\n');
    socket.waitForBytesWritten(500);
    // The window answers once it has the line, so a stale socket nobody reads doesn't count.
    const bool taken = socket.waitForReadyRead(1500) && socket.readAll().startsWith("ok");
    socket.disconnectFromServer();
    return taken;
}

InstanceServer::InstanceServer(QObject *parent) : QObject(parent)
{
    m_server.setSocketOptions(QLocalServer::UserAccessOption);
    connect(&m_server, &QLocalServer::newConnection, this, [this] {
        while (QLocalSocket *c = m_server.nextPendingConnection()) {
            connect(c, &QLocalSocket::disconnected, c, &QObject::deleteLater);
            connect(c, &QLocalSocket::readyRead, this, [this, c] {
                if (!c->canReadLine())
                    return;
                const QByteArray line = c->readLine(256).trimmed();
                if (!line.startsWith("show"))
                    return;
                // Only a tab the window has: anything else just brings it to the front.
                const QString tab = QString::fromUtf8(line.mid(5));
                c->write("ok\n");
                c->flush();
                emit raiseRequested(tabNames().contains(tab) ? tab : QString());
            });
        }
    });
}

bool InstanceServer::listen()
{
    const QString path = socketPath();
    if (m_server.listen(path))
        return true;
    // Left by a window that crashed: nobody answered raiseRunning, so it is free to take.
    QFile::remove(path);
    return m_server.listen(path);
}

} // namespace crumbsgui
