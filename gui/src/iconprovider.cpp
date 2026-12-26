#include "iconprovider.h"

#include <QIcon>
#include <QRegularExpression>

namespace crumbsgui {

static bool plain(const QString &name)
{
    static const QRegularExpression ok(QStringLiteral("^[A-Za-z0-9_+-][A-Za-z0-9._+-]{0,127}$"));
    return ok.match(name).hasMatch();
}

bool IconProvider::has(const QString &name)
{
    return plain(name) && QIcon::hasThemeIcon(name);
}

QPixmap IconProvider::requestPixmap(const QString &id, QSize *size, const QSize &requested)
{
    const int side = qBound(16, qMax(requested.width(), requested.height()), 256);
    QPixmap pix;
    if (plain(id))
        pix = QIcon::fromTheme(id).pixmap(side, side);
    if (pix.isNull()) {
        pix = QPixmap(1, 1);
        pix.fill(Qt::transparent);
    }
    if (size)
        *size = pix.size();
    return pix;
}

} // namespace crumbsgui
