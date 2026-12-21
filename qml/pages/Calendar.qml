import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.monograph.workspace 1.0

Item {
    id: page
    signal back()
    required property CalendarModel calendarModel

    property int viewYear: new Date().getFullYear()
    property int viewMonth: new Date().getMonth()

    function pad(value) {
        return value < 10 ? "0" + value : "" + value;
    }

    function isoDate(date) {
        return date.getFullYear() + "-" + pad(date.getMonth() + 1) + "-" + pad(date.getDate());
    }

    function parseIso(value) {
        const parts = value ? value.split("-") : [];
        if (parts.length !== 3) {
            return null;
        }
        const date = new Date(Number(parts[0]), Number(parts[1]) - 1, Number(parts[2]));
        return isNaN(date.getTime()) ? null : date;
    }

    function syncView() {
        const selected = parseIso(calendarModel.selectedDate);
        if (selected !== null) {
            viewYear = selected.getFullYear();
            viewMonth = selected.getMonth();
        }
    }

    function changeMonth(delta) {
        const target = new Date(viewYear, viewMonth + delta, 1);
        viewYear = target.getFullYear();
        viewMonth = target.getMonth();
    }

    function monthTitle() {
        return new Date(viewYear, viewMonth, 1).toLocaleString(Qt.locale(), "MMMM yyyy");
    }

    function isSelected(date) {
        return calendarModel.selectedDate === isoDate(date);
    }

    function selectDate(date) {
        calendarModel.setSelectedDate(isoDate(date));
    }

    Component.onCompleted: {
        if (calendarModel.selectedDate.length === 0) {
            calendarModel.setSelectedDate(isoDate(new Date()));
        }
        syncView();
    }

    Connections {
        target: calendarModel
        function onSelectedDateChanged() {
            page.syncView();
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
            text: qsTr("Monthly Calendar")
            font.pixelSize: 26
            font.weight: Font.DemiBold
            color: "#172554"
        }

        Label {
            text: qsTr("Browse months and select a day.")
            color: "#52647d"
        }

        Label {
            text: page.calendarModel.selectedDate.length > 0
                  ? qsTr("Selected date: %1").arg(page.calendarModel.selectedDate)
                  : qsTr("Selected date")
            font.pixelSize: 24
            font.weight: Font.DemiBold
            color: "#1d4ed8"
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            Button {
                text: "‹"
                onClicked: page.changeMonth(-1)
            }
            Label {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                text: page.monthTitle()
                font.weight: Font.DemiBold
                color: "#172554"
            }
            Button {
                text: "›"
                onClicked: page.changeMonth(1)
            }
        }

        MonthGrid {
            id: monthGrid
            Layout.fillWidth: true
            Layout.fillHeight: true
            month: page.viewMonth
            year: page.viewYear
            locale: Qt.locale()
            delegate: Rectangle {
                required property var model
                implicitWidth: 40
                implicitHeight: 34
                radius: 4
                color: page.isSelected(model.date)
                       ? "#2563eb"
                       : (model.month === page.viewMonth ? "transparent" : "#e8edf5")

                Text {
                    anchors.centerIn: parent
                    text: model.day
                    color: page.isSelected(model.date)
                           ? "white"
                           : (model.month === page.viewMonth ? "#1e293b" : "#94a3b8")
                }

                MouseArea {
                    anchors.fill: parent
                    onClicked: page.selectDate(model.date)
                }
            }
        }
    }
}
