// The markup of a picture: arrows, shapes, pen strokes, text and numbered steps drawn over it (kept as shapes in pixels of
// the picture until it is saved, copied or exported: then the window grabs the picture with them at its own size), and the
// tools that change the pixels themselves (blur, pixelate, crop: an area dragged, then src/imageops.rs).
import QtQuick
import Fili.Epreuve
import Fili.UI

Item {
    id: m
    required property var host
    property int page: 0
    property real zoom: 1
    readonly property string tool: host.markupTool
    readonly property var marks: host.view ? host.view.marks : []
    readonly property bool active: host.markupOn && tool !== "hand"
    property var pts: []
    property bool drawing: false
    onToolChanged: placer.commit()
    // A click of the Text tool: on a text block already there it opens again, with its font, size and colour; elsewhere a new one
    function clickText(p) {
        // On a text already there: it opens again, with its font, size and colour
        const i = m.marks.findIndex(k => k.kind === "text" && p.x >= k.pts[0].x && p.x <= k.pts[0].x + (k.w || 0) && p.y >= k.pts[0].y && p.y <= k.pts[0].y + (k.h || 0));
        if (i >= 0) {
            const k = m.marks[i];
            m.host.imageFont = k.family || "Jost";
            m.host.imageTextSize = k.size;
            m.host.markupColor = k.color;
            m.host.textAlign = k.align || 0;
            m.host.view.marks = m.marks.filter((_, j) => j !== i);
            placer.startWith(Qt.point(k.pts[0].x, k.pts[0].y), k.text);
        } else
            placer.start(p);
    }
    Connections {
        target: m.host
        function onTextRequested(page, x, y) { if (true) m.clickText(Qt.point(x, y)); }
        function onMarkHeld(pts) {
            m.pts = pts;
            m.drawing = pts.length > 1;
            canvas.requestPaint();
        }
    }

    // Text tool: typed in place, in the font and weight the markup is drawn with
    TextPlacer {
        id: placer
        z: 2
        host: m.host
        zoom: m.zoom
        size: m.host.imageTextSize
        color: m.host.markupColor
        family: m.host.imageFont
        align: m.host.textAlign
        weight: Font.DemiBold
        pad: 0
        onCommitted: (text, w, h) => m.host.addImageMark({ kind: "text", pts: [{ x: at.x, y: at.y }], text: text, color: m.host.markupColor, width: m.host.markupWidth, size: size, family: family, align: align, w: w, h: h, line: h / Math.max(1, text.split("\n").length) })
    }
    onMarksChanged: canvas.requestPaint()
    onZoomChanged: canvas.requestPaint()

    function drawMark(c, k, z) {
        const p = k.pts, a = p[0], b = p[p.length - 1];
        c.lineWidth = k.width * z;
        c.lineCap = "round";
        c.lineJoin = "round";
        c.strokeStyle = k.color;
        c.fillStyle = k.color;
        c.beginPath();
        if (k.kind === "pen") {
            c.moveTo(a.x * z, a.y * z);
            for (const q of p)
                c.lineTo(q.x * z, q.y * z);
            c.stroke();
        } else if (k.kind === "rect") {
            c.rect(Math.min(a.x, b.x) * z, Math.min(a.y, b.y) * z, Math.abs(b.x - a.x) * z, Math.abs(b.y - a.y) * z);
            c.stroke();
        } else if (k.kind === "crop" || k.kind === "blur" || k.kind === "pixelate") {
            // The area the tool will change, seen on any picture: for a crop everything outside it darkened, for blur and
            // pixelate the area tinted; then a dark line under a white dashed one
            const x = Math.min(a.x, b.x) * z, y = Math.min(a.y, b.y) * z, w = Math.abs(b.x - a.x) * z, h = Math.abs(b.y - a.y) * z;
            if (k.kind === "crop") {
                // One path, the area a hole in it (four rectangles side by side would leave seams)
                c.fillStyle = "rgba(0, 0, 0, 0.45)";
                c.fillRule = Qt.OddEvenFill;
                c.beginPath();
                c.rect(0, 0, canvas.width, canvas.height);
                c.rect(x, y, w, h);
                c.fill();
                c.fillRule = Qt.WindingFill;
            } else {
                c.fillStyle = "rgba(255, 255, 255, 0.18)";
                c.fillRect(x, y, w, h);
            }
            c.beginPath();
            c.rect(x, y, w, h);
            c.lineWidth = 3;
            c.strokeStyle = "rgba(0, 0, 0, 0.75)";
            c.stroke();
            c.lineWidth = 1.5;
            c.strokeStyle = "#ffffff";
            c.setLineDash([4, 3]);
            c.stroke();
            c.setLineDash([]);
        } else if (k.kind === "ellipse") {
            c.ellipse(Math.min(a.x, b.x) * z, Math.min(a.y, b.y) * z, Math.abs(b.x - a.x) * z, Math.abs(b.y - a.y) * z);
            c.stroke();
        } else if (k.kind === "line" || k.kind === "arrow") {
            c.moveTo(a.x * z, a.y * z);
            c.lineTo(b.x * z, b.y * z);
            c.stroke();
            if (k.kind === "arrow") {
                // A filled head, sized on the width of the line
                const ang = Math.atan2(b.y - a.y, b.x - a.x), len = (k.width * 4 + 8) * z;
                c.beginPath();
                c.moveTo(b.x * z, b.y * z);
                c.lineTo(b.x * z - len * Math.cos(ang - 0.45), b.y * z - len * Math.sin(ang - 0.45));
                c.lineTo(b.x * z - len * Math.cos(ang + 0.45), b.y * z - len * Math.sin(ang + 0.45));
                c.closePath();
                c.fill();
            }
        } else if (k.kind === "text") {
            c.font = "600 " + Math.round(k.size * z) + "px '" + (k.family || "Jost") + "'";
            c.textBaseline = "top";
            // A thin outline in the opposite colour keeps the text readable on any background
            c.lineWidth = Math.max(1, k.size * z / 10);
            c.strokeStyle = k.color === "#ffffff" ? "#1c222b" : "#ffffff";
            // One line after the other, at the line height the text had while it was typed
            const step = (k.line || k.size * 1.45) * z;
            // Aligned inside the width the block had while it was typed
            const al = k.align || 0, x = (a.x + (al === 1 ? (k.w || 0) / 2 : al === 2 ? (k.w || 0) : 0)) * z;
            c.textAlign = ["left", "center", "right"][al];
            k.text.split("\n").forEach((l, i) => {
                c.strokeText(l, x, a.y * z + i * step);
                c.fillText(l, x, a.y * z + i * step);
            });
            c.textAlign = "start";
        } else if (k.kind === "steps") {
            const r = (k.width * 2 + 10) * z;
            c.arc(a.x * z, a.y * z, r, 0, 2 * Math.PI);
            c.fill();
            c.fillStyle = k.color === "#ffffff" ? "#1c222b" : "#ffffff";
            c.font = "600 " + Math.round(r * 1.1) + "px Jost";
            c.textAlign = "center";
            c.textBaseline = "middle";
            c.fillText(String(k.n), a.x * z, a.y * z + 1);
            c.textAlign = "start";
        }
    }

    Canvas {
        id: canvas
        anchors.fill: parent
        onPaint: {
            const c = getContext("2d");
            c.reset();
            for (const k of m.marks)
                m.drawMark(c, k, m.zoom);
            if (m.drawing && m.pts.length > 1)
                m.drawMark(c, { kind: m.tool, pts: m.pts, color: m.host.markupColor, width: m.host.markupWidth }, m.zoom);
        }
        onWidthChanged: requestPaint()
        onHeightChanged: requestPaint()
    }
    MouseArea {
        anchors.fill: parent
        enabled: m.active
        cursorShape: Qt.CrossCursor
        onPressed: e => {
            const p = Qt.point(e.x / m.zoom, e.y / m.zoom);
            if (placer.active) {
                placer.commit();
                return;
            }
            if (m.tool === "text") {
                m.clickText(p);
                return;
            }
            if (m.tool === "steps") {
                const n = m.marks.filter(k => k.kind === "steps").length + 1;
                m.host.addImageMark({ kind: "steps", pts: [p], color: m.host.markupColor, width: m.host.markupWidth, n: n });
                return;
            }
            m.pts = [p];
            m.drawing = true;
        }
        onPositionChanged: e => {
            if (!m.drawing)
                return;
            const p = Qt.point(e.x / m.zoom, e.y / m.zoom);
            m.pts = m.tool === "pen" ? m.pts.concat([p]) : [m.pts[0], p];
            canvas.requestPaint();
        }
        onReleased: {
            if (!m.drawing)
                return;
            m.drawing = false;
            const p = m.pts;
            m.pts = [];
            canvas.requestPaint();
            if (p.length < 2)
                return;
            const a = p[0], b = p[p.length - 1];
            if (m.tool !== "pen" && Math.abs(b.x - a.x) + Math.abs(b.y - a.y) < 3)
                return;
            if (m.tool === "blur" || m.tool === "pixelate" || m.tool === "crop")
                m.host.imageRegion(m.tool, [Math.min(a.x, b.x), Math.min(a.y, b.y), Math.abs(b.x - a.x), Math.abs(b.y - a.y)]);
            else
                m.host.addImageMark({ kind: m.tool, pts: m.tool === "pen" ? p.map(q => ({ x: q.x, y: q.y })) : [{ x: a.x, y: a.y }, { x: b.x, y: b.y }], color: m.host.markupColor, width: m.host.markupWidth });
        }
    }
}
