import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

Item {
    id: page
    signal back()
    required property ReactiveApiDemoModel demoModel

    property string measurementResult: qsTr("no write yet")

    // Dark-styled text input used by every panel.
    component DarkTextField: TextField {
        id: field
        color: AppTheme.text
        placeholderTextColor: AppTheme.textMuted
        background: Rectangle {
            radius: 6
            color: AppTheme.surfaceAlt
            border.color: field.activeFocus ? AppTheme.accent : AppTheme.border
        }
    }

    // A titled surface for one API demonstration.
    component Panel: Rectangle {
        id: panel
        property string title
        property string hint
        default property alias content: layout.data
        Layout.fillWidth: true
        radius: 8
        color: AppTheme.surface
        border.color: AppTheme.border
        implicitHeight: layout.implicitHeight + 20

        ColumnLayout {
            id: layout
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: 10
            spacing: 6

            Label {
                text: panel.title
                font.pixelSize: 15
                font.weight: Font.DemiBold
                color: AppTheme.text
            }

            Label {
                Layout.fillWidth: true
                text: panel.hint
                wrapMode: Text.WordWrap
                font.pixelSize: 12
                color: AppTheme.textSecondary
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 24
        spacing: 10

        Button {
            Layout.alignment: Qt.AlignLeft
            text: qsTr("← Back to launcher")
            onClicked: page.back()
        }

        Label {
            text: qsTr("Reactive API showcase")
            font.pixelSize: 26
            font.weight: Font.DemiBold
            color: AppTheme.text
        }

        Label {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            text: qsTr("Each panel exercises a different API of the Qt-free Rust reactivity runtime.")
            color: AppTheme.textSecondary
        }

        Flickable {
            id: flick
            Layout.fillWidth: true
            Layout.fillHeight: true
            contentWidth: width
            contentHeight: sections.implicitHeight
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar { }

            ColumnLayout {
                id: sections
                width: flick.width
                spacing: 10

                Panel {
                    title: qsTr("Writable computed  ·  Runtime::writable")
                    hint: qsTr("One derived string writes back into both source signals inside a Runtime::batch.")

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 8

                        DarkTextField {
                            id: firstField
                            Layout.fillWidth: true
                            placeholderText: qsTr("First name")
                            text: page.demoModel.firstName
                            onTextEdited: page.demoModel.setFirst(text)
                        }

                        DarkTextField {
                            id: lastField
                            Layout.fillWidth: true
                            placeholderText: qsTr("Last name")
                            text: page.demoModel.lastName
                            onTextEdited: page.demoModel.setLast(text)
                        }
                    }

                    DarkTextField {
                        Layout.fillWidth: true
                        placeholderText: qsTr("Full name (writable)")
                        text: page.demoModel.fullName
                        onTextEdited: page.demoModel.setFullName(text)
                    }

                    Label {
                        text: qsTr("Derived: %1  ·  Uppercase (map): %2")
                            .arg(page.demoModel.fullName)
                            .arg(page.demoModel.upperName)
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                        font.pixelSize: 12
                        color: AppTheme.accentHover
                    }
                }

                Panel {
                    title: qsTr("Derivations  ·  Signal::map and Runtime::zip")
                    hint: qsTr("Both values are memoized computeds that update only when their sources really change.")

                    Label {
                        text: qsTr("Greeting (zip): %1").arg(page.demoModel.greeting)
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                        color: AppTheme.text
                    }

                    RowLayout {
                        spacing: 8

                        Button {
                            text: qsTr("Set first -> Grace")
                            onClicked: page.demoModel.setFirst("Grace")
                        }

                        Button {
                            text: qsTr("Set last -> Hopper")
                            onClicked: page.demoModel.setLast("Hopper")
                        }
                    }
                }

                Panel {
                    title: qsTr("Transitions  ·  Runtime::watch")
                    hint: qsTr("Skips the initial run, then reports (previous, next) for every real change of the derived value.")

                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                        text: page.demoModel.watchLog.length > 0
                              ? page.demoModel.watchLog
                              : qsTr("(change the name to record transitions)")
                        font.pixelSize: 12
                        color: AppTheme.textSecondary
                    }
                }

                Panel {
                    title: qsTr("Cleanups  ·  Runtime::on_cleanup")
                    hint: qsTr("The cleanup registered by the effect runs before each rerun, so the log grows with every name change.")

                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                        text: page.demoModel.cleanupLog.length > 0
                              ? page.demoModel.cleanupLog
                              : qsTr("(change the name to run cleanups)")
                        font.pixelSize: 12
                        color: AppTheme.textSecondary
                    }
                }

                Panel {
                    title: qsTr("Untracked reads  ·  Runtime::untracked and Signal::peek")
                    hint: qsTr("The tracked observer reacts to both names; the untracked observer reads them without subscribing and never reruns.")

                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                        text: page.demoModel.runsText
                        font.pixelSize: 12
                        color: AppTheme.text
                    }

                    Button {
                        text: qsTr("Toggle last name")
                        onClicked: page.demoModel.setLast(page.demoModel.lastName === "Hopper"
                                                          ? "Lovelace" : "Hopper")
                    }
                }

                Panel {
                    title: qsTr("Custom equality  ·  Runtime::signal_with")
                    hint: qsTr("Writes within 0.01 of the stored value are suppressed, so the counting effect only sees real changes.")

                    RowLayout {
                        spacing: 8

                        Button {
                            text: qsTr("Set 1.005 (within epsilon)")
                            onClicked: page.measurementResult = page.demoModel.setMeasurement(1.005)
                                       ? qsTr("applied") : qsTr("ignored")
                        }

                        Button {
                            text: qsTr("Set 1.5 (outside epsilon)")
                            onClicked: page.measurementResult = page.demoModel.setMeasurement(1.5)
                                       ? qsTr("applied") : qsTr("ignored")
                        }

                        Button {
                            text: qsTr("Reset to 1.0")
                            onClicked: page.measurementResult = page.demoModel.setMeasurement(1.0)
                                       ? qsTr("applied") : qsTr("ignored")
                        }
                    }

                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                        text: qsTr("Stored: %1  ·  %2  ·  last write: %3")
                            .arg(page.demoModel.measurement.toFixed(3))
                            .arg(page.demoModel.epsilonStatus)
                            .arg(page.measurementResult)
                        font.pixelSize: 12
                        color: AppTheme.accentHover
                    }
                }

                Panel {
                    title: qsTr("Pausable effect  ·  Effect::pause and Effect::resume")
                    hint: qsTr("While paused the observer keeps its dependencies but skips reruns; resume does not run it immediately.")

                    RowLayout {
                        spacing: 8

                        Button {
                            text: qsTr("Tick")
                            onClicked: page.demoModel.tick()
                        }

                        Button {
                            text: page.demoModel.paused ? qsTr("Resume effect") : qsTr("Pause effect")
                            onClicked: page.demoModel.togglePause()
                        }
                    }

                    Label {
                        text: qsTr("Tick observer: %1").arg(page.demoModel.pauseStatus)
                        font.pixelSize: 12
                        color: AppTheme.text
                    }
                }

                Panel {
                    title: qsTr("Atomic writes  ·  Runtime::transaction")
                    hint: qsTr("Commit flushes both writes once. Rollback panics on purpose and restores the signals, dropping nodes created inside.")

                    RowLayout {
                        spacing: 8

                        Button {
                            text: qsTr("Commit: Grace Hopper")
                            onClicked: page.demoModel.runTransactionCommit()
                        }

                        Button {
                            text: qsTr("Rollback (panic)")
                            onClicked: page.demoModel.runTransactionRollback()
                        }
                    }

                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: page.demoModel.transactionStatus
                        font.pixelSize: 12
                        color: AppTheme.text
                    }
                }

                Panel {
                    title: qsTr("Introspection  ·  Runtime::describe and named()")
                    hint: qsTr("Live node-by-node view of the graph: kind, dependencies, dependents, and dirty/paused flags.")

                    Rectangle {
                        Layout.fillWidth: true
                        implicitHeight: graphLabel.implicitHeight + 16
                        radius: 6
                        color: AppTheme.surfaceAlt
                        border.color: AppTheme.border

                        Label {
                            id: graphLabel
                            anchors.fill: parent
                            anchors.margins: 8
                            text: page.demoModel.graphText
                            font.family: "monospace"
                            font.pixelSize: 11
                            color: AppTheme.textSecondary
                            wrapMode: Text.Wrap
                        }
                    }
                }

                Item {
                    Layout.preferredHeight: 4
                }
            }
        }
    }
}
