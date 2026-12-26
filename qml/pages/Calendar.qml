import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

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
            color: AppTheme.text
        }

        Label {
            text: qsTr("Browse months and select a day.")
            color: AppTheme.textSecondary
        }

        Label {
            text: page.calendarModel.selectedDate.length > 0
                  ? qsTr("Selected date: %1").arg(page.calendarModel.selectedDate)
                  : qsTr("Selected date")
            font.pixelSize: 24
            font.weight: Font.DemiBold
            color: AppTheme.accentHover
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
                color: AppTheme.text
            }
            Button {
                text: "›"
                onClicked: page.changeMonth(1)
            }
        }

        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true

            Rectangle {
                anchors.fill: parent
                radius: 8
                color: AppTheme.surface
                border.color: AppTheme.border
            }

            MonthGrid {
                id: monthGrid
                anchors.fill: parent
                anchors.margins: 6
                month: page.viewMonth
                year: page.viewYear
                locale: Qt.locale()
                delegate: Rectangle {
                    required property var model
                    implicitWidth: 40
                    implicitHeight: 34
                    radius: 5
                    color: page.isSelected(model.date)
                           ? AppTheme.accent
                           : (model.month === page.viewMonth ? "transparent" : AppTheme.mutedDay)

                    Text {
                        anchors.centerIn: parent
                        text: model.day
                        color: page.isSelected(model.date)
                               ? AppTheme.textOnAccent
                               : (model.month === page.viewMonth ? AppTheme.text : AppTheme.textMuted)
                    }

                    MouseArea {
                        anchors.fill: parent
                        onClicked: page.selectDate(model.date)
                    }
                }
            }
        }
    }
}
