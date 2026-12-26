#include "runner.h"

#include <QTimer>

#include <csignal>
#include <unistd.h>

namespace crumbsgui {

Runner::Runner(QObject *parent) : QObject(parent) {}

Runner::~Runner()
{
    // The window is closing: nothing it started is left behind. A cleanup that is half done
    // stops between two files, as it would on Ctrl+C in a terminal.
    for (auto it = m_jobs.begin(); it != m_jobs.end(); ++it) {
        QProcess *p = it->process;
        p->disconnect(this);
        if (p->state() != QProcess::NotRunning && p->processId() > 0)
            ::kill(-static_cast<pid_t>(p->processId()), SIGTERM);
        p->waitForFinished(2000);
    }
}

int Runner::start(const QStringList &argv, int timeoutMs)
{
    const int token = ++m_next;
    auto *p = new QProcess(this);
    Job job;
    job.process = p;
    m_jobs.insert(token, job);

    if (argv.isEmpty()) {
        QTimer::singleShot(0, this, [this, token] { stop(token, QStringLiteral("no command")); });
        return token;
    }
    p->setProgram(argv.first());
    p->setArguments(argv.mid(1));
    p->setStandardInputFile(QProcess::nullDevice());
    // Its own process group, so a deadline stops what it started too.
    p->setChildProcessModifier([] { ::setpgid(0, 0); });

    connect(p, &QProcess::readyReadStandardOutput, this, [this, token, p] {
        auto it = m_jobs.find(token);
        if (it == m_jobs.end())
            return;
        it->out += p->readAllStandardOutput();
        if (it->out.size() > OutputCap)
            stop(token, QStringLiteral("it printed more than 4 MiB"));
    });
    connect(p, &QProcess::readyReadStandardError, this, [this, token, p] {
        auto it = m_jobs.find(token);
        if (it == m_jobs.end())
            return;
        it->err += p->readAllStandardError();
        if (it->err.size() > ErrorCap)
            it->err.truncate(ErrorCap);
    });
    connect(p, &QProcess::errorOccurred, this, [this, token](QProcess::ProcessError e) {
        if (e == QProcess::FailedToStart)
            stop(token, QStringLiteral("it couldn't be started"));
    });
    connect(p, &QProcess::finished, this, [this, token](int code, QProcess::ExitStatus status) {
        auto it = m_jobs.find(token);
        if (it == m_jobs.end())
            return;
        if (status != QProcess::NormalExit && it->failure.isEmpty())
            it->failure = QStringLiteral("it was stopped");
        end(token, code);
    });
    if (timeoutMs > 0)
        QTimer::singleShot(timeoutMs, p, [this, token] { stop(token, QStringLiteral("it took too long")); });
    p->start();
    return token;
}

void Runner::stop(int token, const QString &why)
{
    auto it = m_jobs.find(token);
    if (it == m_jobs.end() || !it->failure.isEmpty())
        return;
    it->failure = why;
    QProcess *p = it->process;
    if (p->state() == QProcess::NotRunning) {
        end(token, -1);
        return;
    }
    const auto pid = static_cast<pid_t>(p->processId());
    if (pid > 0)
        ::kill(-pid, SIGTERM);
    QTimer::singleShot(2000, p, [p, pid] {
        if (p->state() != QProcess::NotRunning && pid > 0)
            ::kill(-pid, SIGKILL);
    });
}

void Runner::end(int token, int code)
{
    const Job job = m_jobs.take(token);
    if (!job.process)
        return;
    job.process->deleteLater();
    emit finished(token, code, QString::fromUtf8(job.out), QString::fromUtf8(job.err), job.failure);
}

} // namespace crumbsgui
