// The drawing layer over a page of a PDF while a tool of the Markup bar is chosen: the stroke or shape being drawn, in the
// colour and width of the bar. On release it becomes a real annotation of the PDF (src/bridge.rs, annotate), written by
// MuPDF, so that any PDF reader shows it. Text, note and signature are placed with a click.
import QtQuick
import Fili.Epreuve
import Fili.UI

Item {
    id: m
    required property var host
    property int page: 0
    property real zoom: 1
    readonly property string tool: host.markupTool
    // The stroke (pen) or the two corners (shapes) being drawn, in points of the page
    property var pts: []
    property bool drawing: false
    onToolChanged: placer.commit()
    // A click of the Text tool: on a text block already there it opens again, with its font, size and colour; elsewhere a new one
    function clickText(p) {
        // On a text block already there: it opens again, with its font, size and colour
        const hit = JSON.parse(m.host.doc.annotsOn(m.page)).find(a => a.type === 2 && p.x >= a.r[0] && p.x <= a.r[2] && p.y >= a.r[1] && p.y <= a.r[3]);
        if (hit) {
            m.host.takeTextStyle(hit.font, hit.size, hit.color, hit.align);
            // Taken off while it is typed again: laid down in the same step of Undo as its removal
            m.host.doc.reopenText(m.page, hit.index);
            placer.startWith(Qt.point(hit.r[0], hit.r[1]), hit.contents);
        } else
            placer.start(p);
    }
    Connections {
        target: m.host
        function onTextRequested(page, x, y) { if (page === m.page) m.clickText(Qt.point(x, y)); }
    }

    // Text tool: typed in place, in the font MuPDF writes it with (Helvetica, here Nimbus Sans, its metric twin)
    TextPlacer {
        id: placer
        z: 2
        host: m.host
        zoom: m.zoom
        size: m.host.pdfTextSize
        color: m.host.markupColor
        family: m.host.pdfFamily
        align: m.host.textAlign
        onCommitted: (text, w, h) => m.host.placeText(m.page, at.x, at.y, w, h, text, size, m.host.pdfFont, align)
        // Emptied: a block opened again stays removed (that removal is its step of Undo)
        onClosed: m.host.doc.forgetReopen()
    }

    Canvas {
        id: canvas
        anchors.fill: parent
        onPaint: {
            const c = getContext("2d");
            c.reset();
            if (!m.drawing || m.pts.length < 2)
                return;
            const z = m.zoom, p = m.pts;
            c.lineWidth = m.host.markupWidth * z;
            c.lineCap = "round";
            c.lineJoin = "round";
            c.strokeStyle = m.tool === "redact" ? "#000000" : m.host.markupColor;
            c.fillStyle = "rgba(0, 0, 0, 0.35)";
            c.beginPath();
            const a = p[0], b = p[p.length - 1];
            if (m.tool === "pen") {
                c.moveTo(a.x * z, a.y * z);
                for (const q of p)
                    c.lineTo(q.x * z, q.y * z);
                c.stroke();
            } else if (m.tool === "rect" || m.tool === "redact") {
                c.rect(Math.min(a.x, b.x) * z, Math.min(a.y, b.y) * z, Math.abs(b.x - a.x) * z, Math.abs(b.y - a.y) * z);
                if (m.tool === "redact")
                    c.fill();
                c.stroke();
            } else if (m.tool === "ellipse") {
                c.ellipse(Math.min(a.x, b.x) * z, Math.min(a.y, b.y) * z, Math.abs(b.x - a.x) * z, Math.abs(b.y - a.y) * z);
                c.stroke();
            } else {
                c.moveTo(a.x * z, a.y * z);
                c.lineTo(b.x * z, b.y * z);
                c.stroke();
            }
        }
    }
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.CrossCursor
        onPressed: e => {
            const p = Qt.point(e.x / m.zoom, e.y / m.zoom);
            // A click while typing lays the text down; the next click starts another one
            if (placer.active) {
                placer.commit();
                return;
            }
            if (m.tool === "text") {
                m.clickText(p);
                return;
            }
            if (m.tool === "note" || m.tool === "signature") {
                m.host.placeAt(m.tool, m.page, p.x, p.y);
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
            if (Math.abs(b.x - a.x) + Math.abs(b.y - a.y) < 2 && m.tool !== "pen")
                return;
            m.host.finishMark(m.page, m.tool, m.tool === "pen" ? p : [a, b]);
        }
    }
}
