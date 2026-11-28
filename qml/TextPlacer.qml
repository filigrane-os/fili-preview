// Text typed in place, like the Text tool of Preview: a click of the Text tool puts a caret on the document, what is typed shows
// at once where it goes, in its font, size and colour. Return starts a new line; a click elsewhere on the document, Esc,
// Ctrl+Return, another tool or another tab lays it down (`committed`, the text and its size in units of the document); empty,
// it is dropped. The focus may go to the Markup bar (font, size, colour) without ending it: the text stays open and follows.
import QtQuick
import Fili.UI

Item {
    id: t
    required property var host
    // Points of the page (PDF) or pixels of the picture, and the size of the text in the same units
    property real zoom: 1
    property real size: 12
    property string family: "Nimbus Sans"
    property int weight: Font.Normal
    property color color: "#000000"
    property point at: Qt.point(0, 0)
    // 0 left, 1 centre, 2 right: the lines inside the block
    property int align: 0
    readonly property bool active: edit.visible
    // Space between the edge of the box and the text, in units of the document (MuPDF's free text keeps a small margin)
    property real pad: 1
    signal committed(string text, real w, real h)
    // The typing ended, with or without text (after `committed`)
    signal closed()
    anchors.fill: parent

    function start(p) { startWith(p, ""); }
    // An existing block clicked again: its text, ready to change, the caret at its end
    function startWith(p, text) {
        at = p;
        edit.text = text;
        edit.cursorPosition = text.length;
        edit.visible = true;
        edit.forceActiveFocus();
        host.textEditor = t;
    }
    function commit() {
        if (!edit.visible)
            return;
        edit.visible = false;
        if (host.textEditor === t)
            host.textEditor = null;
        const text = edit.text.replace(/\s+$/, "");
        if (text !== "")
            committed(text, (edit.contentWidth + 2 * pad * zoom) / zoom, (edit.contentHeight + 2 * pad * zoom) / zoom);
        edit.text = "";
        closed();
    }
    // Back to the text after a choice in the Markup bar
    function refocus() {
        if (edit.visible)
            edit.forceActiveFocus();
    }
    // Typing from a script (ctl mark, tests)
    function type(s) { edit.insert(edit.cursorPosition, s); }
    onZoomChanged: if (edit.visible) edit.forceActiveFocus()
    Component.onDestruction: if (host.textEditor === t) host.textEditor = null

    // The box being typed in, so that its place shows even before the first letter
    Rectangle {
        visible: edit.visible
        x: edit.x - t.pad * t.zoom - 1
        y: edit.y - t.pad * t.zoom - 1
        width: Math.max(edit.contentWidth, t.size * t.zoom * 0.6) + 2 * t.pad * t.zoom + 2
        height: edit.contentHeight + 2 * t.pad * t.zoom + 2
        color: "transparent"
        border.width: 1
        border.color: FiliTheme.accentColor
    }
    TextEdit {
        id: edit
        visible: false
        x: (t.at.x + t.pad) * t.zoom
        y: (t.at.y + t.pad) * t.zoom
        textFormat: TextEdit.PlainText
        horizontalAlignment: [TextEdit.AlignLeft, TextEdit.AlignHCenter, TextEdit.AlignRight][t.align] ?? TextEdit.AlignLeft
        wrapMode: TextEdit.NoWrap
        font.family: t.family
        font.weight: t.weight
        font.pixelSize: Math.max(4, t.size * t.zoom)
        color: t.color
        selectionColor: FiliTheme.selectionText
        selectedTextColor: t.color
        cursorVisible: visible
        Keys.onPressed: e => {
            if ((e.key === Qt.Key_Return || e.key === Qt.Key_Enter) && (e.modifiers & Qt.ControlModifier)) {
                t.commit();
                e.accepted = true;
            }
        }
        Accessible.name: "Text"
    }
}
