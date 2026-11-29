// One tab: its document (EpDocument) and the view that fits its kind (pages, picture, text). The window keeps one per open file,
// hidden when it is not the current tab, so that each keeps its page, zoom and scroll. Everything the window asks a view goes
// through the functions below, whatever the kind.
import QtQuick
import Fili.Epreuve
import Fili.UI

Item {
    id: tab
    required property var doc
    property string layout: "continuous"
    property string tool: "select"
    property Component overlay: null
    property Component imageOverlay: null
    // The markup of a picture, until it is saved: [{kind, pts, color, width, text, size, n}] in pixels of the picture
    property var marks: []
    signal textMarked()
    signal fieldChoice(int page, var field, real x, real y)
    property var currentHit: null
    // Settings of [view] for a document that opens
    property string startZoom: "fit-width"
    readonly property Item view: loader.item
    readonly property string kind: doc ? doc.kind : ""
    readonly property int currentPage: view ? view.currentPage : 0
    readonly property int pageCount: view ? view.pageCount : 0
    readonly property real zoom: view ? view.zoom : 1
    readonly property string fit: view ? view.fit : ""
    readonly property bool paged: kind === "paged"
    readonly property bool image: kind === "image"
    readonly property bool textual: kind === "text" || kind === "markdown" || kind === "code" || kind === "table" || kind === "font"
    // Pages the document had when it was opened: a reload keeps the page shown
    property int pendingPage: -1
    signal linkActivated(string uri)
    signal contextRequested(real x, real y)
    signal pageClicked(int page)

    Loader {
        id: loader
        anchors.fill: parent
        sourceComponent: tab.paged ? pagedView : tab.image ? imageView : tab.kind === "table" ? tableView : tab.kind === "font" ? fontView : tab.textual ? textView : null
        onLoaded: {
            tab.applyStartZoom();
            if (tab.pendingPage >= 0) {
                const p = tab.pendingPage;
                tab.pendingPage = -1;
                Qt.callLater(() => tab.goTo(p, 0));
            }
        }
    }
    Component {
        id: pagedView
        DocView {
            doc: tab.doc
            layout: tab.layout
            tool: tab.tool
            overlay: tab.overlay
            currentHit: tab.currentHit
            onLinkActivated: uri => tab.linkActivated(uri)
            onContextRequested: (x, y) => tab.contextRequested(x, y)
            onPageClicked: p => tab.pageClicked(p)
            onTextMarked: tab.textMarked()
            onFieldChoice: (p, f, x, y) => tab.fieldChoice(p, f, x, y)
        }
    }
    Component {
        id: imageView
        ImageView {
            doc: tab.doc
            tool: tab.tool === "select" ? "hand" : tab.tool
            overlay: tab.imageOverlay
            onContextRequested: (x, y) => tab.contextRequested(x, y)
        }
    }
    Component {
        id: tableView
        TableDocView {
            doc: tab.doc
            onContextRequested: (x, y) => tab.contextRequested(x, y)
        }
    }
    Component {
        id: fontView
        FontView {
            doc: tab.doc
            onContextRequested: (x, y) => tab.contextRequested(x, y)
        }
    }
    Component {
        id: textView
        TextView {
            doc: tab.doc
            onContextRequested: (x, y) => tab.contextRequested(x, y)
        }
    }

    function applyStartZoom() {
        if (!view)
            return;
        if (image)
            view.fit = "page";
        else if (startZoom === "actual") {
            view.fit = "";
            view.setZoom(1, false);
        } else
            view.fit = startZoom === "fit-page" ? "page" : "width";
        view.applyFit();
    }
    function zoomIn() { if (view) view.setZoom(view.zoom * 1.25, false); }
    function zoomOut() { if (view) view.setZoom(view.zoom / 1.25, false); }
    function zoomActual() { if (view) { view.fit = ""; view.setZoom(1, false); } }
    function fitWidth() { if (view && !textual) { view.fit = "width"; view.applyFit(); } }
    function fitPage() { if (view && !textual) { view.fit = "page"; view.applyFit(); } }
    function setZoomPercent(p) { if (view) view.setZoom(p / 100, false); }
    function goTo(page, y) { if (view) view.goTo(page, y || 0); }
    function nextPage() { if (view) view.nextPage(); }
    function prevPage() { if (view) view.prevPage(); }
    function scrollScreen(dir) { if (view) view.scrollScreen(dir); }
    function scrollBy(dx, dy) { if (view) view.scrollBy(dx, dy); }
    function reveal(page, r) { if (view && view.reveal) view.reveal(page, r); }
}
