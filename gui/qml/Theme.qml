pragma Singleton
import QtQuick
import Crumbs.Host

// Every colour, radius, font size and speed the window uses: uQ's shared theme base
// (UqThemeBase.qml, vendored unchanged from uQ's native/uq-consts). On uQ it follows uQ's theme
// and Reduce motion live; elsewhere it is uQ's Graphite palette.
UqThemeBase {
    tokens: Host.theme.tokens

    readonly property int pad: Math.round(bodySize * 1.6)
    readonly property int padSmall: Math.round(bodySize * 0.8)
    readonly property int iconSize: Math.round(bodySize * 1.8)
    readonly property real titleSize: Math.round(bodySize * 1.9)
    /// A quiet line around a card or a control.
    readonly property color line: Qt.alpha(text, dark ? 0.10 : 0.14)
    readonly property color hover: Qt.alpha(text, dark ? 0.06 : 0.07)
    /// The same colours as the Settings page gets them (`ctx.theme.colors`).
    readonly property var colors: ({
            bg: String(bg),
            surface: String(surface),
            text: String(text),
            text_muted: String(textMuted),
            accent: String(accent),
            accent_text: String(accentText),
            error: String(error),
            warning: String(warning),
            success: String(success)
        })
}
