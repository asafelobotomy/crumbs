// `image://themeicon/<name>`: an icon of the desktop's icon theme, by plain name only (a name can
// come from crumbs' answer, so never a path or a URL). An unknown name gives an empty picture.
#pragma once

#include <QQuickImageProvider>

namespace crumbsgui {

class IconProvider : public QQuickImageProvider {
public:
    IconProvider() : QQuickImageProvider(QQuickImageProvider::Pixmap) {}
    QPixmap requestPixmap(const QString &id, QSize *size, const QSize &requested) override;
    /// True when the theme (or its fallbacks) has `name`.
    static bool has(const QString &name);
};

} // namespace crumbsgui
