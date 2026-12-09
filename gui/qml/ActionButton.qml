pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls

Button {
    id: button
    property bool primary: false
    property bool quiet: false
    implicitHeight: 38
    leftPadding: 15
    rightPadding: 15
    font.pixelSize: 17
    font.weight: Font.DemiBold
    hoverEnabled: true
    contentItem: Text {
        text: button.text
        color: !button.enabled ? "#b3c1d2" : button.primary ? "white" : "#e6edf5"
        font: button.font
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
    }
    background: Rectangle {
        radius: 8
        color: !button.enabled ? "#202a38" : button.primary ? (button.down ? "#056254" : button.hovered ? "#087667" : "#088674") : (button.hovered ? "#2a3442" : button.quiet ? "transparent" : "#202a38")
        border.color: button.primary || button.quiet ? "transparent" : "#2a3442"
        border.width: button.activeFocus ? 2 : 1
    }
    ToolTip.visible: hovered && ToolTip.text.length > 0
    ToolTip.delay: 600
}
