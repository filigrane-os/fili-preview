// The Markup bar (Ctrl+Shift+A, the pencil of the header): the tools to mark up a PDF (highlight, underline, strike out the
// selected text; pen, shapes, arrow, text, note, signature, redaction) or a picture (pen, shapes, arrow, text, numbered steps,
// blur, pixelate, crop; turn, flip, resize), then the colour and the width. A band under the header, the height of a tab row.
import QtQuick
import Fili.Epreuve
import Fili.UI

Rectangle {
    id: bar
    required property var host
    readonly property bool image: host.view !== null && host.view.image
    implicitHeight: FiliTheme.tabBarHeight
    color: FiliTheme.background

    readonly property var pdfTools: [
        { id: "select", icon: "mouse-pointer-2", tip: Fili.tr("Select Text") },
        { id: "highlight", icon: "highlighter", tip: Fili.tr("Highlight") },
        { id: "underline", icon: "underline", tip: Fili.tr("Underline") },
        { id: "strike", icon: "strikethrough", tip: Fili.tr("Strike Out") },
        { sep: true },
        { id: "pen", icon: "pen-tool", tip: Fili.tr("Pen") },
        { id: "rect", icon: "square", tip: Fili.tr("Rectangle") },
        { id: "ellipse", icon: "circle", tip: Fili.tr("Ellipse") },
        { id: "line", icon: "line", tip: Fili.tr("Line") },
        { id: "arrow", icon: "arrow-up-right", tip: Fili.tr("Arrow") },
        { id: "text", icon: "type", tip: Fili.tr("Text") },
        { id: "note", icon: "sticky-note", tip: Fili.tr("Note") },
        { id: "signature", icon: "pencil", tip: Fili.tr("Signature") },
        { sep: true },
        { id: "redact", icon: "square-dashed", tip: Fili.tr("Redact (removes what is under the box when applied)") }
    ]
    readonly property var imageTools: [
        { id: "hand", icon: "hand", tip: Fili.tr("Move") },
        { sep: true },
        { id: "pen", icon: "pen-tool", tip: Fili.tr("Pen") },
        { id: "rect", icon: "square", tip: Fili.tr("Rectangle") },
        { id: "ellipse", icon: "circle", tip: Fili.tr("Ellipse") },
        { id: "line", icon: "line", tip: Fili.tr("Line") },
        { id: "arrow", icon: "arrow-up-right", tip: Fili.tr("Arrow") },
        { id: "text", icon: "type", tip: Fili.tr("Text") },
        { id: "steps", icon: "list-ordered", tip: Fili.tr("Numbered Steps") },
        { sep: true },
        { id: "blur", icon: "droplet", tip: Fili.tr("Blur") },
        { id: "pixelate", icon: "grid", tip: Fili.tr("Pixelate") },
        { id: "crop", icon: "crop", tip: Fili.tr("Crop") }
    ]
    readonly property var colors: ["#e5484d", "#f5a524", "#d2bf92", "#46a758", "#3e86d6", "#1c222b", "#ffffff"]
    readonly property var widths: [2, 4, 8]

    Rectangle {
        anchors.bottom: parent.bottom
        width: parent.width
        height: FiliTheme.borderWidth
        color: FiliTheme.border
    }
    Row {
        id: tools
        x: FiliTheme.margin - FiliTheme.space1
        anchors.verticalCenter: parent.verticalCenter
        spacing: FiliTheme.space1
        Repeater {
            model: bar.image ? bar.imageTools : bar.pdfTools
            Item {
                id: slot
                required property var modelData
                width: modelData.sep ? FiliTheme.space3 : 28
                height: 24
                Rectangle {
                    visible: slot.modelData.sep === true
                    anchors.centerIn: parent
                    width: 1
                    height: 16
                    color: FiliTheme.border
                }
                FiliIconButton {
                    visible: slot.modelData.sep !== true
                    anchors.fill: parent
                    name: slot.modelData.icon || ""
                    tip: slot.modelData.tip || ""
                    toggled: bar.host.markupTool === slot.modelData.id
                    onClicked: bar.host.markupTool = slot.modelData.id
                }
            }
        }
        Item { width: FiliTheme.space3; height: 1 }
        // Operations of a picture: turn and flip at once, resize through a small dialog
        Row {
            // Hidden while the Text tool shows its font and size: the bar stays on one line in a narrow window
            visible: bar.image && bar.host.markupTool !== "text"
            spacing: FiliTheme.space1
            FiliIconButton { name: "reset"; tip: Fili.tr("Rotate Left"); hint: "Ctrl+L"; onClicked: bar.host.runAction("rotate-left") }
            FiliIconButton { name: "rotate-cw"; tip: Fili.tr("Rotate Right"); hint: "Ctrl+R"; onClicked: bar.host.runAction("rotate-right") }
            FiliIconButton { name: "flip-horizontal"; tip: Fili.tr("Flip Horizontal"); onClicked: bar.host.runAction("flip-horizontal") }
            FiliIconButton { name: "flip-vertical"; tip: Fili.tr("Flip Vertical"); onClicked: bar.host.runAction("flip-vertical") }
            FiliIconButton { name: "resize"; tip: Fili.tr("Resize…"); onClicked: bar.host.runAction("resize") }
        }
    }
    // Colour and width, on the right; the font and size of the text before them while the Text tool is chosen
    Row {
        anchors { right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
        spacing: FiliTheme.space1
        Row {
            visible: bar.host.markupTool === "text"
            anchors.verticalCenter: parent.verticalCenter
            spacing: FiliTheme.space2
            FiliSelect {
                width: 150
                anchors.verticalCenter: parent.verticalCenter
                model: bar.image ? bar.host.imageFonts.map(f => ({ label: f, value: f })) : bar.host.pdfFonts
                current: bar.image ? bar.host.imageFont : bar.host.pdfFont
                placeholder: Fili.tr("Font")
                onPicked: v => {
                    bar.image ? bar.host.imageFont = v : bar.host.pdfFont = v;
                    if (bar.host.textEditor)
                        bar.host.textEditor.refocus();
                }
                Accessible.name: Fili.tr("Font")
            }
            FiliSelect {
                width: 76
                anchors.verticalCenter: parent.verticalCenter
                model: bar.host.textSizes.map(n => ({ label: n + (bar.image ? " px" : " pt"), value: n }))
                current: bar.image ? bar.host.imageTextSize : bar.host.pdfTextSize
                placeholder: Fili.tr("Size")
                onPicked: v => {
                    bar.image ? bar.host.imageTextSize = v : bar.host.pdfTextSize = v;
                    if (bar.host.textEditor)
                        bar.host.textEditor.refocus();
                }
                Accessible.name: Fili.tr("Size")
            }
            Item { width: FiliTheme.space2; height: 1 }
        }
        Repeater {
            model: bar.colors
            Rectangle {
                id: swatch
                required property string modelData
                width: 20
                height: 20
                radius: 10
                color: modelData
                border.width: bar.host.markupColor === modelData ? 2 : 1
                border.color: bar.host.markupColor === modelData ? FiliTheme.accentColor : FiliTheme.border
                MouseArea {
                    anchors.fill: parent
                    onClicked: {
                        bar.host.markupColor = swatch.modelData;
                        if (bar.host.textEditor)
                            bar.host.textEditor.refocus();
                    }
                }
                Accessible.role: Accessible.RadioButton
                Accessible.name: swatch.modelData
            }
        }
        Item { width: FiliTheme.space3; height: 1 }
        Repeater {
            model: bar.widths
            Rectangle {
                id: w
                required property int modelData
                width: 28
                height: 24
                radius: FiliTheme.radiusControl
                color: bar.host.markupWidth === modelData ? FiliTheme.selection : wArea.containsMouse ? FiliTheme.hoverFill : "transparent"
                Rectangle {
                    anchors.centerIn: parent
                    width: 16
                    height: Math.max(1, w.modelData / 1.5)
                    radius: height / 2
                    color: FiliTheme.text
                }
                MouseArea { id: wArea; anchors.fill: parent; hoverEnabled: true; onClicked: bar.host.markupWidth = w.modelData }
                Accessible.role: Accessible.RadioButton
                Accessible.name: Fili.tr("Width %1").replace("%1", w.modelData)
            }
        }
    }
}
