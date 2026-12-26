// Runs the crumbs command line for the window, one process per call, the way uQ Settings runs a
// page's commands: no shell, stdin closed, its own process group, a deadline and a cap on what it
// may print. The window never does anything to a file itself.
#pragma once

#include <QHash>
#include <QObject>
#include <QProcess>
#include <QStringList>

namespace crumbsgui {

class Runner : public QObject {
    Q_OBJECT

public:
    /// The most a command may print before it is stopped (as in uQ Settings).
    static constexpr qint64 OutputCap = 4 * 1024 * 1024;
    static constexpr qint64 ErrorCap = 64 * 1024;

    explicit Runner(QObject *parent = nullptr);
    ~Runner() override;

    /// Starts `argv` and returns its token; `finished` follows, never during this call.
    Q_INVOKABLE int start(const QStringList &argv, int timeoutMs);
    /// How many commands are running.
    Q_INVOKABLE int running() const { return m_jobs.size(); }

signals:
    /// `failure` is "" when the program ran and exited by itself with `code`; otherwise why it
    /// has no exit code (couldn't start, timed out, printed too much, was killed).
    void finished(int token, int code, const QString &out, const QString &err, const QString &failure);

private:
    struct Job {
        QProcess *process = nullptr;
        QByteArray out;
        QByteArray err;
        QString failure;
    };
    void stop(int token, const QString &why);
    void end(int token, int code);

    QHash<int, Job> m_jobs;
    int m_next = 0;
};

} // namespace crumbsgui
