pragma Singleton
import QtQuick

QtObject {
    // Modular desktop type scale (OS-scalable point sizes, max 3 active sizes per screen).
    readonly property real heading: 14.0
    readonly property real body: 11.0
    readonly property real caption: 9.5
}
