import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

Rectangle {
    id: section
    property string title
    property bool expanded: false
    default property alias content: body.data

    implicitHeight: layout.implicitHeight + 16
    Layout.fillWidth: true
    radius: 6
    color: AppTheme.surface
    border.color: AppTheme.border

    onExpandedChanged: {
        if (expanded) {
            const accordion = section.parent ? section.parent.parent : null;
            if (accordion && typeof accordion.closeOthers === "function") {
                accordion.closeOthers(section);
            }
        }
    }

    ColumnLayout {
        id: layout
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.margins: 10
        spacing: 8

        Button {
            Layout.fillWidth: true
            text: (section.expanded ? "▾ " : "▸ ") + section.title
            onClicked: section.expanded = !section.expanded
        }

        ColumnLayout {
            id: body
            Layout.fillWidth: true
            visible: section.expanded
            spacing: 8
        }
    }
}
