// A picture: drawn by Qt's image plugins (PNG, JPEG, GIF and WebP animated, TIFF, AVIF, HEIC, JPEG XL, SVG...), turned by its
// EXIF orientation. Fit to the view by default (never enlarged), Ctrl+wheel or a pinch zooms around the pointer, drag pans.
// A big photo is decoded at the size it is shown (sourceSize), not at its full size, until a zoom asks for more.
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
