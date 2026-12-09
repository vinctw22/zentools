pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import ZenTools

ScrollView {
    id: overviewScroll

    required property var viewState
    function timeText(value) {
        return value ? new Date(value).toLocaleTimeString(Qt.locale(), "HH:mm:ss") : "—";
    }
    clip: true
    contentWidth: availableWidth
    ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
    ColumnLayout {
        width: overviewScroll.availableWidth
        spacing: 18
        RowLayout {
            Layout.fillWidth: true
            Layout.topMargin: 26
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 6
                Text {
                    text: overviewScroll.viewState.cpu
                    color: "#e6edf5"
                    font.pixelSize: 22
                    font.weight: Font.DemiBold
                }
                Text {
                    text: overviewScroll.viewState.codename + "  ·  " + overviewScroll.viewState.source
                    color: "#aebccd"
                    font.pixelSize: 14
                }
                Text {
                    text: {
                        var parts = [];
                        if (overviewScroll.viewState.bios) parts.push("BIOS " + overviewScroll.viewState.bios);
                        if (overviewScroll.viewState.agesa) parts.push("AGESA " + overviewScroll.viewState.agesa);
                        return parts.join("  ·  ");
                    }
                    color: "#aebccd"
                    font.pixelSize: 13
                }
                Text {
                    text: {
                        var board = overviewScroll.viewState.boardVendor + " " + overviewScroll.viewState.board;
                        var total = overviewScroll.viewState.memoryCapacityMb;
                        var memory = "";
                        if (total) {
                            var totalGb = (total / 1024).toFixed(0);
                            var modules = overviewScroll.viewState.spd;
                            if (modules && modules.length > 0 && modules[0].capacityMb) {
                                var perGb = (modules[0].capacityMb / 1024).toFixed(0);
                                memory = modules.length + " × " + perGb + " GB DDR5 · " + totalGb + " GB total";
                            } else {
                                memory = totalGb + " GB DDR5";
                            }
                        }
                        return memory ? board + "  ·  " + memory : board;
                    }
                    color: "#b3c1d2"
                    font.pixelSize: 14
                }
            }
            Text {
                text: "Updated " + overviewScroll.timeText(overviewScroll.viewState.timestamp)
                color: "#b3c1d2"
                font.pixelSize: 14
            }
        }
        GridLayout {
            columns: 4
            columnSpacing: 14
            rowSpacing: 14
            Layout.fillWidth: true
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            MetricCard {
                Layout.fillWidth: true
                title: "CPU temperature"
                reading: overviewScroll.viewState.metrics.temperature
                accent: "#d29249"
            }
            MetricCard {
                Layout.fillWidth: true
                title: "Package power"
                reading: overviewScroll.viewState.metrics.power
                accent: "#088674"
            }
            MetricCard {
                Layout.fillWidth: true
                title: "Peak core clock"
                reading: overviewScroll.viewState.metrics.frequency
                accent: "#6484bf"
            }
            MetricCard {
                Layout.fillWidth: true
                title: "CPU utilization"
                reading: overviewScroll.viewState.metrics.usage
                accent: "#8e76b3"
            }
        }
        EmptyState {
            visible: !overviewScroll.viewState.demo && !overviewScroll.viewState.elevated && overviewScroll.viewState.metrics.power.value === null
            Layout.fillWidth: true
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            implicitHeight: 104
            title: "More sensors are available with hardware access"
            description: "CPU clocks and usage work now. Authorize hardware access above to read temperature, package power and memory timings."
        }
        Panel {
            Layout.fillWidth: true
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            implicitHeight: 84
            RowLayout {
                anchors.fill: parent
                anchors.margins: 18
                spacing: 22
                Repeater {
                    model: overviewScroll.viewState.clocks
                    delegate: ColumnLayout {
                        id: dataDelegate1
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: 7
                        Text {
                            text: dataDelegate1.modelData.name
                            color: "#aebccd"
                            font.pixelSize: 14
                        }
                        Text {
                            text: dataDelegate1.modelData.value + (dataDelegate1.modelData.value === "N/A" ? "" : " " + dataDelegate1.modelData.unit)
                            color: "#d6e0ec"
                            font.pixelSize: 20
                            font.weight: Font.DemiBold
                        }
                    }
                }
            }
        }
        Panel {
            id: coresPanel
            property bool collapsed: true
            Layout.fillWidth: true
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            implicitHeight: coresColumn.implicitHeight + 40
            ColumnLayout {
                id: coresColumn
                anchors.fill: parent
                anchors.margins: 20
                spacing: 18
                RowLayout {
                    Layout.fillWidth: true
                    TapHandler {
                        cursorShape: Qt.PointingHandCursor
                        onTapped: coresPanel.collapsed = !coresPanel.collapsed
                    }
                    Text {
                        text: coresPanel.collapsed ? "▸" : "▾"
                        color: "#b3c1d2"
                        font.pixelSize: 16
                    }
                    Text {
                        text: "Per-core telemetry"
                        color: "#e6edf5"
                        font.pixelSize: 20
                        font.weight: Font.DemiBold
                        Layout.fillWidth: true
                    }
                    Text {
                        text: coresPanel.collapsed ? "CLICK TO EXPAND" : "SAMPLED CLOCKS · C0 ACTIVITY WHEN AVAILABLE"
                        color: "#b3c1d2"
                        font.pixelSize: 11
                        font.letterSpacing: 1
                    }
                }
                GridLayout {
                    visible: !coresPanel.collapsed
                    Layout.fillWidth: true
                    columns: 4
                    columnSpacing: 10
                    rowSpacing: 10
                    Repeater {
                        model: overviewScroll.viewState.cores
                        delegate: Rectangle {
                            id: coreTile
                            required property var modelData
                            Layout.fillWidth: true
                            implicitHeight: 79
                            radius: 8
                            color: "#1b2330"
                            border.color: "#2a3442"
                            ColumnLayout {
                                anchors.fill: parent
                                anchors.margins: 12
                                spacing: 7
                                RowLayout {
                                    Layout.fillWidth: true
                                    Text {
                                        text: "C" + coreTile.modelData.id.toString().padStart(2, "0")
                                        color: "#aebccd"
                                        font.pixelSize: 14
                                        Layout.fillWidth: true
                                    }
                                    Text {
                                        text: coreTile.modelData.clock + (coreTile.modelData.clock === "N/A" ? "" : " MHz")
                                        color: "#d6e0ec"
                                        font.pixelSize: 17
                                        font.weight: Font.DemiBold
                                    }
                                }
                                Text {
                                    text: coreTile.modelData.temperature + " °C   /   " + coreTile.modelData.power + " W"
                                    color: "#b3c1d2"
                                    font.pixelSize: 13
                                }
                                Rectangle {
                                    Layout.fillWidth: true
                                    implicitHeight: 3
                                    radius: 2
                                    color: "#e6ebf1"
                                    Rectangle {
                                        height: parent.height
                                        width: coreTile.modelData.activity === null ? 0 : parent.width * Math.min(1, Math.max(0, coreTile.modelData.activity / 100))
                                        radius: 2
                                        color: "#65bea7"
                                    }
                                }
                            }
                        }
                    }
                }
                Text {
                    visible: overviewScroll.viewState.cores.length === 0
                    text: "Per-core readings are not available on this system."
                    color: "#aebccd"
                    font.pixelSize: 17
                }
            }
        }
        Panel {
            Layout.fillWidth: true
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            implicitHeight: 106
            RowLayout {
                anchors.fill: parent
                anchors.margins: 20
                spacing: 30
                Repeater {
                    model: overviewScroll.viewState.limits
                    delegate: ColumnLayout {
                        id: dataDelegate3
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: 9
                        RowLayout {
                            Text {
                                text: dataDelegate3.modelData.name
                                color: "#b3c1d2"
                                font.pixelSize: 15
                                Layout.fillWidth: true
                            }
                            Text {
                                text: dataDelegate3.modelData.value + " / " + dataDelegate3.modelData.limit + " " + dataDelegate3.modelData.unit
                                color: "#aebccd"
                                font.pixelSize: 15
                            }
                        }
                        Rectangle {
                            Layout.fillWidth: true
                            implicitHeight: 4
                            radius: 2
                            color: "#202a38"
                            Rectangle {
                                height: 4
                                width: Number.isFinite(Number(dataDelegate3.modelData.value)) && Number(dataDelegate3.modelData.limit) > 0 ? parent.width * Math.min(1, Math.max(0, Number(dataDelegate3.modelData.value) / Number(dataDelegate3.modelData.limit))) : 0
                                radius: 2
                                color: "#80bba9"
                            }
                        }
                        Text {
                            text: "Reported consumption / limit"
                            color: "#b3c1d2"
                            font.pixelSize: 13
                        }
                    }
                }
            }
        }
        Item {
            implicitHeight: 12
        }
    }
}
