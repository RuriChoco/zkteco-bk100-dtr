pragma Singleton
import QtQuick

QtObject {
    property bool dark: false
    property bool reducedMotion: false
    property string monoFamily: "monospace"

    // Minimal WCAG 2.2 AA semantic banner roles where QPalette has no built-in role.
    readonly property color errorBg: dark ? "#450A0A" : "#FEF2F2"
    readonly property color errorFg: dark ? "#FCA5A5" : "#991B1B"

    readonly property color warningBg: dark ? "#451A03" : "#FFFBEB"
    readonly property color warningFg: dark ? "#FCD34D" : "#92400E"

    readonly property color readyBg: dark ? "#052E16" : "#F0FDF4"
    readonly property color readyFg: dark ? "#86EFAC" : "#166534"
}
