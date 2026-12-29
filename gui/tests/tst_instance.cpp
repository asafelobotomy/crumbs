// One window: a second launch reaches the first, hands over only a tab the window has, and a
// socket nobody answers on doesn't count as a running window.
#include "host.h"
#include "instance.h"

#include <QLocalServer>
#include <QSignalSpy>
#include <QTemporaryDir>
#include <QTest>
#include <QThread>

class TestInstance : public QObject {
    Q_OBJECT

private:
    QTemporaryDir m_dir;

    static bool raiseFromThread(const QString &tab)
    {
        bool ok = false;
        QThread *t = QThread::create([&ok, tab] { ok = crumbsgui::raiseRunning(tab); });
        t->start();
        while (!t->isFinished())
            QCoreApplication::processEvents(QEventLoop::AllEvents, 20);
        delete t;
        return ok;
    }

private slots:
    void init() { qputenv("CRUMBS_GUI_SOCKET", (m_dir.path() + "/gui.sock").toUtf8()); }

    void nobodyThere() { QVERIFY(!crumbsgui::raiseRunning(QString())); }

    void handsOverATab()
    {
        crumbsgui::InstanceServer server;
        QVERIFY(server.listen());
        QSignalSpy spy(&server, &crumbsgui::InstanceServer::raiseRequested);
        QVERIFY(raiseFromThread(QStringLiteral("big")));
        QCOMPARE(spy.count(), 1);
        QCOMPARE(spy.at(0).at(0).toString(), QStringLiteral("big"));
    }

    void anUnknownTabOnlyRaises()
    {
        crumbsgui::InstanceServer server;
        QVERIFY(server.listen());
        QSignalSpy spy(&server, &crumbsgui::InstanceServer::raiseRequested);
        QVERIFY(raiseFromThread(QStringLiteral("../../etc")));
        QCOMPARE(spy.at(0).at(0).toString(), QString());
    }

    void aSilentSocketIsNotAWindow()
    {
        QLocalServer silent;
        QVERIFY(silent.listen(crumbsgui::socketPath()));
        QVERIFY(!raiseFromThread(QString()));
        silent.close();
        // And the next window takes the place of a socket left behind.
        crumbsgui::InstanceServer server;
        QVERIFY(server.listen());
    }

    void tabNamesMatchTheUsage()
    {
        QCOMPARE(crumbsgui::tabNames().size(), 11);
        QVERIFY(crumbsgui::tabNames().contains(QStringLiteral("wizard")));
        QVERIFY(crumbsgui::tabNames().contains(QStringLiteral("preferences")));
    }
};

QTEST_GUILESS_MAIN(TestInstance)
#include "tst_instance.moc"
