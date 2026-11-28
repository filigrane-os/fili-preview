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

    // ---- What fits: the bar is laid out from its width, never two controls on each other ----
    // Sizes of the parts (button 28, separator 12, spacing 4 inside a group, 12 between groups)
    readonly property var toolList: image ? imageTools : pdfTools
    readonly property bool textTool: host.markupTool === "text"
    function widthOf(list) { return list.reduce((a, t) => a + (t.sep ? FiliTheme.space3 : 28), 0) + Math.max(0, list.length - 1) * FiliTheme.space1; }
    readonly property real avail: width - 2 * FiliTheme.margin + FiliTheme.space1
    readonly property real opsWidth: 5 * 28 + 4 * FiliTheme.space1 + FiliTheme.space3
    readonly property real moreWidth: 28 + FiliTheme.space1
    readonly property real alignWidth: 3 * 28 + 2 * FiliTheme.space1
    function rightWidth(compact, narrowFont) {
        const text = textTool ? (narrowFont ? 110 : 150) + FiliTheme.space2 + 76 + FiliTheme.space2 + alignWidth + 2 * FiliTheme.space2 : 0;
        const colors = compact ? 24 : colorsList.length * 20 + (colorsList.length - 1) * FiliTheme.space1;
        const widths = compact ? 28 : widthsList.length * 28 + (widthsList.length - 1) * FiliTheme.space1;
        return text + colors + FiliTheme.space3 + widths;
    }
    readonly property bool showOps: image && !textTool
    // Level 0: everything; 1: colours and widths folded into one button each; 2: narrower font menu, the picture
    // operations in the ⋯ menu; 3: also the tools that do not fit
    readonly property int level: {
        const tools = widthOf(toolList), gap = FiliTheme.space3 * 2;
        if (tools + (showOps ? opsWidth : 0) + gap + rightWidth(false, false) <= avail) return 0;
        if (tools + (showOps ? opsWidth : 0) + gap + rightWidth(true, false) <= avail) return 1;
        if (tools + (showOps ? moreWidth : 0) + gap + rightWidth(true, true) <= avail) return 2;
        return 3;
    }
    readonly property bool compact: level >= 1
    // How many entries of the tool list are shown (the rest go to the ⋯ menu)
    readonly property int shown: {
        if (level < 3)
            return toolList.length;
        const room = avail - FiliTheme.space3 * 2 - rightWidth(true, true) - moreWidth;
        let w = 0, n = 0;
        for (const t of toolList) {
            const tw = (t.sep ? FiliTheme.space3 : 28) + (n > 0 ? FiliTheme.space1 : 0);
            if (w + tw > room) break;
            w += tw;
            n++;
        }
        // A separator never ends the row
        while (n > 0 && toolList[n - 1].sep) n--;
        return n;
    }
    readonly property var colorsList: colors
    readonly property var widthsList: widths
    readonly property var ops: [
        { id: "rotate-left", icon: "reset", tip: Fili.tr("Rotate Left"), hint: "Ctrl+L" },
        { id: "rotate-right", icon: "rotate-cw", tip: Fili.tr("Rotate Right"), hint: "Ctrl+R" },
        { id: "flip-horizontal", icon: "flip-horizontal", tip: Fili.tr("Flip Horizontal") },
        { id: "flip-vertical", icon: "flip-vertical", tip: Fili.tr("Flip Vertical") },
        { id: "resize", icon: "resize", tip: Fili.tr("Resize…") }
    ]
    // The colours in a small window, under the folded swatch (or at the right of the bar): also from the menu, Colour…
    function openColors() {
        const anchor = colorAnchor.visible ? colorAnchor : bar;
        const p = anchor.mapToItem(colorPopup.parent, anchor.width, anchor.height + 4);
        colorPopup.x = Math.max(FiliTheme.space1, Math.min(p.x - (colorAnchor.visible ? colorPopup.width : FiliTheme.margin + colorPopup.width), colorPopup.parent.width - colorPopup.width - FiliTheme.space1));
        colorPopup.y = p.y;
        colorPopup.visible = true;
    }
    function backToText() {
        if (host.textEditor)
            host.textEditor.refocus();
    }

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
            model: bar.toolList.slice(0, bar.shown)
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
        Item { visible: bar.showOps && bar.level < 2; width: FiliTheme.space3 - FiliTheme.space1; height: 1 }
        // Operations of a picture: turn and flip at once, resize through a small dialog
        Repeater {
            model: bar.showOps && bar.level < 2 ? bar.ops : []
            FiliIconButton {
                required property var modelData
                name: modelData.icon
                tip: modelData.tip
                hint: modelData.hint || ""
                onClicked: bar.host.runAction(modelData.id)
            }
        }
        // What did not fit: the tools left out, the picture operations
        FiliIconButton {
            id: moreButton
            visible: bar.level >= 3 || (bar.level >= 2 && bar.showOps)
            name: "more"
            tip: Fili.tr("More Tools")
            toggled: bar.toolList.slice(bar.shown).some(t => t.id === bar.host.markupTool)
            onClicked: {
                const items = bar.toolList.slice(bar.shown).filter(t => !t.sep).map(t => ({ id: "tool:" + t.id, label: t.tip, checked: bar.host.markupTool === t.id }));
                if (bar.showOps) {
                    if (items.length > 0)
                        items.push({ id: "separator", separator: true });
                    for (const o of bar.ops)
                        items.push({ id: "op:" + o.id, label: o.tip, hint: o.hint || "" });
                }
                const p = mapToItem(overflow.parent, 0, height + 4);
                overflow.open(p.x, p.y, items);
            }
        }
    }
    FiliMenu {
        id: overflow
        parent: bar.host.layer
        onActivated: id => {
            if (id.startsWith("tool:"))
                bar.host.markupTool = id.substring(5);
            else if (id.startsWith("op:"))
                bar.host.runAction(id.substring(3));
        }
    }
    // Colour and width, on the right; the font and size of the text before them while the Text tool is chosen
    Row {
        id: right
        anchors { right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
        spacing: FiliTheme.space1
        Row {
            visible: bar.textTool
            anchors.verticalCenter: parent.verticalCenter
            spacing: FiliTheme.space2
            FiliSelect {
                width: bar.level >= 2 ? 110 : 150
                anchors.verticalCenter: parent.verticalCenter
                model: bar.image ? bar.host.imageFonts.map(f => ({ label: f, value: f })) : bar.host.pdfFonts
                current: bar.image ? bar.host.imageFont : bar.host.pdfFont
                placeholder: Fili.tr("Font")
                onPicked: v => {
                    bar.image ? bar.host.imageFont = v : bar.host.pdfFont = v;
                    bar.backToText();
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
                    bar.backToText();
                }
                Accessible.name: Fili.tr("Size")
            }
            // Alignment of the lines of the block
            Row {
                anchors.verticalCenter: parent.verticalCenter
                spacing: FiliTheme.space1
                Repeater {
                    model: [{ icon: "align-left", tip: Fili.tr("Align Left") }, { icon: "align-center", tip: Fili.tr("Center") }, { icon: "align-right", tip: Fili.tr("Align Right") }]
                    FiliIconButton {
                        required property var modelData
                        required property int index
                        name: modelData.icon
                        tip: modelData.tip
                        toggled: bar.host.textAlign === index
                        onClicked: {
                            bar.host.textAlign = index;
                            bar.backToText();
                        }
                    }
                }
            }
            Item { width: FiliTheme.space2; height: 1 }
        }
        // Colours: all of them, or the current one that opens them
        Item { id: colorAnchor; visible: bar.compact; width: 0; height: 24; anchors.verticalCenter: parent.verticalCenter }
        Repeater {
            model: bar.compact ? [bar.host.markupColor] : bar.colorsList
            Rectangle {
                id: swatch
                required property string modelData
                anchors.verticalCenter: parent.verticalCenter
                width: bar.compact ? 24 : 20
                height: bar.compact ? 24 : 20
                radius: width / 2
                color: modelData
                border.width: bar.compact || bar.host.markupColor === modelData ? 2 : 1
                border.color: bar.compact || bar.host.markupColor === modelData ? FiliTheme.accentColor : FiliTheme.border
                MouseArea {
                    anchors.fill: parent
                    onClicked: {
                        if (bar.compact) {
                            bar.openColors();
                            return;
                        }
                        bar.host.markupColor = swatch.modelData;
                        bar.backToText();
                    }
                }
                Accessible.role: bar.compact ? Accessible.Button : Accessible.RadioButton
                Accessible.name: bar.compact ? Fili.tr("Colour") : swatch.modelData
            }
        }
        Item { width: FiliTheme.space3 - FiliTheme.space1; height: 1 }
        // Widths: all three, or the current one, which goes to the next on a click
        Repeater {
            model: bar.compact ? [bar.host.markupWidth] : bar.widthsList
            Rectangle {
                id: w
                required property int modelData
                width: 28
                height: 24
                radius: FiliTheme.radiusControl
                color: !bar.compact && bar.host.markupWidth === modelData ? FiliTheme.selection : wArea.containsMouse ? FiliTheme.hoverFill : "transparent"
                Rectangle {
                    anchors.centerIn: parent
                    width: 16
                    height: Math.max(1, w.modelData / 1.5)
                    radius: height / 2
                    color: FiliTheme.text
                }
                MouseArea {
                    id: wArea
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: {
                        if (bar.compact) {
                            const i = bar.widthsList.indexOf(bar.host.markupWidth);
                            bar.host.markupWidth = bar.widthsList[(i + 1) % bar.widthsList.length];
                        } else
                            bar.host.markupWidth = w.modelData;
                        bar.backToText();
                    }
                }
                Accessible.role: bar.compact ? Accessible.Button : Accessible.RadioButton
                Accessible.name: Fili.tr("Width %1").replace("%1", w.modelData)
            }
        }
    }
    // The colours of a folded bar, under its swatch; a click outside closes them
    MouseArea {
        parent: bar.host.layer
        anchors.fill: parent
        z: 299
        visible: colorPopup.visible
        onClicked: colorPopup.visible = false
    }
    Rectangle {
        id: colorPopup
        parent: bar.host.layer
        visible: false
        z: 300
        width: colorPopupRow.width + 2 * FiliTheme.space2
        height: colorPopupRow.height + 2 * FiliTheme.space2
        radius: FiliTheme.radiusControl
        color: FiliTheme.surface
        border.width: FiliTheme.borderWidth
        border.color: FiliTheme.border
        Row {
            id: colorPopupRow
            anchors.centerIn: parent
            spacing: FiliTheme.space1
            Repeater {
                model: bar.colorsList
                Rectangle {
                    id: pick
                    required property string modelData
                    width: 22
                    height: 22
                    radius: 11
                    color: modelData
                    border.width: bar.host.markupColor === modelData ? 2 : 1
                    border.color: bar.host.markupColor === modelData ? FiliTheme.accentColor : FiliTheme.border
                    MouseArea {
                        anchors.fill: parent
                        onClicked: {
                            bar.host.markupColor = pick.modelData;
                            colorPopup.visible = false;
                            bar.backToText();
                        }
                    }
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: pick.modelData
                }
            }
        }
    }
}
