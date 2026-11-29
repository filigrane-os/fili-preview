// A picture: drawn by Qt's image plugins (PNG, JPEG, GIF and WebP animated, TIFF, AVIF, HEIC, JPEG XL, SVG...), turned by its
// EXIF orientation. Fit to the view by default (never enlarged), Ctrl+wheel or a pinch zooms around the pointer, drag pans.
// A big photo is decoded at the size it is shown (sourceSize), not at its full size, until a zoom asks for more.
// Its text can be selected in place, like Live Text: the first drag on the picture (or Select All) has tesseract read its words
// once (src/ocr.rs, cached), then a drag over words selects them and Copy copies them; a drag elsewhere still pans.
import QtQuick
import Fili.Epreuve
import Fili.UI

Item {
    id: view
    required property var doc
    // Logical pixels per pixel of the picture; "page" fits it (never above 1), "" is a zoom of the user
    property real zoom: 1
    property string fit: "page"
    property string tool: "hand"
    property int currentPage: 0
    readonly property int pageCount: 1
    readonly property real dpr: Window.window && Window.window.screen ? Window.window.screen.devicePixelRatio : 1
    // Size of the picture in pixels (after its EXIF orientation): known from its header, else from the first decode
    readonly property var header: doc ? JSON.parse(Fili.imageSize(doc.display)) : [0, 0]
    readonly property real nativeW: header[0] > 0 ? header[0] : still.implicitWidth / Math.max(1, still.decodeScale)
    readonly property real nativeH: header[1] > 0 ? header[1] : still.implicitHeight / Math.max(1, still.decodeScale)
    readonly property bool animated: doc !== null && /\.(gif|webp|apng)$/i.test(doc.path)
    readonly property bool ready: (animated ? anim.status : still.status) === Image.Ready
    readonly property bool failed: (animated ? anim.status : still.status) === Image.Error
    // The markup layer drawn over the picture (a Component with `page`, `zoom`), from the window
    property Component overlay: null
    // The item that holds the picture at its shown size (the window grabs it to export the markup)
    readonly property Item canvas: picture
    // The window is grabbing the picture with its markup: the checkerboard of transparency stays out of it
    property bool grabbing: false
    // The picture is ready again after a change of zoom (the window waits for it before grabbing the markup)
    readonly property bool settled: ready && (animated || still.sourceSize.width === 0 || Math.abs(still.implicitWidth - (still.sourceSize.width > 0 ? still.sourceSize.width : view.nativeW)) < 2)
    signal contextRequested(real x, real y)

    // ---- Text of the picture ------------------------------------------------------------------------------------------
    // "" not read yet, "reading", "ready", "none" (no tesseract, or a picture without text), and the words: [{t, r, l}]
    property string textState: ""
    property var words: []
    property int wordsRun: -1
    property int selA: -1
    property int selB: -1
    readonly property int selFrom: Math.min(selA, selB)
    readonly property int selTo: Math.max(selA, selB)
    readonly property string selectedText: {
        if (selA < 0 || selB < 0)
            return "";
        let out = "";
        for (let i = selFrom; i <= selTo && i < words.length; i++)
            out += (i > selFrom ? (words[i].l !== words[i - 1].l ? "\n" : " ") : "") + words[i].t;
        return out;
    }
    // The boxes of the selected words, a line of words as one box
    readonly property var selRects: {
        const out = [];
        for (let i = selFrom; i >= 0 && i <= selTo && i < words.length; i++) {
            const r = words[i].r, last = out[out.length - 1];
            if (last && last.l === words[i].l)
                last.r = [Math.min(last.r[0], r[0]), Math.min(last.r[1], r[1]), Math.max(last.r[2], r[2]), Math.max(last.r[3], r[3])];
            else
                out.push({ l: words[i].l, r: r.slice() });
        }
        return out;
    }
    function readText() {
        if (textState !== "" || !doc)
            return;
        const info = JSON.parse(Fili.ocrInfo());
        if (!info.program) {
            textState = "none";
            return;
        }
        textState = "reading";
        const langs = Fili.uiState("ocr_languages") !== "" ? Fili.uiState("ocr_languages") : info.default;
        wordsRun = doc.readWords(langs);
    }
    // The word at a point in pixels of the picture (a few pixels around it count); `nearest`: the closest word anyway
    function wordAt(x, y, nearest) {
        let best = -1, bestD = nearest ? Infinity : 4 / Math.max(0.05, zoom);
        for (let i = 0; i < words.length; i++) {
            const r = words[i].r;
            const dx = Math.max(r[0] - x, 0, x - r[2]), dy = Math.max(r[1] - y, 0, y - r[3]);
            // Rows count more than columns: the word of the line under the pointer wins
            const d = dx + dy * 3;
            if (d < bestD || (d === 0 && bestD === 0 && best < 0)) {
                best = i;
                bestD = d;
            }
        }
        return best;
    }
    // Select All before the words are read: done when they arrive
    property bool pendingAll: false
    function selectAllText() {
        readText();
        pendingAll = textState === "reading";
        if (words.length > 0) {
            selA = 0;
            selB = words.length - 1;
        }
    }
    function clearTextSelection() { selA = -1; selB = -1; }
    function copyText() { if (selectedText !== "") Fili.copyText(selectedText); }
    Connections {
        target: view.doc
        function onWordsRead(run, json) {
            if (run !== view.wordsRun)
                return;
            const r = JSON.parse(json);
            view.words = r.ok ? r.words : [];
            view.textState = view.words.length > 0 ? "ready" : "none";
            if (view.pendingAll) {
                view.pendingAll = false;
                view.selectAllText();
            }
            if (!r.ok)
                console.warn("text of the picture: " + r.error);
        }
        function onChanged() {
            // Another picture or a new version: its words are read again when asked
            if (view.doc && view.doc.display !== view.readFrom) {
                view.readFrom = view.doc.display;
                view.textState = "";
                view.words = [];
                view.clearTextSelection();
            }
        }
    }
    property string readFrom: doc ? doc.display : ""

    function fitZoom() {
        if (nativeW <= 0 || nativeH <= 0)
            return 1;
        return Math.min(1, (flick.width - 2 * FiliTheme.space4) / nativeW, (flick.height - 2 * FiliTheme.space4) / nativeH);
    }
    function applyFit() {
        if (fit !== "" && flick.width > 0 && flick.height > 0)
            setZoom(fit === "width" ? Math.min(1, (flick.width - 2 * FiliTheme.space4) / Math.max(1, nativeW)) : fitZoom(), true);
    }
    onWidthChanged: applyFit()
    onHeightChanged: applyFit()
    onNativeWChanged: applyFit()
    function setZoom(z, keepFit) { zoomAt(z, flick.width / 2, flick.height / 2, keepFit); }
    function zoomAt(z, px, py, keepFit) {
        z = Math.max(0.02, Math.min(32, z));
        if (!keepFit)
            fit = "";
        const old = zoom;
        // The pixel under the pointer stays under it
        const ix = (flick.contentX + px - picture.x) / old, iy = (flick.contentY + py - picture.y) / old;
        zoom = z;
        flick.contentX = Math.max(0, Math.min(ix * z + picture.x - px, flick.contentWidth - flick.width));
        flick.contentY = Math.max(0, Math.min(iy * z + picture.y - py, flick.contentHeight - flick.height));
    }
    function scrollBy(dx, dy) {
        flick.contentX = Math.max(0, Math.min(Math.max(0, flick.contentWidth - flick.width), flick.contentX + dx));
        flick.contentY = Math.max(0, Math.min(Math.max(0, flick.contentHeight - flick.height), flick.contentY + dy));
    }
    function goTo(page, y) {}
    function nextPage() {}
    function prevPage() {}
    function scrollScreen(dir) { scrollBy(0, dir * (flick.height - 40)); }
    // A point of the view in pixels of the picture
    function toImage(x, y) {
        const p = picture.mapFromItem(view, x, y);
        return Qt.point(p.x / zoom, p.y / zoom);
    }

    Rectangle {
        anchors.fill: parent
        color: FiliTheme.backgroundDeep
    }
    Flickable {
        id: flick
        anchors.fill: parent
        clip: true
        contentWidth: Math.max(width, view.nativeW * view.zoom + 2 * FiliTheme.space4)
        contentHeight: Math.max(height, view.nativeH * view.zoom + 2 * FiliTheme.space4)
        boundsBehavior: Flickable.StopAtBounds
        flickableDirection: Flickable.HorizontalAndVerticalFlick
        interactive: view.tool === "hand"
        KineticScroll { acceptedModifiers: Qt.NoModifier }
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
        Item {
            id: picture
            x: (flick.contentWidth - width) / 2
            y: (flick.contentHeight - height) / 2
            width: view.nativeW * view.zoom
            height: view.nativeH * view.zoom
            // Transparency shows on a checkerboard
            Canvas {
                anchors.fill: parent
                visible: view.ready && !view.grabbing
                onPaint: {
                    const c = getContext("2d");
                    for (let y = 0; y < height; y += 10)
                        for (let x = 0; x < width; x += 10) {
                            c.fillStyle = ((x + y) / 10) % 2 === 0 ? "#c8c8c8" : "#9c9c9c";
                            c.fillRect(x, y, 10, 10);
                        }
                }
                onWidthChanged: requestPaint()
                onHeightChanged: requestPaint()
            }
            Image {
                id: still
                anchors.fill: parent
                visible: !view.animated
                asynchronous: true
                autoTransform: true
                cache: false
                smooth: view.zoom < 2
                mipmap: view.zoom < 0.5
                source: view.doc && !view.animated ? Fili.url(view.doc.display) + "#" + view.doc.revision : ""
                // Decoded at the size shown, by steps of 512 pixels, never above the picture's own size
                readonly property real wanted: Math.ceil(view.nativeW * view.zoom * view.dpr / 512) * 512
                readonly property real decodeScale: view.header[0] > 0 && wanted < view.header[0] ? view.header[0] / wanted : 1
                sourceSize: view.header[0] > 0 && wanted < view.header[0] ? Qt.size(wanted, 0) : undefined
                fillMode: Image.Stretch
            }
            AnimatedImage {
                id: anim
                anchors.fill: parent
                visible: view.animated
                cache: false
                smooth: view.zoom < 2
                source: view.doc && view.animated ? Fili.url(view.doc.display) + "#" + view.doc.revision : ""
                playing: view.visible
            }
            // The selected words
            Repeater {
                model: view.selRects
                Rectangle {
                    required property var modelData
                    x: modelData.r[0] * view.zoom - 2
                    y: modelData.r[1] * view.zoom - 2
                    width: (modelData.r[2] - modelData.r[0]) * view.zoom + 4
                    height: (modelData.r[3] - modelData.r[1]) * view.zoom + 4
                    radius: 2
                    color: FiliTheme.alpha(FiliTheme.accentColor, 0.32)
                }
            }
            // Selecting the text of the picture: a press on a word starts it (the words are read at the first press), a press
            // elsewhere goes to the view, which pans
            MouseArea {
                id: textArea
                anchors.fill: parent
                enabled: view.tool === "hand" && !view.animated
                hoverEnabled: true
                preventStealing: true
                acceptedButtons: Qt.LeftButton
                property bool overWord: false
                cursorShape: overWord || pressed ? Qt.IBeamCursor : Qt.ArrowCursor
                onPositionChanged: m => {
                    const p = Qt.point(m.x / view.zoom, m.y / view.zoom);
                    if (pressed) {
                        const i = view.wordAt(p.x, p.y, true);
                        if (i >= 0)
                            view.selB = i;
                    } else
                        overWord = view.textState === "ready" && view.wordAt(p.x, p.y, false) >= 0;
                }
                onPressed: m => {
                    view.forceActiveFocus();
                    const i = view.textState === "ready" ? view.wordAt(m.x / view.zoom, m.y / view.zoom, false) : -1;
                    if (i < 0) {
                        view.clearTextSelection();
                        view.readText();
                        m.accepted = false;
                        return;
                    }
                    if (m.modifiers & Qt.ShiftModifier && view.selA >= 0)
                        view.selB = i;
                    else {
                        view.selA = i;
                        view.selB = i;
                    }
                }
                onDoubleClicked: m => {
                    // The whole line of the word
                    const i = view.wordAt(m.x / view.zoom, m.y / view.zoom, false);
                    if (i < 0)
                        return;
                    let a = i, b = i;
                    while (a > 0 && view.words[a - 1].l === view.words[i].l) a--;
                    while (b < view.words.length - 1 && view.words[b + 1].l === view.words[i].l) b++;
                    view.selA = a;
                    view.selB = b;
                }
            }
            Loader {
                anchors.fill: parent
                active: view.overlay !== null
                sourceComponent: view.overlay
                onLoaded: {
                    item.page = 0;
                    item.zoom = Qt.binding(() => view.zoom);
                }
            }
            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.RightButton
                onClicked: m => {
                    const p = mapToItem(null, m.x, m.y);
                    view.contextRequested(p.x, p.y);
                }
            }
        }
    }
    FiliScrollBar {
        flick: flick
        anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
    }
    // What the text reading is doing, at the bottom of the view
    Rectangle {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: FiliTheme.space4 }
        visible: view.textState === "reading" || noText.running
        width: hint.implicitWidth + 2 * FiliTheme.space3
        height: hint.implicitHeight + 2 * FiliTheme.space2
        radius: height / 2
        color: FiliTheme.alpha(FiliTheme.backgroundDeep, 0.9)
        border.width: 1
        border.color: FiliTheme.border
        Text {
            id: hint
            anchors.centerIn: parent
            text: view.textState === "reading" ? Fili.tr("Reading the text of the picture…") : Fili.tr("No text found in this picture")
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeSmall
            color: FiliTheme.textSecondary
        }
    }
    Timer { id: noText; interval: 2500 }
    onTextStateChanged: if (textState === "none" && JSON.parse(Fili.ocrInfo()).program) noText.restart()
    Column {
        anchors.centerIn: parent
        visible: view.failed
        spacing: FiliTheme.space2
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Fili.tr("This picture cannot be read")
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeTitle
            color: FiliTheme.textSecondary
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Fili.tr("Its format may need an image plugin (qt6-imageformats, kf6-kimageformats)")
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.muted
        }
    }
}
