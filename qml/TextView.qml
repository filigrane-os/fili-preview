// A text document: plain text and code in the monospaced font (code highlighted with the colours of the theme), Markdown
// rendered. Read only, selectable; Ctrl+wheel changes the size of the text.
import QtQuick
import Fili.Epreuve
import Fili.UI

Item {
    id: view
    required property var doc
    property real zoom: 1
    property string fit: ""
    property string tool: "select"
    property int currentPage: 0
    readonly property int pageCount: 1
    readonly property string selectedText: block.active ? block.text : edit.selectedText
    property Component overlay: null
    signal contextRequested(real x, real y)

    // Placeholders of src/text.rs (%k% keyword...) replaced by the colours of the theme
    readonly property string html: {
        if (!doc || doc.kind !== "code")
            return "";
        const c = { k: FiliTheme.accentColor, s: FiliTheme.m.success || FiliTheme.warning, c: FiliTheme.muted, n: FiliTheme.warning, f: FiliTheme.accentBright, t: FiliTheme.danger, v: FiliTheme.textSecondary };
        return doc.text.replace(/%([kscnftv])%/g, (m, k) => c[k].toString());
    }

    function setZoom(z, keepFit) { zoom = Math.max(0.5, Math.min(4, z)); }
    function zoomAt(z, px, py, keepFit) { setZoom(z); }
    function applyFit() {}
    function goTo(page, y) { flick.contentY = 0; }
    function nextPage() {}
    function prevPage() {}
    function scrollBy(dx, dy) {
        flick.contentY = Math.max(0, Math.min(Math.max(0, flick.contentHeight - flick.height), flick.contentY + dy));
    }
    function scrollScreen(dir) { scrollBy(0, dir * (flick.height - 40)); }
    function selectAll() { block.clear(); edit.selectAll(); }
    // A block selection (Ctrl + drag) first
    function copy() { if (!block.copy()) edit.copy(); }
    // Finds `query` after the selection (backwards: before it), selects it and shows it; false when absent
    function find(query, backwards) {
        if (query === "")
            return false;
        const all = edit.getText(0, edit.length).toLowerCase(), q = query.toLowerCase();
        let at = backwards ? all.lastIndexOf(q, Math.max(0, edit.selectionStart - 1)) : all.indexOf(q, edit.selectionEnd);
        if (at < 0)
            at = backwards ? all.lastIndexOf(q) : all.indexOf(q);
        if (at < 0)
            return false;
        edit.select(at, at + q.length);
        const r = edit.positionToRectangle(at);
        if (r.y < flick.contentY || r.y + r.height > flick.contentY + flick.height)
            flick.contentY = Math.max(0, Math.min(r.y - flick.height / 3, flick.contentHeight - flick.height));
        return true;
    }
    function count(query) {
        if (query === "")
            return 0;
        const all = edit.getText(0, edit.length).toLowerCase(), q = query.toLowerCase();
        let n = 0, at = all.indexOf(q);
        while (at >= 0) { n++; at = all.indexOf(q, at + q.length); }
        return n;
    }

    Rectangle {
        anchors.fill: parent
        color: FiliTheme.background
    }
    Flickable {
        id: flick
        anchors.fill: parent
        clip: true
        contentWidth: width
        contentHeight: edit.height + 2 * FiliTheme.space6
        boundsBehavior: Flickable.StopAtBounds
        KineticScroll { acceptedModifiers: Qt.NoModifier }
        WheelHandler {
            acceptedModifiers: Qt.ControlModifier
            target: null
            onWheel: e => view.setZoom(view.zoom * Math.pow(1.0015, e.angleDelta.y || e.pixelDelta.y * 4))
        }
        TextEdit {
            id: edit
            x: Math.max(FiliTheme.margin, (flick.width - width) / 2)
            y: FiliTheme.space6
            // Markdown reads best in a column; code and text use the width
            width: view.doc && view.doc.kind === "markdown" ? Math.min(760 * view.zoom, flick.width - 2 * FiliTheme.margin) : flick.width - 2 * FiliTheme.margin
            readOnly: true
            selectByMouse: true
            persistentSelection: true
            wrapMode: view.doc && view.doc.kind === "markdown" ? TextEdit.Wrap : TextEdit.WrapAtWordBoundaryOrAnywhere
            textFormat: !view.doc ? TextEdit.PlainText : view.doc.kind === "markdown" ? TextEdit.MarkdownText : view.doc.kind === "code" ? TextEdit.RichText : TextEdit.PlainText
            text: !view.doc ? "" : view.doc.kind === "code" ? view.html : view.doc.text
            font.family: view.doc && view.doc.kind === "markdown" ? FiliTheme.font : FiliTheme.mono
            font.pixelSize: Math.round((view.doc && view.doc.kind === "markdown" ? FiliTheme.size + 1 : FiliTheme.sizeList) * view.zoom)
            color: FiliTheme.text
            selectionColor: FiliTheme.selectionText
            selectedTextColor: FiliTheme.text
            onLinkActivated: link => Fili.openUrl(link)
            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.RightButton
                cursorShape: edit.hoveredLink !== "" ? Qt.PointingHandCursor : Qt.IBeamCursor
                onClicked: m => {
                    const p = mapToItem(null, m.x, m.y);
                    view.contextRequested(p.x, p.y);
                }
            }
        }
    }
    // Ctrl + drag: the text inside a rectangle (a column of a CSV, of a log)
    FiliBlockSelect { id: block; target: edit; flick: flick }
    FiliScrollBar {
        flick: flick
        anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
    }
}
