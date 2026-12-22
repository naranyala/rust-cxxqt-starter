import QtQuick
import QtQuick.Layouts

Item {
    id: accordion
    implicitWidth: column.implicitWidth
    implicitHeight: column.implicitHeight

    property bool exclusive: true
    default property alias sections: column.data

    function closeOthers(section) {
        if (!exclusive) {
            return;
        }
        for (let i = 0; i < column.children.length; ++i) {
            const child = column.children[i];
            if (child !== section && child.expanded !== undefined) {
                child.expanded = false;
            }
        }
    }

    ColumnLayout {
        id: column
        anchors.fill: parent
        spacing: 6
    }
}
