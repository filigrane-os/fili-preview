// A CSV / TSV file as a table (src/table.rs reads it: separator chosen (View > Separator) or guessed, quoted cells). Read only: a click on a column title
// sorts by it (again: the other way), a click on a row selects it, Ctrl+C copies the selected rows as tab-separated text (what a
// spreadsheet pastes), Ctrl+A selects them all; Find goes from row to row. Ctrl+wheel changes the size of the text.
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
    property Component overlay: null
    signal contextRequested(real x, real y)

    readonly property var table: {
        if (!doc || doc.kind !== "table" || doc.text === "")
            return { columns: [], rows: [], total: 0, sep: "comma" };
        try { return JSON.parse(doc.text); } catch (e) { return { columns: [], rows: [], total: 0, sep: "comma" }; }
    }
    property int sortColumn: -1
    property bool ascending: true
    // Rows in the order shown: [index in the file, cells]
    readonly property var shown: {
        const r = table.rows.map((cells, i) => [i, cells]);
        if (sortColumn < 0)
            return r;
        const num = s => {
            const v = parseFloat(String(s).trim().replace(/\s/g, "").replace(",", "."));
            return isNaN(v) ? null : v;
        };
        const c = sortColumn, k = ascending ? 1 : -1;
        return r.sort((a, b) => {
            const x = a[1][c], y = b[1][c], nx = num(x), ny = num(y);
            if (nx !== null && ny !== null)
                return (nx - ny) * k;
            return x.localeCompare(y, undefined, { numeric: true, sensitivity: "base" }) * k;
        });
    }
    // Selected rows (indexes in the file), and the one the keyboard is on
    property var picked: []
    property int cursor: -1
    readonly property string selectedText: picked.length === 0 ? "" : shown.filter(r => picked.includes(r[0])).map(r => r[1].join("\t")).join("\n")
    readonly property real cellFont: Math.round(FiliTheme.sizeList * zoom)
    // Width of each column from the longest of its first cells (in characters), between 64 and 360 pixels
    readonly property var widths: table.columns.map((name, c) => {
        let n = name.length;
        for (let i = 0; i < Math.min(200, table.rows.length); i++)
            n = Math.max(n, (table.rows[i][c] || "").length);
        return Math.max(64, Math.min(360, n * cellFont * 0.6 + 2 * FiliTheme.space3));
    })
    readonly property real rowWidth: widths.reduce((a, b) => a + b, 0)

    function setZoom(z, keepFit) { zoom = Math.max(0.5, Math.min(3, z)); }
    function zoomAt(z, px, py, keepFit) { setZoom(z); }
    function applyFit() {}
    function goTo(page, y) { list.contentY = list.originY; }
    function nextPage() {}
    function prevPage() {}
    function scrollBy(dx, dy) {
        list.contentY = Math.max(list.originY, Math.min(list.originY + Math.max(0, list.contentHeight - list.height), list.contentY + dy));
    }
    function scrollScreen(dir) { scrollBy(0, dir * (list.height - 40)); }
    function selectAll() { picked = table.rows.map((r, i) => i); }
    function copy() { if (selectedText !== "") Fili.copyText(selectedText); }
    function sortBy(c) {
        if (sortColumn === c)
            ascending = !ascending;
        else {
            sortColumn = c;
            ascending = true;
        }
    }
    // Finds the next row (backwards: the one before) holding `query`, selects it and shows it
    function find(query, backwards) {
        if (query === "" || shown.length === 0)
            return false;
        const q = query.toLowerCase(), n = shown.length;
        for (let k = 1; k <= n; k++) {
            const i = ((cursor < 0 ? (backwards ? 0 : -1) : cursor) + (backwards ? -k : k) + n * 2) % n;
            if (shown[i][1].some(c => c.toLowerCase().includes(q))) {
                cursor = i;
                picked = [shown[i][0]];
                list.positionViewAtIndex(i, ListView.Contain);
                return true;
            }
        }
        return false;
    }
    function count(query) {
        if (query === "")
            return 0;
        const q = query.toLowerCase();
        return shown.filter(r => r[1].some(c => c.toLowerCase().includes(q))).length;
    }

    Rectangle { anchors.fill: parent; color: FiliTheme.background }
    ListView {
        id: list
        anchors.fill: parent
        clip: true
        model: view.shown
        contentWidth: Math.max(width, view.rowWidth + 2 * FiliTheme.margin)
        flickableDirection: Flickable.HorizontalAndVerticalFlick
        boundsBehavior: Flickable.StopAtBounds
        headerPositioning: ListView.OverlayHeader
        KineticScroll { acceptedModifiers: Qt.NoModifier }
        WheelHandler {
            acceptedModifiers: Qt.ControlModifier
            target: null
            onWheel: e => view.setZoom(view.zoom * Math.pow(1.0015, e.angleDelta.y || e.pixelDelta.y * 4))
        }
        header: Rectangle {
            z: 2
            width: list.contentWidth
            height: Math.round(view.cellFont * 2.2)
            color: FiliTheme.backgroundDeep
            Row {
                x: FiliTheme.margin
                height: parent.height
                Repeater {
                    model: view.table.columns
                    Item {
                        id: head
                        required property int index
                        required property string modelData
                        width: view.widths[index] ?? 64
                        height: parent.height
                        Text {
                            anchors { fill: parent; leftMargin: FiliTheme.space3; rightMargin: FiliTheme.space3 }
                            verticalAlignment: Text.AlignVCenter
                            text: head.modelData + (view.sortColumn === head.index ? (view.ascending ? "  ↑" : "  ↓") : "")
                            elide: Text.ElideRight
                            textFormat: Text.PlainText
                            font.family: FiliTheme.font
                            font.pixelSize: view.cellFont
                            font.weight: FiliTheme.weightAccent
                            color: FiliTheme.text
                        }
                        Rectangle { anchors { right: parent.right; top: parent.top; bottom: parent.bottom; margins: 6 } width: 1; color: FiliTheme.border }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: view.sortBy(head.index) }
                    }
                }
            }
            Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: FiliTheme.border }
        }
        delegate: Rectangle {
            id: row
            required property int index
            required property var modelData
            readonly property bool selected: view.picked.includes(modelData[0])
            width: list.contentWidth
            height: Math.round(view.cellFont * 2)
            color: selected ? FiliTheme.selection : index % 2 ? FiliTheme.alpha(FiliTheme.text, 0.03) : "transparent"
            Row {
                x: FiliTheme.margin
                height: parent.height
                Repeater {
                    model: row.modelData[1]
                    Text {
                        required property int index
                        required property string modelData
                        width: view.widths[index] ?? 64
                        height: parent.height
                        leftPadding: FiliTheme.space3
                        rightPadding: FiliTheme.space3
                        verticalAlignment: Text.AlignVCenter
                        // Numbers to the right, like a spreadsheet
                        horizontalAlignment: /^\s*-?[\d\s]+([.,]\d+)?\s*%?\s*$/.test(modelData) ? Text.AlignRight : Text.AlignLeft
                        text: modelData.replace(/\n/g, " ⏎ ")
                        elide: Text.ElideRight
                        textFormat: Text.PlainText
                        font.family: FiliTheme.font
                        font.pixelSize: view.cellFont
                        color: FiliTheme.text
                    }
                }
            }
            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.LeftButton | Qt.RightButton
                onClicked: m => {
                    const i = row.modelData[0];
                    if (m.modifiers & Qt.ControlModifier)
                        view.picked = view.picked.includes(i) ? view.picked.filter(x => x !== i) : view.picked.concat([i]);
                    else if (m.modifiers & Qt.ShiftModifier && view.cursor >= 0) {
                        const a = Math.min(view.cursor, row.index), b = Math.max(view.cursor, row.index);
                        view.picked = view.shown.slice(a, b + 1).map(r => r[0]);
                    } else if (m.button === Qt.LeftButton || !row.selected)
                        view.picked = [i];
                    if (!(m.modifiers & Qt.ShiftModifier))
                        view.cursor = row.index;
                    if (m.button === Qt.RightButton) {
                        const p = mapToItem(null, m.x, m.y);
                        view.contextRequested(p.x, p.y);
                    }
                }
            }
        }
        footer: Text {
            width: list.width
            height: visible ? implicitHeight + 2 * FiliTheme.space3 : 0
            visible: view.table.total > view.table.rows.length
            leftPadding: FiliTheme.margin
            verticalAlignment: Text.AlignVCenter
            text: Fili.tr("The first %1 rows of %2 are shown").replace("%1", view.table.rows.length).replace("%2", view.table.total)
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeSmall
            color: FiliTheme.textSecondary
        }
    }
    FiliScrollBar {
        flick: list
        anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
    }
}
