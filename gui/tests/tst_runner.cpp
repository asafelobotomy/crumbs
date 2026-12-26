// The runner: a command's exit code and output come back later, stdin is closed, a deadline
// stops the command and what it started, and too much output stops it.
#include "runner.h"

#include <QElapsedTimer>
#include <QSignalSpy>
#include <QTest>

using crumbsgui::Runner;

class TestRunner : public QObject {
    Q_OBJECT

private:
    static QVariantList run(Runner &r, const QStringList &argv, int timeout = 5000)
    {
        QSignalSpy spy(&r, &Runner::finished);
        const int token = r.start(argv, timeout);
        // Never during the call.
        if (spy.count() != 0)
            return {};
        if (!spy.wait(8000))
            return {};
        QVariantList got = spy.takeFirst();
        if (got.at(0).toInt() != token)
            return {};
        return got;
    }

private slots:
    void exitCodeAndOutput()
    {
        Runner r;
        const auto got = run(r, {"/bin/sh", "-c", "echo out; echo err >&2; exit 3"});
        QCOMPARE(got.size(), 5);
        QCOMPARE(got.at(1).toInt(), 3);
        QCOMPARE(got.at(2).toString(), QStringLiteral("out\n"));
        QCOMPARE(got.at(3).toString(), QStringLiteral("err\n"));
        QCOMPARE(got.at(4).toString(), QString());
        QCOMPARE(r.running(), 0);
    }

    void argumentsAreNotAShell()
    {
        Runner r;
        const auto got = run(r, {"/bin/echo", "$(id); `id`", "a b"});
        QCOMPARE(got.at(2).toString(), QStringLiteral("$(id); `id` a b\n"));
    }

    void stdinIsClosed()
    {
        Runner r;
        const auto got = run(r, {"/bin/sh", "-c", "read line; echo \"got:$line\""});
        QCOMPARE(got.at(2).toString(), QStringLiteral("got:\n"));
    }

    void missingProgram()
    {
        Runner r;
        const auto got = run(r, {"/nonexistent/crumbs", "scan"});
        QCOMPARE(got.size(), 5);
        QVERIFY(got.at(4).toString().contains("couldn't be started"));
    }

    void deadlineStopsTheGroup()
    {
        Runner r;
        QElapsedTimer t;
        t.start();
        // The child sleeps in the background too: the whole group goes.
        const auto got = run(r, {"/bin/sh", "-c", "sleep 30 & sleep 30"}, 300);
        QCOMPARE(got.size(), 5);
        QVERIFY(got.at(4).toString().contains("took too long"));
        QVERIFY(t.elapsed() < 5000);
    }

    void tooMuchOutput()
    {
        Runner r;
        const auto got = run(r, {"/bin/sh", "-c", "head -c 6000000 /dev/zero | tr '\\0' x; sleep 30"});
        QCOMPARE(got.size(), 5);
        QVERIFY(got.at(4).toString().contains("4 MiB"));
    }

    void twoAtOnce()
    {
        Runner r;
        QSignalSpy spy(&r, &Runner::finished);
        const int a = r.start({"/bin/sh", "-c", "sleep 0.3; echo a"}, 5000);
        const int b = r.start({"/bin/echo", "b"}, 5000);
        QVERIFY(a != b);
        QCOMPARE(r.running(), 2);
        QTRY_COMPARE(spy.count(), 2);
        QCOMPARE(spy.at(0).at(0).toInt(), b);
        QCOMPARE(spy.at(1).at(2).toString(), QStringLiteral("a\n"));
    }
};

QTEST_GUILESS_MAIN(TestRunner)
#include "tst_runner.moc"
