// Pages of a paged document (PDF, EPUB, CBZ, XPS): one after the other (continuous), two side by side, or one at a time. The
// rows are laid out from the page sizes (no item per page): a ring of slots follows the scroll, each slot keeps its page while it
// is visible, so scrolling back and forth never draws a page twice (src/bridge.rs keeps the rendered pages). On a page: the
// pixels (PageView), the places found by the search, the selected text, the links; the Markup layer of the window on top.
// Mouse: drag selects text (double click a word, triple click a line, Ctrl + drag the text inside a rectangle), middle
// button or the Hand tool pans, Ctrl+wheel or a pinch zooms around the pointer.
import QtQuick
import Fili.Epreuve
import Fili.UI

Item {
    id: view
    required property var doc
    // Logical pixels per point, and how it follows the size of the view: "width", "page" or "" (a zoom of the user)
    property real zoom: 1
    property string fit: "width"
    // "continuous", "two" (side by side) or "single"
    property string layout: "continuous"
    // "select" (text), "hand" (pan) or a tool of the Markup bar (the window's markup layer handles those)
    property string tool: "select"
    // The page on screen (0-based) and the place found that is shown ({page, r}), from the window
    property int currentPage: 0
    property var currentHit: null
    // The markup layer drawn over each page (a Component with `page`, `zoom`, `pageWidth`, `pageHeight`), from the window
    property Component overlay: null
    readonly property real dpr: Window.window && Window.window.screen ? Window.window.screen.devicePixelRatio : 1
    readonly property var sizes: doc && doc.sizes !== "" ? JSON.parse(doc.sizes) : []
    readonly property int pageCount: sizes.length
    readonly property int gap: FiliTheme.space4
    // The tools that work on the text: a drag selects, and on release the selection is marked (highlight...)
    readonly property bool textTool: ["select", "highlight", "underline", "strike"].includes(tool)
    signal textMarked()
    signal linkActivated(string uri)
    signal pageClicked(int page)
    // A list field of a form: the window shows its choices
    signal fieldChoice(int page, var field, real x, real y)
    signal contextRequested(real x, real y)

    // ---- Rows -------------------------------------------------------------------------------------------------
    readonly property int perRow: layout === "two" ? 2 : 1
    readonly property int rowCount: layout === "single" ? (pageCount > 0 ? 1 : 0) : Math.ceil(pageCount / perRow)
    function pagesOf(row) {
        if (layout === "single")
            return [Math.max(0, Math.min(currentPage, pageCount - 1))];
        const first = row * perRow;
        return perRow === 2 && first + 1 < pageCount ? [first, first + 1] : [first];
    }
    function rowOf(page) { return layout === "single" ? 0 : Math.floor(page / perRow); }
    function pageW(p) { return sizes[p] ? sizes[p][0] : 612; }
    function pageH(p) { return sizes[p] ? sizes[p][1] : 792; }
    // Size of a row in points (pages side by side, a gap between them)
    function rowW(r) { const ps = pagesOf(r); return ps.reduce((a, p) => a + pageW(p), 0) + (ps.length - 1) * gap / Math.max(zoom, 0.01); }
    function rowH(r) { return pagesOf(r).reduce((a, p) => Math.max(a, pageH(p)), 0); }
    // Widest row in points: the width to fit
    readonly property real widest: {
        let w = 1;
        for (let r = 0; r < rowCount; r++) {
            const ps = pagesOf(r);
            w = Math.max(w, ps.reduce((a, p) => a + pageW(p), 0));
        }
        return w;
    }
    // Top of each row in pixels at the current zoom, and the total height
    readonly property var tops: {
        const t = [];
        let y = gap;
        for (let r = 0; r < rowCount; r++) {
            t.push(y);
            y += rowH(r) * zoom + gap;
        }
        t.push(y);
        return t;
    }
    readonly property real contentW: widest * zoom + (perRow - 1) * gap + 2 * gap

    // Zoom that fits the view, for the current fit mode
    function fitZoom(mode) {
        const w = Math.max(50, flick.width - 2 * gap - (perRow - 1) * gap);
        const zw = w / widest;
        if (mode === "width")
            return zw;
        const r = rowOf(currentPage);
        const zh = Math.max(50, flick.height - 2 * gap) / Math.max(1, rowH(r));
        return Math.min(zw, zh);
    }
    // A fit keeps the top of the view where it is (the page being read), not the point under the pointer
    function applyFit() {
        if (fit !== "" && pageCount > 0 && flick.width > 0 && flick.height > 0)
            zoomAt(fitZoom(fit), flick.width / 2, 0, true);
    }
    onWidthChanged: applyFit()
    onHeightChanged: if (fit === "page") applyFit()
    onLayoutChanged: { applyFit(); goTo(currentPage, 0); }
    onSizesChanged: applyFit()

    // Zoom keeping the point under (px, py) of the view in place (the centre without a point)
    function setZoom(z, keepFit) {
        zoomAt(z, flick.width / 2, flick.height / 3, keepFit);
    }
    function zoomAt(z, px, py, keepFit) {
        z = Math.max(0.05, Math.min(16, z));
        if (!keepFit)
            fit = "";
        if (Math.abs(z - zoom) < 1e-6)
            return;
        // The point of the document under the pointer, as (row, fraction of the row, x in points from the centre)
        const y = flick.contentY + py;
        const r = rowAt(y);
        const frac = r >= 0 ? (y - tops[r]) / Math.max(1, tops[r + 1] - tops[r]) : 0;
        const xPts = (flick.contentX + px - flick.contentWidth / 2) / zoom;
        zoom = z;
        if (r >= 0) {
            const ny = tops[r] + frac * (tops[r + 1] - tops[r]) - py;
            flick.contentY = Math.max(0, Math.min(ny, flick.contentHeight - flick.height));
        }
        const nx = xPts * zoom + flick.contentWidth / 2 - px;
        flick.contentX = Math.max(0, Math.min(nx, flick.contentWidth - flick.width));
    }

    // Row at a height of the content (binary search in the tops)
    function rowAt(y) {
        let lo = 0, hi = rowCount - 1;
        if (hi < 0)
            return -1;
        while (lo < hi) {
            const mid = (lo + hi + 1) >> 1;
            if (tops[mid] <= y) lo = mid; else hi = mid - 1;
        }
        return lo;
    }
    // Shows a page, `y` points from its top
    function goTo(page, y) {
        if (pageCount === 0)
            return;
        page = Math.max(0, Math.min(pageCount - 1, page));
        if (layout === "single") {
            currentPage = page;
            flick.contentY = Math.max(0, Math.min((y || 0) * zoom, flick.contentHeight - flick.height));
            return;
        }
        const r = rowOf(page);
        const top = tops[r] - gap + (y || 0) * zoom;
        flick.contentY = Math.max(0, Math.min(top, Math.max(0, flick.contentHeight - flick.height)));
        currentPage = page;
    }
    // Brings a box of a page (points) into view, if it is not already
    function reveal(page, r) {
        if (!r || page < 0)
            return;
        if (layout === "single" && currentPage !== page) {
            currentPage = page;
        }
        const row = rowOf(page);
        const top = tops[row] + r[1] * zoom, bottom = tops[row] + r[3] * zoom;
        if (top < flick.contentY || bottom > flick.contentY + flick.height)
            flick.contentY = Math.max(0, Math.min(top - flick.height / 3, flick.contentHeight - flick.height));
        // Horizontally, when the page is wider than the view
        const left = pageLeft(page) + r[0] * zoom, right = pageLeft(page) + r[2] * zoom;
        if (left < flick.contentX || right > flick.contentX + flick.width)
            flick.contentX = Math.max(0, Math.min(left - flick.width / 3, flick.contentWidth - flick.width));
    }
    // Left of a page in the content
    function pageLeft(page) {
        const row = rowOf(page), ps = pagesOf(row);
        const w = ps.reduce((a, p) => a + pageW(p) * zoom, 0) + (ps.length - 1) * gap;
        let x = (flick.contentWidth - w) / 2;
        for (const p of ps) {
            if (p === page)
                return x;
            x += pageW(p) * zoom + gap;
        }
        return x;
    }
    function nextPage() {
        if (layout === "single") currentPage = Math.min(pageCount - 1, currentPage + 1);
        else goTo(Math.min(pageCount - 1, (rowOf(currentPage) + 1) * perRow), 0);
    }
    function prevPage() {
        if (layout === "single") currentPage = Math.max(0, currentPage - 1);
        else goTo(Math.max(0, (rowOf(currentPage) - 1) * perRow), 0);
    }
    // Scrolls one screen (Space, Page Down); in single page mode, past the bottom goes to the next page
    function scrollScreen(dir) {
        const max = Math.max(0, flick.contentHeight - flick.height);
        if (layout === "single" && ((dir > 0 && flick.contentY >= max - 1) || (dir < 0 && flick.contentY <= 1))) {
            dir > 0 ? nextPage() : prevPage();
            flick.contentY = dir > 0 ? 0 : Math.max(0, flick.contentHeight - flick.height);
            return;
        }
        flick.contentY = Math.max(0, Math.min(max, flick.contentY + dir * (flick.height - 40)));
    }
    function scrollBy(dx, dy) {
        flick.contentX = Math.max(0, Math.min(Math.max(0, flick.contentWidth - flick.width), flick.contentX + dx));
        flick.contentY = Math.max(0, Math.min(Math.max(0, flick.contentHeight - flick.height), flick.contentY + dy));
    }

    // The page whose row is under the upper third of the view
    function updateCurrent() {
        if (layout === "single" || rowCount === 0)
            return;
        const r = rowAt(flick.contentY + flick.height / 3);
        if (r >= 0) {
            const ps = pagesOf(r);
            if (!ps.includes(currentPage))
                currentPage = ps[0];
        }
    }

    // ---- Selection --------------------------------------------------------------------------------------------
    property var anchor: null    // {page, x, y} in points where the drag started
    // Ctrl + drag: block selection, the text inside a rectangle of the anchor's page (blockEnd: its other corner, points)
    property bool blockMode: false
    property var blockEnd: null
    property Item blockPage: null
    function extendBlock(x, y) {
        view.blockEnd = { x: x, y: y };
        view.doc.selectBlock(view.anchor.page, view.anchor.x, view.anchor.y, x, y);
    }
    property int clicks: 0
    property var lastPress: null
    Timer { id: clickTimer; interval: 400; onTriggered: view.clicks = 0 }

    Rectangle {
        anchors.fill: parent
        color: FiliTheme.backgroundDeep
    }

    Flickable {
        id: flick
        anchors.fill: parent
        clip: true
        contentWidth: Math.max(width, view.contentW)
        contentHeight: view.layout === "single" ? Math.max(height, view.rowH(0) * view.zoom + 2 * view.gap) : view.tops[view.rowCount] ?? 0
        boundsBehavior: Flickable.StopAtBounds
        flickableDirection: Flickable.HorizontalAndVerticalFlick
        // Dragging the content is for the Hand tool and the middle button; a plain drag selects text
        interactive: view.tool === "hand"
        onContentYChanged: view.updateCurrent()
        onHeightChanged: view.updateCurrent()
        KineticScroll { acceptedModifiers: Qt.NoModifier }
        // Ctrl+wheel zooms around the pointer; Shift+wheel scrolls sideways
        WheelHandler {
            acceptedModifiers: Qt.ControlModifier
            target: null
            onWheel: e => {
                const d = e.angleDelta.y !== 0 ? e.angleDelta.y : e.pixelDelta.y * 4;
                const p = flick.mapFromItem(flick.contentItem, e.x, e.y);
                view.zoomAt(view.zoom * Math.pow(1.0015, d), p.x, p.y, false);
            }
        }
        WheelHandler {
            acceptedModifiers: Qt.ShiftModifier
            target: null
            onWheel: e => view.scrollBy(-(e.angleDelta.y || e.angleDelta.x), 0)
        }
        PinchHandler {
            target: null
            property real start: 1
            onActiveChanged: if (active) start = view.zoom
            onActiveScaleChanged: {
                const p = flick.mapFromItem(flick.contentItem, centroid.position.x, centroid.position.y);
                view.zoomAt(start * activeScale, p.x, p.y, false);
            }
        }
        // Middle button: pan whatever the tool
        DragHandler {
            acceptedButtons: Qt.MiddleButton
            target: null
            property real sx: 0
            property real sy: 0
            onActiveChanged: if (active) { sx = flick.contentX; sy = flick.contentY; }
            onTranslationChanged: {
                flick.contentX = Math.max(0, Math.min(flick.contentWidth - flick.width, sx - translation.x));
                flick.contentY = Math.max(0, Math.min(flick.contentHeight - flick.height, sy - translation.y));
            }
        }

        // The ring of slots: enough for the rows a screen can show at the smallest zoom, plus one before and one after
        readonly property int firstRow: view.layout === "single" ? 0 : Math.max(0, view.rowAt(contentY) - 1)
        readonly property int slots: view.layout === "single" ? 1 : Math.min(view.rowCount, Math.max(3, Math.ceil(height / Math.max(40, (view.tops[1] ?? 100) - (view.tops[0] ?? 0))) + 3))
        Repeater {
            model: flick.slots
            Item {
                id: slot
                required property int index
                // The row of this slot: the one of the visible range that falls on it in the ring
                readonly property int row: flick.firstRow + (((index - flick.firstRow) % flick.slots) + flick.slots) % flick.slots
                readonly property bool live: row < view.rowCount
                visible: live
                y: view.layout === "single" ? view.gap : (view.tops[row] ?? 0)
                width: flick.contentWidth
                height: view.rowH(row) * view.zoom
                readonly property var pages: live ? view.pagesOf(row) : []
                readonly property real rowWidth: pages.reduce((a, p) => a + view.pageW(p) * view.zoom, 0) + (pages.length - 1) * view.gap
                Repeater {
                    model: slot.pages.length
                    Item {
                        id: pageItem
                        required property int index
                        readonly property int page: slot.pages[index] ?? 0
                        x: (slot.width - slot.rowWidth) / 2 + (index === 1 ? view.pageW(slot.pages[0]) * view.zoom + view.gap : 0)
                        width: view.pageW(page) * view.zoom
                        height: view.pageH(page) * view.zoom
                        // Page and its edge
                        Rectangle {
                            anchors.fill: parent
                            anchors.margins: -1
                            color: "#ffffff"
                            border.width: 1
                            border.color: FiliTheme.border
                        }
                        PageView {
                            id: pv
                            anchors.fill: parent
                            // The visible part of the page in its own pixels: only that is drawn sharp at a big zoom
                            readonly property real vx: flick.contentX - slot.x - pageItem.x
                            readonly property real vy: flick.contentY - slot.y - pageItem.y
                            readonly property var key: [view.doc ? view.doc.docId : 0, pageItem.page, view.zoom, view.dpr, view.doc ? view.doc.revision : 0, Math.round(vx / 64), Math.round(vy / 64), flick.width, flick.height, width, height]
                            onKeyChanged: show(key[0], key[1], key[2], key[3], key[4], vx, vy, flick.width, flick.height, false)
                            Component.onCompleted: show(key[0], key[1], key[2], key[3], key[4], vx, vy, flick.width, flick.height, false)
                        }
                        // Places found by the search; the one shown is stronger
                        Repeater {
                            model: view.doc && view.doc.searchRev >= 0 ? JSON.parse(view.doc.hitsOn(pageItem.page)) : []
                            Repeater {
                                id: place
                                required property var modelData
                                required property int index
                                readonly property bool current: view.currentHit !== null && view.currentHit.page === pageItem.page && JSON.stringify(view.currentHit.r) === JSON.stringify(modelData[0])
                                model: modelData
                                Rectangle {
                                    required property var modelData
                                    x: modelData[0] * view.zoom - 1
                                    y: modelData[1] * view.zoom - 1
                                    width: (modelData[2] - modelData[0]) * view.zoom + 2
                                    height: (modelData[3] - modelData[1]) * view.zoom + 2
                                    radius: FiliTheme.radiusMark
                                    color: FiliTheme.alpha(FiliTheme.warning, place.current ? 0.55 : 0.28)
                                    border.width: place.current ? 1 : 0
                                    border.color: FiliTheme.warning
                                }
                            }
                        }
                        // The selected text
                        Repeater {
                            model: view.doc && view.doc.selectionRev >= 0 ? JSON.parse(view.doc.selectionOn(pageItem.page)) : []
                            Rectangle {
                                required property var modelData
                                x: modelData[0] * view.zoom
                                y: modelData[1] * view.zoom
                                width: (modelData[2] - modelData[0]) * view.zoom
                                height: (modelData[3] - modelData[1]) * view.zoom
                                color: FiliTheme.alpha(FiliTheme.accentColor, 0.35)
                            }
                        }
                        // Links and form fields: read when the pointer first comes over the page
                        property var links: []
                        property var fields: []
                        property bool linksRead: false
                        onPageChanged: { links = []; fields = []; linksRead = false; }
                        function readLinks() {
                            if (linksRead || !view.doc)
                                return;
                            linksRead = true;
                            links = JSON.parse(view.doc.linksOn(page));
                            fields = view.doc.pdf ? JSON.parse(view.doc.fieldsOn(page)) : [];
                        }
                        Connections {
                            target: view.doc
                            function onRevisionChanged() { pageItem.linksRead = false; if (hoverWatch.hovered) pageItem.readLinks(); }
                        }
                        HoverHandler { id: hoverWatch; onHoveredChanged: if (hovered) pageItem.readLinks() }
                        // Form fields: a text field is edited in place, a box ticked, a list chosen from a menu
                        Repeater {
                            model: pageItem.fields
                            Item {
                                id: field
                                required property var modelData
                                x: modelData.r[0] * view.zoom
                                y: modelData.r[1] * view.zoom
                                width: (modelData.r[2] - modelData.r[0]) * view.zoom
                                height: (modelData.r[3] - modelData.r[1]) * view.zoom
                                z: 4
                                visible: view.textTool && modelData.kind >= 2 && modelData.kind !== 6
                                Rectangle {
                                    anchors.fill: parent
                                    color: fieldArea.containsMouse || fieldEdit.activeFocus ? FiliTheme.alpha(FiliTheme.accentColor, 0.18) : "transparent"
                                    border.width: fieldArea.containsMouse || fieldEdit.activeFocus ? 1 : 0
                                    border.color: FiliTheme.accentColor
                                }
                                TextInput {
                                    id: fieldEdit
                                    visible: activeFocus
                                    anchors { fill: parent; leftMargin: 2; rightMargin: 2 }
                                    verticalAlignment: TextInput.AlignVCenter
                                    clip: true
                                    font.pixelSize: Math.max(8, Math.min(parent.height * 0.7, 12 * view.zoom))
                                    color: "#000000"
                                    selectByMouse: true
                                    onAccepted: { view.doc.setField(pageItem.page, field.modelData.index, text, false); view.forceActiveFocus(); }
                                    onActiveFocusChanged: if (!activeFocus && text !== field.modelData.value) view.doc.setField(pageItem.page, field.modelData.index, text, false)
                                    Keys.onEscapePressed: { text = field.modelData.value; view.forceActiveFocus(); }
                                }
                                MouseArea {
                                    id: fieldArea
                                    anchors.fill: parent
                                    visible: !fieldEdit.activeFocus
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: {
                                        const k = field.modelData.kind;
                                        if (k === 7) {
                                            fieldEdit.text = field.modelData.value;
                                            fieldEdit.forceActiveFocus();
                                            fieldEdit.selectAll();
                                        } else if (k === 2 || k === 5)
                                            view.doc.setField(pageItem.page, field.modelData.index, "", true);
                                        else if (k === 3 || k === 4) {
                                            const p = mapToItem(null, 0, height);
                                            view.fieldChoice(pageItem.page, field.modelData, p.x, p.y);
                                        }
                                    }
                                }
                            }
                        }
                        Repeater {
                            model: pageItem.links
                            MouseArea {
                                required property var modelData
                                x: modelData.r[0] * view.zoom
                                y: modelData.r[1] * view.zoom
                                width: (modelData.r[2] - modelData.r[0]) * view.zoom
                                height: (modelData.r[3] - modelData.r[1]) * view.zoom
                                z: 2
                                visible: view.tool === "select" || view.tool === "hand"
                                cursorShape: Qt.PointingHandCursor
                                hoverEnabled: true
                                onClicked: {
                                    if (modelData.page >= 0)
                                        view.goTo(modelData.page, modelData.y);
                                    else if (modelData.uri !== "")
                                        view.linkActivated(modelData.uri);
                                }
                            }
                        }
                        // The rectangle of a block selection being drawn (Ctrl + drag)
                        Rectangle {
                            z: 2
                            readonly property var a: view.anchor
                            readonly property var b: view.blockEnd
                            visible: view.blockMode && b !== null && a !== null && a.page === pageItem.page
                            x: visible ? Math.min(a.x, b.x) * view.zoom : 0
                            y: visible ? Math.min(a.y, b.y) * view.zoom : 0
                            width: visible ? Math.abs(b.x - a.x) * view.zoom : 0
                            height: visible ? Math.abs(b.y - a.y) * view.zoom : 0
                            color: "transparent"
                            border.width: 1
                            border.color: FiliTheme.textSecondary
                        }
                        // Selection of text with the mouse (Ctrl + drag: a block, the text inside the rectangle)
                        MouseArea {
                            anchors.fill: parent
                            z: 1
                            enabled: view.textTool
                            hoverEnabled: true
                            cursorShape: Qt.IBeamCursor
                            acceptedButtons: Qt.LeftButton | Qt.RightButton
                            onEntered: pageItem.readLinks()
                            onPressed: m => {
                                if (m.button === Qt.RightButton)
                                    return;
                                view.forceActiveFocus();
                                view.pageClicked(pageItem.page);
                                const x = m.x / view.zoom, y = m.y / view.zoom;
                                // A double or triple click is a second press at the same place, soon after: elsewhere it
                                // starts a new selection (a drag right after a click must not be taken for a double click)
                                const again = clickTimer.running && view.lastPress && view.lastPress.page === pageItem.page
                                    && Math.abs(view.lastPress.x - m.x) < 5 && Math.abs(view.lastPress.y - m.y) < 5;
                                view.clicks = again ? view.clicks + 1 : 1;
                                view.lastPress = { page: pageItem.page, x: m.x, y: m.y };
                                clickTimer.restart();
                                view.blockMode = false;
                                view.blockEnd = null;
                                if (m.modifiers & Qt.ControlModifier) {
                                    view.clicks = 1;
                                    view.blockMode = true;
                                    view.blockPage = pageItem;
                                    view.anchor = { page: pageItem.page, x: x, y: y };
                                    view.doc.clearSelection();
                                    return;
                                }
                                if (m.modifiers & Qt.ShiftModifier && view.anchor) {
                                    view.doc.select(view.anchor.page, view.anchor.x, view.anchor.y, pageItem.page, x, y, 0);
                                    return;
                                }
                                view.anchor = { page: pageItem.page, x: x, y: y };
                                if (view.clicks >= 2)
                                    view.doc.select(pageItem.page, x, y, pageItem.page, x, y, view.clicks >= 3 ? 2 : 1);
                                else
                                    view.doc.clearSelection();
                            }
                            onPositionChanged: m => {
                                if (!pressed || !view.anchor || view.clicks > 1)
                                    return;
                                if (view.blockMode) {
                                    // The rectangle stays on the page where it started
                                    view.extendBlock(m.x / view.zoom, m.y / view.zoom);
                                    const e = mapToItem(flick, m.x, m.y);
                                    autoScroll.at = e;
                                    autoScroll.dy = e.y < 30 ? -20 : e.y > flick.height - 30 ? 20 : 0;
                                    return;
                                }
                                // The pointer may be over another page of the row or the next rows: find the page under it
                                const p = mapToItem(flick.contentItem, m.x, m.y);
                                const hit = view.pageAtContent(p.x, p.y);
                                if (hit)
                                    view.doc.select(view.anchor.page, view.anchor.x, view.anchor.y, hit.page, hit.x, hit.y, 0);
                                // Near the edges, the view scrolls along (and the selection with it, the pointer held still)
                                const q = mapToItem(flick, m.x, m.y);
                                autoScroll.at = q;
                                autoScroll.dy = q.y < 30 ? -20 : q.y > flick.height - 30 ? 20 : 0;
                            }
                            onReleased: {
                                autoScroll.dy = 0;
                                view.blockEnd = null;
                                if (view.tool !== "select" && view.doc.selectedText !== "")
                                    view.textMarked();
                            }
                            onClicked: m => {
                                if (m.button === Qt.RightButton) {
                                    const p = mapToItem(null, m.x, m.y);
                                    view.contextRequested(p.x, p.y);
                                }
                            }
                        }
                        // The window's markup layer (annotations being drawn)
                        Loader {
                            anchors.fill: parent
                            z: 3
                            active: view.overlay !== null && !view.textTool && view.tool !== "hand"
                            sourceComponent: view.overlay
                            onLoaded: {
                                item.page = Qt.binding(() => pageItem.page);
                                item.zoom = Qt.binding(() => view.zoom);
                            }
                        }
                    }
                }
            }
        }
    }
    // The pointer held at the bottom (dy > 0) or top edge of the view while selecting, without a mouse (ctl mark, tests)
    function holdAtEdge(dy) {
        autoScroll.at = Qt.point(flick.width / 2, dy > 0 ? flick.height - 5 : 5);
        autoScroll.dy = dy;
    }
    // Scrolls while a selection is dragged at the edge of the view, then extends the selection to the text now under the
    // pointer (`at`, in the view's coordinates): the mouse need not move for the selection to follow
    Timer {
        id: autoScroll
        property real dy: 0
        property point at
        interval: 30
        repeat: true
        running: dy !== 0
        onTriggered: {
            view.scrollBy(0, dy);
            if (!view.anchor || !view.doc)
                return;
            if (view.blockMode) {
                if (view.blockPage && view.blockEnd) {
                    const b = flick.mapToItem(view.blockPage, at.x, Math.max(0, Math.min(flick.height - 1, at.y)));
                    view.extendBlock(b.x / view.zoom, b.y / view.zoom);
                }
                return;
            }
            const p = flick.mapToItem(flick.contentItem, at.x, Math.max(0, Math.min(flick.height - 1, at.y)));
            const hit = view.pageAtContent(p.x, p.y);
            if (hit)
                view.doc.select(view.anchor.page, view.anchor.x, view.anchor.y, hit.page, hit.x, hit.y, 0);
        }
    }
    // The page under a point of the content, with the point in its points
    function pageAtContent(cx, cy) {
        if (layout === "single") {
            const p = currentPage;
            const left = pageLeft(p);
            return { page: p, x: (cx - left) / zoom, y: (cy - gap) / zoom };
        }
        const r = rowAt(cy);
        if (r < 0)
            return null;
        const ps = pagesOf(r);
        let page = ps[0];
        for (const p of ps)
            if (cx >= pageLeft(p))
                page = p;
        return { page: page, x: (cx - pageLeft(page)) / zoom, y: (cy - tops[r]) / zoom };
    }

    FiliScrollBar {
        flick: flick
        anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
    }

    // Nothing to show: a locked document asks for its password in the window
    Text {
        anchors.centerIn: parent
        visible: view.doc !== null && view.doc.error !== ""
        width: Math.min(parent.width - 2 * FiliTheme.margin, 480)
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        text: view.doc ? view.doc.error : ""
        font.family: FiliTheme.font
        font.pixelSize: FiliTheme.size
        color: FiliTheme.danger
    }
}
