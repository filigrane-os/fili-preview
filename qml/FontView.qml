// A font file as a specimen: its name and style, a sentence of the user's (kept between two launches) at growing sizes, the
// alphabet, figures and signs, and what the file says (version, designer, licence, glyph count; src/table.rs, font). Read
// only; Ctrl+wheel scales everything.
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
    readonly property string selectedText: ""
    property Component overlay: null
    signal contextRequested(real x, real y)

    readonly property var info: {
        if (!doc || doc.kind !== "font" || doc.text === "")
            return null;
        try { return JSON.parse(doc.text); } catch (e) { return null; }
    }
    property string sample: Fili.uiState("font_sample") !== "" ? Fili.uiState("font_sample") : Fili.tr("The quick brown fox jumps over the lazy dog")

    function setZoom(z, keepFit) { zoom = Math.max(0.5, Math.min(3, z)); }
    function zoomAt(z, px, py, keepFit) { setZoom(z); }
    function applyFit() {}
    function goTo(page, y) { flick.contentY = 0; }
    function nextPage() {}
    function prevPage() {}
    function scrollBy(dx, dy) {
        flick.contentY = Math.max(0, Math.min(Math.max(0, flick.contentHeight - flick.height), flick.contentY + dy));
    }
    function scrollScreen(dir) { scrollBy(0, dir * (flick.height - 40)); }
    function selectAll() {}
    function copy() {}
    function find(query, backwards) { return false; }
    function count(query) { return 0; }

    FontLoader {
        id: loader
        source: view.doc && view.doc.kind === "font" ? Fili.url(view.doc.path) : ""
    }
    readonly property string family: loader.status === FontLoader.Ready ? loader.font.family : ""

    Rectangle { anchors.fill: parent; color: FiliTheme.background }
    Flickable {
        id: flick
        anchors.fill: parent
        clip: true
        contentWidth: width
        contentHeight: column.height + 2 * FiliTheme.space6
        boundsBehavior: Flickable.StopAtBounds
        KineticScroll { acceptedModifiers: Qt.NoModifier }
        WheelHandler {
            acceptedModifiers: Qt.ControlModifier
            target: null
            onWheel: e => view.setZoom(view.zoom * Math.pow(1.0015, e.angleDelta.y || e.pixelDelta.y * 4))
        }
        Column {
            id: column
            x: FiliTheme.space6
            y: FiliTheme.space6
            width: flick.width - 2 * FiliTheme.space6
            spacing: FiliTheme.space4
            Text {
                width: parent.width
                text: view.info ? view.info.family : ""
                wrapMode: Text.Wrap
                font.family: view.family
                font.pixelSize: Math.round(48 * view.zoom)
                color: FiliTheme.text
            }
            Text {
                width: parent.width
                text: view.info ? [view.info.style, Fili.tr("%1 glyphs").replace("%1", view.info.glyphs), view.info.monospaced ? Fili.tr("monospaced") : "", view.info.faces > 1 ? Fili.tr("%1 faces in the file").replace("%1", view.info.faces) : ""].filter(s => s !== "").join(" · ") : ""
                wrapMode: Text.Wrap
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.textSecondary
            }
            FiliTextField {
                width: Math.min(parent.width, 560)
                placeholder: Fili.tr("Type a sentence to try the font")
                text: view.sample
                onTextEdited: {
                    view.sample = text;
                    Fili.setUiState("font_sample", text);
                }
            }
            Repeater {
                model: [12, 16, 24, 36, 48, 72]
                Row {
                    id: line
                    required property int modelData
                    width: column.width
                    spacing: FiliTheme.space3
                    Text {
                        width: 36
                        anchors.baseline: specimen.baseline
                        text: line.modelData
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeSmall
                        color: FiliTheme.muted
                    }
                    Text {
                        id: specimen
                        width: line.width - 36 - FiliTheme.space3
                        text: view.sample
                        elide: Text.ElideRight
                        textFormat: Text.PlainText
                        font.family: view.family
                        font.pixelSize: Math.round(line.modelData * view.zoom)
                        color: FiliTheme.text
                    }
                }
            }
            Text {
                width: parent.width
                text: "ABCDEFGHIJKLMNOPQRSTUVWXYZ\nabcdefghijklmnopqrstuvwxyz\nÀÂÆÇÉÈÊËÎÏÔŒÙÛÜŸ àâæçéèêëîïôœùûüÿ\n0123456789 ½ € $ £ ¥ % ‰\n.,:;!?¡¿ «»“”‘’ ()[]{} @#&*§¶ +−×÷=≠<>≤≥"
                wrapMode: Text.Wrap
                lineHeight: 1.3
                textFormat: Text.PlainText
                font.family: view.family
                font.pixelSize: Math.round(28 * view.zoom)
                color: FiliTheme.text
            }
            // What the file says about itself
            Grid {
                columns: 2
                columnSpacing: FiliTheme.space4
                rowSpacing: FiliTheme.space2
                width: parent.width
                Repeater {
                    model: !view.info ? [] : [[Fili.tr("Full name"), view.info.full], [Fili.tr("Version"), view.info.version], [Fili.tr("Designer"), view.info.designer], [Fili.tr("Copyright"), view.info.copyright], [Fili.tr("Licence"), view.info.licence_url !== "" ? view.info.licence + (view.info.licence !== "" ? "\n" : "") + view.info.licence_url : view.info.licence]].filter(r => r[1] !== "").reduce((a, r) => a.concat(r), [])
                    Text {
                        required property int index
                        required property string modelData
                        width: index % 2 ? column.width - 140 - FiliTheme.space4 : 140
                        text: modelData
                        wrapMode: Text.Wrap
                        maximumLineCount: 8
                        elide: Text.ElideRight
                        textFormat: Text.PlainText
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeSmall
                        color: index % 2 ? FiliTheme.text : FiliTheme.textSecondary
                    }
                }
            }
        }
    }
    FiliScrollBar {
        flick: flick
        anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
    }
}
