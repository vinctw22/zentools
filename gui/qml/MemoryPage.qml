pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import ZenTools

ScrollView {
    id: memoryScroll

    required property var viewState
    required property Backend bridge
    function timeText(value) {
        return value ? new Date(value).toLocaleTimeString(Qt.locale(), "HH:mm:ss") : "—";
    }
    property int channelSelection: 0
    property bool showRegisters: false
    property bool showAllFirmware: false
    property bool showCandidates: false
    readonly property var channel: viewState.channels.length > channelSelection ? viewState.channels[channelSelection] : null
    readonly property var pmic: (viewState.pmic && viewState.pmic.length > channelSelection) ? viewState.pmic[channelSelection] : null
    readonly property var spd: (viewState.spd && viewState.spd.length > channelSelection) ? viewState.spd[channelSelection] : null
    readonly property var spdProfiles: {
        var module = memoryScroll.spd;
        if (!module) return [];
        var list = [];
        if (module.jedec) list.push(module.jedec);
        if (module.xmp) for (var i = 0; i < module.xmp.length; i++) list.push(module.xmp[i]);
        if (module.expo) for (var i = 0; i < module.expo.length; i++) list.push(module.expo[i]);
        return list;
    }
    function spdVoltage(mv) {
        return (mv / 1000).toFixed(2);
    }
    function spdTime(ps) {
        return (ps / 1000).toFixed(2);
    }
    function spdCrc(ok) {
        return ok === true ? "OK" : (ok === false ? "BAD" : "—");
    }
    function spdColor(source) {
        return source === "JEDEC" ? "#80e5c7" : (source === "XMP" ? "#6484bf" : "#d29249");
    }
    signal importRequested
    clip: true
    contentWidth: availableWidth
    ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
    ColumnLayout {
        width: memoryScroll.availableWidth
        spacing: 18
        RowLayout {
            Layout.fillWidth: true
            Layout.topMargin: 26
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            spacing: 10
            ComboBox {
                model: memoryScroll.viewState.channels.map(c => c.label)
                currentIndex: memoryScroll.channelSelection
                onActivated: memoryScroll.channelSelection = currentIndex
                implicitWidth: 150
                enabled: count > 0
            }
            Text {
                text: memoryScroll.viewState.memoryTimestamp ? "Read at " + memoryScroll.timeText(memoryScroll.viewState.memoryTimestamp) : "No memory capture"
                color: "#aebccd"
                font.pixelSize: 15
                Layout.fillWidth: true
            }
            ActionButton {
                text: "Import firmware capture"
                onClicked: memoryScroll.importRequested()
            }
            ActionButton {
                text: "Refresh timings"
                onClicked: memoryScroll.bridge.refresh()
                enabled: memoryScroll.viewState.ready
            }
        }
        EmptyState {
            visible: memoryScroll.channel === null
            Layout.fillWidth: true
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            title: "Memory timings are unavailable"
            description: memoryScroll.viewState.memoryError || "Waiting for a memory-controller capture."
        }
        Panel {
            visible: memoryScroll.channel !== null
            Layout.fillWidth: true
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            implicitHeight: headerColumn.implicitHeight + 44
            ColumnLayout {
                id: headerColumn
                anchors.fill: parent
                anchors.margins: 22
                spacing: 20
                RowLayout {
                    spacing: 12
                    Layout.fillWidth: true
                    Text {
                        text: memoryScroll.channel ? memoryScroll.channel.type : ""
                        color: "#80e5c7"
                        font.pixelSize: 18
                        font.weight: Font.DemiBold
                    }
                    Text {
                        text: memoryScroll.channel ? memoryScroll.channel.speed : "N/A"
                        color: "#e6edf5"
                        font.pixelSize: 18
                        font.weight: Font.DemiBold
                    }
                    Text {
                        text: "MT/s"
                        color: "#aebccd"
                        font.pixelSize: 18
                    }
                    Text {
                        text: memoryScroll.spd && memoryScroll.spd.capacityMb ? (memoryScroll.spd.capacityMb / 1024).toFixed(0) + " GB" : ""
                        color: "#aebccd"
                        font.pixelSize: 18
                    }
                    RowLayout {
                        spacing: 8
                        Layout.leftMargin: 18
                        Text {
                            text: "MODULE"
                            color: "#b3c1d2"
                            font.pixelSize: 13
                            font.letterSpacing: 1.2
                        }
                        Text {
                            text: memoryScroll.spd ? memoryScroll.spd.manufacturer + " " + memoryScroll.spd.partNumber : "N/A"
                            color: "#d6e0ec"
                            font.pixelSize: 17
                            font.weight: Font.DemiBold
                        }
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 24
                    Repeater {
                        model: memoryScroll.channel ? [
                            {
                                name: "MCLK",
                                value: memoryScroll.channel.mclk + " MHz"
                            },
                            {
                                name: "Command rate",
                                value: memoryScroll.channel.commandRate
                            },
                            {
                                name: "Gear-down mode",
                                value: memoryScroll.channel.gdm
                            },
                            {
                                name: "Power down",
                                value: memoryScroll.channel.powerDown
                            },
                            {
                                name: "Nitro RX / TX / CTL",
                                value: memoryScroll.channel.nitro
                            }
                        ] : []
                        delegate: RowLayout {
                            id: dataDelegate4
                            required property var modelData
                            spacing: 7
                            Layout.fillWidth: true
                            Text {
                                text: dataDelegate4.modelData.name
                                color: "#b3c1d2"
                                font.pixelSize: 14
                            }
                            Text {
                                text: dataDelegate4.modelData.value
                                color: "#d6e0ec"
                                font.pixelSize: 15
                                font.weight: Font.DemiBold
                            }
                        }
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 28
                    visible: memoryScroll.pmic !== null
                    Text {
                        text: "DIMM PMIC"
                        color: "#aebccd"
                        font.pixelSize: 12
                        font.letterSpacing: 1.2
                    }
                    Repeater {
                        model: memoryScroll.pmic ? [
                            { name: "VDD", value: memoryScroll.pmic.vdd },
                            { name: "VDDQ", value: memoryScroll.pmic.vddq },
                            { name: "VPP", value: memoryScroll.pmic.vpp }
                        ] : []
                        delegate: RowLayout {
                            required property var modelData
                            spacing: 8
                            Text {
                                text: modelData.name
                                color: "#b3c1d2"
                                font.pixelSize: 13
                                font.letterSpacing: 1
                            }
                            Text {
                                text: modelData.value !== null && modelData.value !== undefined ? modelData.value.toFixed(3) + " V" : "N/A"
                                color: "#e6edf5"
                                font.pixelSize: 17
                                font.weight: Font.DemiBold
                            }
                        }
                    }
                    Item { Layout.fillWidth: true }
                }
            }
        }
        RowLayout {
            visible: memoryScroll.channel !== null
            Layout.fillWidth: true
            Layout.leftMargin: 20
            Layout.rightMargin: 20
            spacing: 14
            Repeater {
                model: memoryScroll.channel ? memoryScroll.channel.groups : []
                delegate: ColumnLayout {
                    id: timingColumnWrapper
                    required property var modelData
                    required property int index
                    Layout.fillWidth: true
                    Layout.alignment: Qt.AlignTop
                    spacing: 16
                    TimingCard {
                        Layout.fillWidth: true
                        modelData: timingColumnWrapper.modelData
                    }
                    Panel {
                        visible: timingColumnWrapper.index === 0 && memoryScroll.channel !== null
                        Layout.fillWidth: true
                        implicitHeight: 78
                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 14
                            spacing: 6
                            RowLayout {
                                Layout.fillWidth: true
                                Text {
                                    text: "BGS"
                                    color: "#b3c1d2"
                                    font.pixelSize: 13
                                    font.letterSpacing: 1
                                    Layout.fillWidth: true
                                }
                                Text {
                                    text: memoryScroll.channel ? memoryScroll.channel.bgs : "N/A"
                                    color: "#e6edf5"
                                    font.pixelSize: 15
                                    font.weight: Font.DemiBold
                                }
                            }
                            RowLayout {
                                Layout.fillWidth: true
                                Text {
                                    text: "BGS ALT"
                                    color: "#b3c1d2"
                                    font.pixelSize: 13
                                    font.letterSpacing: 1
                                    Layout.fillWidth: true
                                }
                                Text {
                                    text: memoryScroll.channel ? memoryScroll.channel.bgsAlt : "N/A"
                                    color: "#e6edf5"
                                    font.pixelSize: 15
                                    font.weight: Font.DemiBold
                                }
                            }
                        }
                    }
                }
            }
        }
        Panel {
            visible: memoryScroll.spdProfiles.length > 0
            Layout.fillWidth: true
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            implicitHeight: spdProfilesColumn.implicitHeight + 40
            ColumnLayout {
                id: spdProfilesColumn
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.margins: 20
                spacing: 6
                RowLayout {
                    Layout.fillWidth: true
                    Text {
                        text: "SPD PROFILES"
                        color: "#d6e0ec"
                        font.pixelSize: 20
                        font.weight: Font.DemiBold
                        Layout.fillWidth: true
                    }
                    Text {
                        text: "JEDEC / XMP 3.0 / EXPO · CRC checked"
                        color: "#b3c1d2"
                        font.pixelSize: 11
                        font.letterSpacing: 1
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    Layout.topMargin: 4
                    spacing: 8
                    Text { text: "SOURCE"; Layout.preferredWidth: 75; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                    Text { text: "PROFILE"; Layout.preferredWidth: 125; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                    Text { text: "SPEED"; Layout.preferredWidth: 70; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                    Text { text: "CL"; Layout.preferredWidth: 40; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                    Text { text: "VDD / VDDQ / VPP"; Layout.preferredWidth: 210; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                    Text { text: "tAA"; Layout.preferredWidth: 65; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                    Text { text: "tRCD"; Layout.preferredWidth: 65; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                    Text { text: "tRP"; Layout.preferredWidth: 60; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                    Text { text: "tRAS"; Layout.preferredWidth: 65; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                    Text { text: "tRC"; Layout.preferredWidth: 60; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                    Text { text: "tRFC1"; Layout.preferredWidth: 80; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                    Text { text: "CRC"; Layout.preferredWidth: 40; color: "#aebccd"; font.pixelSize: 10; font.letterSpacing: 1 }
                }
                Repeater {
                    model: memoryScroll.spdProfiles
                    delegate: ColumnLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: 1
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 8
                            Text {
                                text: modelData.source + (modelData.enabled ? "" : " (off)")
                                Layout.preferredWidth: 75
                                color: memoryScroll.spdColor(modelData.source)
                                font.pixelSize: 12
                                font.weight: Font.DemiBold
                                elide: Text.ElideRight
                            }
                            Text {
                                text: modelData.name
                                Layout.preferredWidth: 125
                                color: "#d6e0ec"
                                font.pixelSize: 12
                                elide: Text.ElideRight
                            }
                            Text {
                                text: modelData.mtS + " MT/s"
                                Layout.preferredWidth: 70
                                color: "#e6edf5"
                                font.pixelSize: 12
                                font.family: "monospace"
                            }
                            Text {
                                text: modelData.cl === null || modelData.cl === undefined ? "—" : "CL" + modelData.cl
                                Layout.preferredWidth: 40
                                color: "#e6edf5"
                                font.pixelSize: 12
                                font.family: "monospace"
                            }
                            Text {
                                text: "VDD " + memoryScroll.spdVoltage(modelData.vddMv) + " / " + memoryScroll.spdVoltage(modelData.vddqMv) + " / " + memoryScroll.spdVoltage(modelData.vppMv)
                                Layout.preferredWidth: 210
                                color: "#d6e0ec"
                                font.pixelSize: 12
                                font.family: "monospace"
                            }
                            Text { text: memoryScroll.spdTime(modelData.tAaPs); Layout.preferredWidth: 65; color: "#e6edf5"; font.pixelSize: 12; font.family: "monospace" }
                            Text { text: memoryScroll.spdTime(modelData.tRcdPs); Layout.preferredWidth: 65; color: "#e6edf5"; font.pixelSize: 12; font.family: "monospace" }
                            Text { text: memoryScroll.spdTime(modelData.tRpPs); Layout.preferredWidth: 60; color: "#e6edf5"; font.pixelSize: 12; font.family: "monospace" }
                            Text { text: memoryScroll.spdTime(modelData.tRasPs); Layout.preferredWidth: 65; color: "#e6edf5"; font.pixelSize: 12; font.family: "monospace" }
                            Text { text: memoryScroll.spdTime(modelData.tRcPs); Layout.preferredWidth: 60; color: "#e6edf5"; font.pixelSize: 12; font.family: "monospace" }
                            Text { text: modelData.tRfc1Ns + " ns"; Layout.preferredWidth: 80; color: "#d6e0ec"; font.pixelSize: 12; font.family: "monospace" }
                            Text {
                                text: memoryScroll.spdCrc(modelData.checksumOk)
                                Layout.preferredWidth: 40
                                color: modelData.checksumOk === true ? "#65bea7" : (modelData.checksumOk === false ? "#e0a0a0" : "#aebccd")
                                font.pixelSize: 12
                                font.weight: Font.DemiBold
                            }
                        }
                        Text {
                            Layout.fillWidth: true
                            text: modelData.secondaryPopulated
                                ? "secondary: tRRD_L " + memoryScroll.spdTime(modelData.tRrdLPs)
                                    + " · tCCD_L " + memoryScroll.spdTime(modelData.tCcdLPs)
                                    + " · tCCD_L_WR " + memoryScroll.spdTime(modelData.tCcdLwrPs)
                                    + " · tCCD_L_WR2 " + memoryScroll.spdTime(modelData.tCcdLwr2Ps)
                                    + " · tFAW " + memoryScroll.spdTime(modelData.tFawPs)
                                    + " · tCCD_L_WTR " + memoryScroll.spdTime(modelData.tCcdLwtrPs)
                                    + " · tCCD_S_WTR " + memoryScroll.spdTime(modelData.tCcdSwtrPs)
                                    + " · tRTP " + memoryScroll.spdTime(modelData.tRtpPs) + " ns"
                                : "secondary: not populated"
                            color: "#aebccd"
                            font.pixelSize: 10
                            font.family: "monospace"
                            elide: Text.ElideRight
                        }
                        Rectangle {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 1
                            color: "#2a3442"
                        }
                    }
                }
            }
        }
        Panel {
            Layout.fillWidth: true
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            implicitHeight: firmwareColumn.implicitHeight + 40
            ColumnLayout {
                id: firmwareColumn
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.margins: 20
                spacing: 14
                RowLayout {
                    Layout.fillWidth: true
                    Text {
                        text: "Firmware settings"
                        color: "#d6e0ec"
                        font.pixelSize: 20
                        font.weight: Font.DemiBold
                        Layout.fillWidth: true
                    }
                    Badge {
                        text: "Configured values"
                        tone: "#ad7e37"
                    }
                }
                Text {
                    text: memoryScroll.viewState.firmware.loaded ? memoryScroll.viewState.firmware.source : "Import the aod-getters.txt file produced by the audited AOD probe to see electrical settings."
                    color: "#b3c1d2"
                    font.pixelSize: 15
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                Text {
                    visible: memoryScroll.viewState.firmware.loaded
                    text: "Electrical decoding is provisional. These are firmware settings, not live voltage measurements."
                    color: "#b18441"
                    font.pixelSize: 14
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                Text {
                    visible: memoryScroll.viewState.firmware.loaded
                    text: memoryScroll.viewState.firmware.metadataMatches ? "Board / BIOS / AML metadata matches the audited profile." : "No matching board / BIOS / AML metadata was supplied with this historical capture."
                    color: "#b3c1d2"
                    font.pixelSize: 14
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                }
                CheckBox {
                    visible: memoryScroll.viewState.firmware.loaded
                    text: "Show all " + memoryScroll.viewState.firmware.rows.length + " firmware objects"
                    checked: memoryScroll.showAllFirmware
                    onToggled: memoryScroll.showAllFirmware = checked
                    font.pixelSize: 15
                }
                Repeater {
                    model: memoryScroll.viewState.firmware.rows.filter(row => memoryScroll.showAllFirmware || row.electrical)
                    delegate: Rectangle {
                        id: fwRow
                        required property var modelData
                        Layout.fillWidth: true
                        implicitHeight: 37
                        color: "#1b2330"
                        radius: 5
                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 12
                            spacing: 12
                            Text {
                                text: fwRow.modelData.name
                                color: "#aebccd"
                                font.pixelSize: 15
                                Layout.fillWidth: true
                                Layout.preferredWidth: 220
                                elide: Text.ElideRight
                            }
                            Text {
                                text: fwRow.modelData.value
                                color: "#d6e0ec"
                                font.pixelSize: 15
                                Layout.preferredWidth: 250
                            }
                            Text {
                                text: "raw " + fwRow.modelData.raw
                                color: "#aebccd"
                                font.pixelSize: 14
                                font.family: "monospace"
                                Layout.preferredWidth: 80
                            }
                            Text {
                                text: fwRow.modelData.id
                                color: "#aebccd"
                                font.pixelSize: 14
                                font.family: "monospace"
                            }
                        }
                        HoverHandler {
                            id: fwHover
                        }
                        ToolTip.visible: fwHover.hovered
                        ToolTip.text: fwRow.modelData.name + "\n" + fwRow.modelData.note
                        ToolTip.delay: 500
                    }
                }
            }
        }
        ActionButton {
            visible: memoryScroll.channel !== null
            Layout.leftMargin: 30
            text: memoryScroll.showRegisters ? "Hide UMC registers" : "Inspect captured UMC registers"
            quiet: true
            onClicked: memoryScroll.showRegisters = !memoryScroll.showRegisters
        }
        Panel {
            visible: memoryScroll.showRegisters && memoryScroll.channel !== null
            Layout.fillWidth: true
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            implicitHeight: registerGrid.implicitHeight + 40
            GridLayout {
                id: registerGrid
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.margins: 20
                columns: 3
                columnSpacing: 20
                rowSpacing: 12
                Repeater {
                    model: memoryScroll.channel ? memoryScroll.channel.registers : []
                    delegate: RowLayout {
                        id: dataDelegate8
                        required property var modelData
                        Layout.fillWidth: true
                        Text {
                            text: dataDelegate8.modelData.address
                            font.family: "monospace"
                            font.pixelSize: 15
                            color: "#b3c1d2"
                            Layout.fillWidth: true
                        }
                        Text {
                            text: dataDelegate8.modelData.value
                            font.family: "monospace"
                            font.pixelSize: 15
                            color: dataDelegate8.modelData.changed ? "#b37d30" : "#d6e0ec"
                        }
                    }
                }
            }
        }
        ActionButton {
            Layout.leftMargin: 30
            text: memoryScroll.showCandidates ? "Hide experimental PM fields" : "Inspect experimental PM fields"
            quiet: true
            onClicked: memoryScroll.showCandidates = !memoryScroll.showCandidates
        }
        Panel {
            visible: memoryScroll.showCandidates
            Layout.fillWidth: true
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            implicitHeight: candidateColumn.implicitHeight + 40
            ColumnLayout {
                id: candidateColumn
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.margins: 20
                spacing: 12
                Text {
                    text: "Research observations"
                    color: "#d6e0ec"
                    font.pixelSize: 20
                    font.weight: Font.DemiBold
                }
                Text {
                    text: "Raw floating-point fields from the audited 0x620205 / 2452-byte table. Units and idle/filtering semantics remain unresolved; these values are not used as sensors."
                    color: "#b18441"
                    font.pixelSize: 15
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                Text {
                    visible: memoryScroll.viewState.candidates.length === 0
                    text: "No matching PM-table capture is available."
                    color: "#b3c1d2"
                    font.pixelSize: 17
                }
                Repeater {
                    model: memoryScroll.viewState.candidates
                    delegate: RowLayout {
                        id: dataDelegate9
                        required property var modelData
                        Layout.fillWidth: true
                        Text {
                            text: dataDelegate9.modelData.offset
                            color: "#b3c1d2"
                            font.family: "monospace"
                            Layout.preferredWidth: 80
                        }
                        Text {
                            text: dataDelegate9.modelData.label
                            color: "#b3c1d2"
                            Layout.fillWidth: true
                        }
                        Text {
                            text: dataDelegate9.modelData.value
                            color: "#d6e0ec"
                            font.family: "monospace"
                        }
                    }
                }
            }
        }
        Item {
            implicitHeight: 12
        }
    }
    component TimingCard: Panel {
        id: timingGroup
        required property var modelData
        implicitHeight: timingColumn.implicitHeight + 28
        ColumnLayout {
            id: timingColumn
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.margins: 14
            spacing: 0
            RowLayout {
                Layout.fillWidth: true
                Layout.bottomMargin: 12
                Text {
                    text: timingGroup.modelData ? timingGroup.modelData.title : ""
                    color: "#d6e0ec"
                    font.pixelSize: 15
                    font.weight: Font.DemiBold
                    Layout.fillWidth: true
                }
                Text {
                    text: "CYCLES"
                    color: "#aebccd"
                    font.pixelSize: 10
                    font.letterSpacing: 1
                }
            }
            Repeater {
                model: timingGroup.modelData ? timingGroup.modelData.rows : []
                delegate: Item {
                    id: dataDelegate6
                    required property var modelData
                    Layout.fillWidth: true
                    implicitHeight: 26
                    Rectangle {
                        anchors.bottom: parent.bottom
                        width: parent.width
                        height: 1
                        color: "#2a3442"
                    }
                    Text {
                        anchors.left: parent.left
                        anchors.verticalCenter: parent.verticalCenter
                        text: dataDelegate6.modelData.name
                        color: "#b3c1d2"
                        font.pixelSize: 13
                    }
                    Text {
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        text: dataDelegate6.modelData.value
                        color: dataDelegate6.modelData.value === "N/A" ? "#aebccd" : "#e6edf5"
                        font.family: "monospace"
                        font.pixelSize: 15
                        font.weight: Font.Medium
                    }
                }
            }
        }
    }

}
