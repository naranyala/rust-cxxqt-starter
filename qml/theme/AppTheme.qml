pragma Singleton
import QtQuick

// Blend-matched dark palette for the whole workspace.
//
// Every view and custom control reads its colors from here, and each
// ApplicationWindow copies the same values into its Basic-style `palette`,
// so Qt Quick Controls (buttons, text fields, checkboxes, dialogs, list
// delegates) pick up the identical tones.
QtObject {
    // Surfaces: a deep slate-navy base with two slightly raised layers.
    readonly property color window: "#0b1220"
    readonly property color surface: "#141d2d"
    readonly property color surfaceAlt: "#1a2436"
    readonly property color surfaceHover: "#223049"
    readonly property color border: "#263349"

    // Text ramp, matched to the surfaces above.
    readonly property color text: "#e6edf7"
    readonly property color textSecondary: "#a3b4ca"
    readonly property color textMuted: "#6f8199"

    // Accent: a single blue used for actions, selection, and highlights.
    readonly property color accent: "#4f8cff"
    readonly property color accentHover: "#79a7ff"
    readonly property color accentSoft: "#1b3358"
    readonly property color textOnAccent: "#ffffff"

    // Semantic tones.
    readonly property color danger: "#ff8080"
    readonly property color success: "#7ee787"
    readonly property color mutedDay: "#182236"
}
