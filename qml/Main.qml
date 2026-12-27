// Window of Épreuve (fili-preview): header (sidebar, zoom, Inspector, search, window buttons), sidebar (thumbnails, contents,
// bookmarks; the pictures of the folder), tabs (one per open file), the view of the current file, the Inspector on the right and
// a footer: the anatomy of every fili-* window (app-window.md of the filigrane-ui skill, Casier is the reference). Every command
// is in `actions` below: the menu of the fili-bar (shell/appmenu/fili-preview.json) and `fili-preview ctl` run them by name.
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import Fili.Epreuve
import Fili.UI

ApplicationWindow {
    id: win
    // The kit reads the theme through the application's object. Evaluated first: the tokens must be right from the first binding
    readonly property bool kitReady: { FiliHost.backend = Fili; return true; }
    FontLoader { source: "qrc:/qt/qml/Fili/Epreuve/fonts/Jost-Variable.ttf" }
    FontLoader { source: "qrc:/qt/qml/Fili/Epreuve/fonts/JetBrainsMono-Variable.ttf" }
    FontLoader { source: "qrc:/qt/qml/Fili/Epreuve/fonts/FiliIcons.ttf" }
    width: 1100
    height: 760
    minimumWidth: 640
    minimumHeight: 420
    visible: true
    color: FiliTheme.background
    title: doc ? doc.title + (dirty ? " •" : "") : "Épreuve"

    // ---- Tabs -----------------------------------------------------------------------------------------------------
    // Each tab: { doc: EpDocument, view: TabView }; the views live in `stage`, only the current one is visible
    property var tabs: []
    property int current: -1
    readonly property var tab: current >= 0 && current < tabs.length ? tabs[current] : null
    readonly property var doc: tab ? tab.doc : null
    readonly property var view: tab ? tab.view : null
    readonly property bool paged: view !== null && view.paged
    readonly property bool isTable: doc !== null && doc.kind === "table"
    readonly property bool hasPages: paged && doc.pageCount > 0 && !doc.locked
    property int tabsRev: 0
    readonly property var tabModel: { tabsRev; return tabs.map(t => ({ label: (isDirty(t) ? "• " : "") + t.doc.title })); }
    // A menu at a point of the window: a theme may inset the content ([decor] window_top, window_frame), where the menu is
    function openMenuAt(menu, x, y, entries) {
        const p = menu.mapFromItem(null, x, y);
        menu.open(p.x, p.y, entries);
    }
    // Edits not saved: of the document, or the markup of a picture
    function isDirty(t) { return t.doc.dirty || t.view.marks.length > 0; }
    readonly property bool dirty: tab !== null && (doc.dirty || view.marks.length > 0)
    // fili-share is installed (Filigrane): Share… is offered
    readonly property bool canShare: Fili.shareAvailable()
    Component { id: docComp; EpDocument {} }
    Component { id: pageMarkupComp; PageMarkup { host: win } }
    Component { id: imageMarkupComp; ImageMarkup { host: win } }
    Component {
        id: tabComp
        TabView {
            anchors.fill: parent
            layout: win.layout
            startZoom: win.startZoom
            tool: win.markupOn ? win.markupTool : "select"
            overlay: pageMarkupComp
            imageOverlay: imageMarkupComp
            onTextMarked: win.markSelection()
            onFieldChoice: (page, field, x, y) => {
                win.choiceField = { page: page, index: field.index };
                win.openMenuAt(menu, x, y, field.options.map(o => ({ id: "choice:" + o, label: o, checked: o === field.value })));
            }
            onLinkActivated: uri => Fili.openUrl(uri)
            onContextRequested: (x, y) => win.openMenuAt(menu, x, y, win.contextMenu())
        }
    }

    function indexOfPath(path) { return tabs.findIndex(t => t.doc.path === path); }
    // Opens a file in a new tab (or shows the tab that has it); false when Épreuve cannot show it
    function openFile(path, quietly) {
        if (path === "")
            return false;
        const at = indexOfPath(path);
        if (at >= 0) {
            select(at);
            return true;
        }
        if (!Fili.exists(path) || Fili.kindOf(path) === "") {
            if (!quietly)
                notify(Fili.exists(path) ? Fili.tr("Épreuve cannot show this kind of file") : Fili.tr("No such file: %1").replace("%1", path), true);
            return false;
        }
        const d = docComp.createObject(win);
        d.open(path);
        const v = tabComp.createObject(stage, { doc: d, visible: false });
        v.pendingPage = d.kind === "paged" ? Fili.lastPage(path) : -1;
        const t = { doc: d, view: v, reloadPending: false, clipboard: false };
        d.fileChanged.connect(() => win.changedOnDisk(t));
        d.changed.connect(() => win.tabsRev++);
        tabs = tabs.concat([t]);
        select(tabs.length - 1);
        if (d.locked)
            passwordDialog.ask();
        Fili.remember(path, Math.max(0, v.pendingPage));
        return true;
    }
    function select(i) {
        if (i < 0 || i >= tabs.length)
            return;
        for (let k = 0; k < tabs.length; k++)
            tabs[k].view.visible = k === i;
        current = i;
        hitIndex = -1;
        tabs[i].view.forceActiveFocus();
        search.text = tabs[i].doc.query;
    }
    function closeTab(i, force) {
        finishTyping();
        if (i < 0 || i >= tabs.length)
            return;
        const t = tabs[i];
        if (isDirty(t) && !force) {
            select(i);
            unsavedDialog.ask(i);
            return;
        }
        Fili.remember(t.doc.path, t.view.currentPage);
        t.doc.close();
        t.view.destroy();
        t.doc.destroy();
        const next = tabs.slice();
        next.splice(i, 1);
        current = -1;
        tabs = next;
        if (tabs.length > 0)
            select(Math.min(i, tabs.length - 1));
    }
    function moveTab(from, to) {
        if (from === to || from < 0 || to < 0 || from >= tabs.length || to >= tabs.length)
            return;
        const t = tabs[current];
        const next = tabs.slice();
        next.splice(to, 0, next.splice(from, 1)[0]);
        tabs = next;
        current = tabs.indexOf(t);
    }
    // The tab becomes a window of its own (a new Épreuve process on the same file)
    function detachTab(i) {
        if (i < 0 || i >= tabs.length || isDirty(tabs[i]))
            return;
        Fili.spawnWindow(tabs[i].doc.path);
        closeTab(i, false);
    }
    function forget() {
        for (const t of tabs)
            Fili.remember(t.doc.path, t.view.currentPage);
        Fili.publishContext("");
    }
    function quit() {
        finishTyping();
        const dirty = tabs.findIndex(t => isDirty(t));
        if (dirty >= 0) {
            select(dirty);
            unsavedDialog.ask(-2);
            return;
        }
        leave();
    }
    // Leaving for good: Qt.quit() first closes the window, and onClosing must not ask again about edits already given up
    property bool leaving: false
    function leave() {
        leaving = true;
        forget();
        Qt.quit();
    }
    onClosing: close => {
        if (!leaving && tabs.some(t => isDirty(t))) {
            close.accepted = false;
            quit();
        } else
            forget();
    }

    // ---- Settings and view state ----------------------------------------------------------------------------------
    readonly property string settingLayout: ["continuous", "two", "single"].includes(Fili.setting("view", "layout")) ? Fili.setting("view", "layout") : "continuous"
    property string layout: settingLayout
    readonly property string startZoom: ["fit-width", "fit-page", "actual"].includes(Fili.setting("view", "zoom")) ? Fili.setting("view", "zoom") : "fit-width"
    property bool sidebarOpen: Fili.uiState("sidebar") !== "" ? Fili.uiState("sidebar") === "1" : Fili.setting("view", "sidebar") !== "false"
    onSidebarOpenChanged: Fili.setUiState("sidebar", sidebarOpen ? "1" : "0")
    property bool inspectorOpen: false
    property bool searchOpen: false
    property bool slideshow: false
    property bool showHeader: Fili.header()
    property bool showFooter: Fili.footer()
    property bool windowButtons: Fili.windowButtons()
    // The app waits for the user (attentionText says why): header and footer take the accent colour (app-window.md)
    property bool attentionOn: Fili.attention()
    property string attentionText: ""
    readonly property bool attending: attentionOn && attentionText !== ""
    readonly property color onAccent: (0.299 * FiliTheme.accentColor.r + 0.587 * FiliTheme.accentColor.g + 0.114 * FiliTheme.accentColor.b) > 0.55 ? "#14181f" : "#ffffff"
    function attend(text) { attentionText = text || Fili.tr("Needs your attention"); }
    onActiveChanged: if (active) attentionText = ""
    readonly property bool typing: search.hasFocus || pageField.activeFocus || textEditor !== null
    readonly property bool headerShown: !slideshow && (showHeader || searchOpen || search.text !== "")
    readonly property bool footerShown: !slideshow && (showFooter || notice !== "" || attending || (doc !== null && (doc.changedOnDisk || doc.searching)))
    readonly property bool sidebarShown: sidebarOpen && !slideshow && view !== null && !view.textual
    Connections {
        target: Fili
        function onThemeChanged() {
            win.showHeader = Fili.header();
            win.showFooter = Fili.footer();
            win.attentionOn = Fili.attention();
        }
    }

    // A notice of the footer: an error stays until clicked, the rest goes after a few seconds
    property string notice: ""
    property bool noticeError: false
    function notify(text, error) {
        notice = text;
        noticeError = error === true;
        noticeTimer.restart();
    }
    Timer { id: noticeTimer; interval: 4000; onTriggered: if (!win.noticeError) win.notice = "" }

    // ---- Live reload ------------------------------------------------------------------------------------------------
    // The file changed on disk: reload once the writer is done (200 ms without a new change), keeping page, zoom and scroll. A
    // document with edits is not reloaded: the footer says the file changed.
    function changedOnDisk(t) {
        t.reloadPending = true;
        reloadTimer.restart();
    }
    Timer {
        id: reloadTimer
        interval: 200
        onTriggered: {
            for (const t of win.tabs) {
                if (!t.reloadPending)
                    continue;
                t.reloadPending = false;
                if (t.doc.reload() && t === win.tab)
                    win.notify(Fili.tr("Reloaded: the file changed on disk"));
            }
        }
    }

    // ---- Search -------------------------------------------------------------------------------------------------
    property int hitIndex: -1
    property int textHits: 0
    readonly property int hitCount: !doc ? 0 : view && view.textual ? textHits : doc.hitCount
    readonly property var currentHit: doc && hitIndex >= 0 && doc.searchRev >= 0 && !view.textual ? JSON.parse(doc.hit(hitIndex)) : null
    onCurrentHitChanged: if (view) view.currentHit = currentHit
    function openSearch() {
        searchOpen = true;
        search.forceActiveFocus();
    }
    function runSearch(text) {
        if (!doc)
            return;
        hitIndex = -1;
        if (view.textual) {
            textHits = view.view.count(text);
            if (text !== "")
                view.view.find(text, false);
            return;
        }
        doc.search(text);
    }
    function findNext(dir) {
        if (!doc || search.text === "")
            return;
        if (view.textual) {
            view.view.find(search.text, dir < 0);
            return;
        }
        if (doc.hitCount === 0)
            return;
        // From the page on screen when nothing is shown yet
        if (hitIndex < 0) {
            let i = 0;
            while (i < doc.hitCount && JSON.parse(doc.hit(i)).page < view.currentPage)
                i++;
            hitIndex = dir > 0 ? i % doc.hitCount : (i - 1 + doc.hitCount) % doc.hitCount;
        } else
            hitIndex = (hitIndex + dir + doc.hitCount) % doc.hitCount;
        const h = JSON.parse(doc.hit(hitIndex));
        view.reveal(h.page, h.r);
    }
    Connections {
        target: win.doc
        // The first place found is shown as soon as it is known
        function onSearchChanged() {
            if (win.hitIndex < 0 && win.doc.hitCount > 0 && search.text !== "" && !win.view.textual) {
                win.findNext(1);
            }
        }
    }

    // The thumbnail of the page being read stays in view in the sidebar
    readonly property int followPage: view && sidebarShown && hasPages ? view.currentPage : -1
    onFollowPageChanged: Qt.callLater(followThumb)
    function followThumb() {
        const t = followPage >= 0 ? thumbs.itemAt(followPage) : null;
        if (!t)
            return;
        const f = side.flick, top = t.topY, bottom = top + t.height;
        if (top < f.contentY || bottom > f.contentY + f.height)
            f.contentY = Math.max(0, Math.min(top - f.height / 3, f.contentHeight - f.height));
    }

    // ---- Context for the assistant (Mod+Y) ---------------------------------------------------------------------------
    Timer {
        id: contextTimer
        interval: 300
        onTriggered: {
            if (!win.doc) {
                Fili.publishContext(JSON.stringify({ disabled: win.disabledActions }));
                return;
            }
            const sel = (win.view.textual || win.view.image) && win.view.view ? win.view.view.selectedText : win.doc.selectedText;
            Fili.publishContext(JSON.stringify({
                location: win.doc.path, kind: win.doc.kind, page: win.view.currentPage + 1, page_count: win.doc.pageCount,
                selection: sel, dirty: win.doc.dirty, tabs: win.tabs.map(t => t.doc.path), disabled: win.disabledActions
            }));
        }
    }
    readonly property var contextKey: [doc ? doc.path : "", view ? view.currentPage : 0, doc ? doc.selectionRev : 0, doc ? doc.dirty : false, tabs.length, view && view.image && view.view ? view.view.selectedText : "", disabledActions.join(",")]
    onContextKeyChanged: contextTimer.restart()

    // ---- Commands: the menu of the fili-bar and the assistant (fili-preview ctl) ---------------------------------------
    readonly property var actions: ({
        "about": { on: () => true, run: () => aboutCard.show() },
        "settings": { on: () => true, run: () => Fili.openSettings() },
        "open": { on: () => true, run: () => openDialog.open() },
        "paste-new": { on: () => true, run: () => win.pasteNew() },
        "close-tab": { on: () => win.tab !== null, run: () => win.closeTab(win.current, false) },
        "close": { on: () => true, run: () => win.quit() },
        "print": { on: () => win.doc !== null && !win.doc.locked && !printPanel.visible, why: () => win.unopened() || (printPanel.visible ? Fili.tr("A print is already under way") : ""), run: () => win.printDoc() },
        // Share sheet of the kit (fili-share): Facteur, Conversations, Bluetooth, LocalSend; the edits are saved first
        "share": { on: () => win.doc !== null && win.canShare, run: () => (win.dirty || win.tab.clipboard) ? win.saveCurrent(() => shareSheet.open([win.doc.path])) : shareSheet.open([win.doc.path]) },
        "export-pdf": { on: () => win.view !== null && !win.doc.locked, why: () => win.unopened(), run: () => win.exportAs("pdf") },
        "export-clean": { on: () => win.doc !== null && (win.doc.pdf || win.view.image), why: () => win.unopened() || Fili.tr("Only a PDF or a picture can be exported without metadata: use Export as PDF…"), run: () => win.exportAs("clean") },
        "reduce": { on: () => win.doc !== null && (win.doc.pdf || win.view.image), why: () => win.unopened() || Fili.tr("Only a PDF or a picture can be reduced: use Export as PDF… first"), run: () => reduceDialog.ask() },
        "compare": { on: () => win.doc !== null && (win.view.paged || win.view.image), run: () => compareDialog.ask() },
        "light-table": { on: () => win.view !== null && win.view.image, run: () => lightTable.start(win.doc.path) },
        "ocr": { on: () => win.doc !== null && (win.doc.pdf || win.view.image), why: () => win.unopened() || Fili.tr("Only a scanned PDF or a picture can be recognised"), run: () => ocrDialog.ask() },
        "reveal": { on: () => win.doc !== null, run: () => Fili.reveal(win.doc.path) },
        "copy": { on: () => win.doc !== null, run: () => win.copy() },
        "select-all": { on: () => win.doc !== null, run: () => win.selectAll() },
        "find": { on: () => win.doc !== null, run: () => win.openSearch() },
        "find-next": { on: () => win.hitCount > 0, run: () => win.findNext(1) },
        "find-previous": { on: () => win.hitCount > 0, run: () => win.findNext(-1) },
        "toggle-sidebar": { on: () => win.view !== null && !win.view.textual, run: () => win.sidebarOpen = !win.sidebarOpen },
        "inspector": { on: () => win.doc !== null, run: () => win.inspectorOpen = !win.inspectorOpen },
        "zoom-in": { on: () => win.view !== null, run: () => win.view.zoomIn() },
        "zoom-out": { on: () => win.view !== null, run: () => win.view.zoomOut() },
        "zoom-actual": { on: () => win.view !== null, run: () => win.view.zoomActual() },
        "zoom-fit-width": { on: () => win.view !== null && !win.view.textual, run: () => win.view.fitWidth() },
        "zoom-fit-page": { on: () => win.view !== null && !win.view.textual, run: () => win.view.fitPage() },
        "layout-continuous": { on: () => win.paged, run: () => win.layout = "continuous" },
        "layout-two": { on: () => win.paged, run: () => win.layout = "two" },
        "layout-single": { on: () => win.paged, run: () => win.layout = "single" },
        "separator-auto": { on: () => win.isTable, run: () => win.doc.setSeparator("auto") },
        "separator-comma": { on: () => win.isTable, run: () => win.doc.setSeparator("comma") },
        "separator-semicolon": { on: () => win.isTable, run: () => win.doc.setSeparator("semicolon") },
        "separator-tab": { on: () => win.isTable, run: () => win.doc.setSeparator("tab") },
        "separator-pipe": { on: () => win.isTable, run: () => win.doc.setSeparator("pipe") },
        "separator-colon": { on: () => win.isTable, run: () => win.doc.setSeparator("colon") },
        "separator-space": { on: () => win.isTable, run: () => win.doc.setSeparator("space") },
        "slideshow": { on: () => win.view !== null && !win.view.textual, run: () => win.setSlideshow(!win.slideshow) },
        "next-page": { on: () => win.hasPages, run: () => win.view.nextPage() },
        "previous-page": { on: () => win.hasPages, run: () => win.view.prevPage() },
        "first-page": { on: () => win.hasPages, run: () => win.view.goTo(0, 0) },
        "last-page": { on: () => win.hasPages, run: () => win.view.goTo(win.doc.pageCount - 1, 0) },
        "go-to-page": { on: () => win.hasPages, run: () => win.askPage() },
        "next-file": { on: () => win.view !== null && win.view.image, run: () => win.stepFile(1) },
        "previous-file": { on: () => win.view !== null && win.view.image, run: () => win.stepFile(-1) },
        "bookmark": { on: () => win.hasPages, run: () => win.toggleBookmark(win.view.currentPage) },
        "next-tab": { on: () => win.tabs.length > 1, run: () => win.select((win.current + 1) % win.tabs.length) },
        "previous-tab": { on: () => win.tabs.length > 1, run: () => win.select((win.current - 1 + win.tabs.length) % win.tabs.length) },
        "detach-tab": { on: () => win.tab !== null && win.tabs.length > 1 && !win.doc.dirty, run: () => win.detachTab(win.current) },
        "reload": { on: () => win.doc !== null && !win.doc.dirty, run: () => { if (win.doc.reload()) win.notify(Fili.tr("Reloaded")); } },
        "undo": { on: () => win.doc !== null && (win.doc.canUndo || (win.view.marks.length > 0)), run: () => win.undo() },
        "redo": { on: () => win.doc !== null && (win.doc.canRedo || win.redoMarks.length > 0), run: () => win.redo() },
        "save": { on: () => win.dirty || (win.tab !== null && win.tab.clipboard), run: () => win.saveCurrent() },
        "save-as": { on: () => win.doc !== null && win.doc.pdf, why: () => win.unopened() || Fili.tr("Only a PDF is saved as a copy here: use Export as PDF…"), run: () => win.exportAs("save-as") },
        "revert": { on: () => win.doc !== null && (win.doc.dirty || win.doc.reversible), run: () => win.revert() },
        "rotate-left": { on: () => win.doc !== null && win.doc.editable, run: () => win.rotate(-90) },
        "rotate-right": { on: () => win.doc !== null && win.doc.editable, run: () => win.rotate(90) },
        "flip-horizontal": { on: () => win.view !== null && win.view.image, run: () => win.imageGeometry({ op: "flip-h" }) },
        "flip-vertical": { on: () => win.view !== null && win.view.image, run: () => win.imageGeometry({ op: "flip-v" }) },
        "resize": { on: () => win.view !== null && win.view.image, run: () => resizeDialog.ask() },
        "markup": { on: () => win.doc !== null && win.doc.editable, run: () => win.toggleMarkup() },
        "apply-redactions": { on: () => win.doc !== null && win.doc.pdf, run: () => win.applyRedactions() },
        "signature": { on: () => true, run: () => signatureDialog.ask(null) },
        "markup-color": { on: () => win.markupShown, run: () => markupBar.openColors() },
        "align-left": { on: () => win.markupShown, run: () => { win.textAlign = 0; win.finishTypingFocus(); } },
        "align-center": { on: () => win.markupShown, run: () => { win.textAlign = 1; win.finishTypingFocus(); } },
        "align-right": { on: () => win.markupShown, run: () => { win.textAlign = 2; win.finishTypingFocus(); } },
        "export-image": { on: () => win.view !== null && win.view.image, why: () => win.unopened() || Fili.tr("Only a picture can be exported as a picture: use Export as PDF…"), run: () => win.exportAs("image") },
        "delete-pages": { on: () => win.doc !== null && win.doc.pdf && win.doc.pageCount > win.targetPages().length, run: () => win.deletePages() },
        "insert-pages": { on: () => win.doc !== null && win.doc.pdf, run: () => insertDialog.open() },
        "extract-pages": { on: () => win.hasPages, run: () => win.exportAs("extract") },
        "unlock": { on: () => win.doc !== null && win.doc.locked, run: () => passwordDialog.ask() },
        "toggle-header": { on: () => true, run: () => win.showHeader = !win.showHeader },
        "toggle-footer": { on: () => true, run: () => win.showFooter = !win.showFooter },
        "attention": { on: () => true, run: () => win.attend("") },
        "attention-clear": { on: () => win.attentionText !== "", run: () => win.attentionText = "" },
        "debug": { on: () => true, run: () => debug.open = !debug.open },
        "toggle-window-buttons": { on: () => true, run: () => { win.windowButtons = !win.windowButtons; Fili.setWindowButtons(win.windowButtons); } },
        "window-actions": { on: () => win.windowButtons, run: () => windowPanel.visible ? windowPanel.close() : windowPanel.open() },
        "shortcuts": { on: () => true, run: () => shortcutsCard.open() }
    })
    // Why a command of the document cannot run: no document, or one locked by a password; "" otherwise
    function unopened() {
        if (!doc || !view)
            return Fili.tr("Open a document first");
        return doc.locked ? Fili.tr("Unlock the document first: it is protected by a password") : "";
    }
    // The commands impossible now, in the context: the menu of the bar greys them out
    readonly property var disabledActions: Object.keys(actions).filter(n => !actions[n].on())
    // `arg`: what follows the name in `ctl action NAME ARG` (compare: the file to compare with, without the dialog; ocr: the
    // languages, the recognition started)
    function runAction(name, arg) {
        const a = actions[name];
        if (!a)
            return { ok: false, error: "unknown action: " + name + " (fili-preview ctl actions lists them)" };
        if (!a.on()) {
            // Said in the window too: the menu of the bar and the keys run it without an answer of their own
            const why = a.why ? a.why() : "";
            if (why !== "")
                notify(why, true);
            return { ok: false, error: "action disabled now: " + name + (why !== "" ? " (" + why + ")" : "") };
        }
        if (name === "ocr" && arg) {
            // ctl action ocr LANGUAGES: the dialog, already started (tests, the assistant)
            ocrDialog.ask();
            ocrDialog.languages = arg;
            ocrDialog.accept();
            return { ok: true };
        }
        if (name === "export-pdf" && arg) {
            // ctl action export-pdf FILE: written without the file chooser (tests, the assistant), never over a file
            if (Fili.exists(arg))
                return { ok: false, error: "already exists: " + arg };
            exportDialog.done("pdf", arg);
            return { ok: true };
        }
        if (name === "compare" && arg) {
            const first = doc;
            if (!openFile(arg, false) || doc === first)
                return { ok: false, error: "cannot compare with: " + arg };
            compareView.start(first, doc);
            return { ok: true };
        }
        a.run();
        return { ok: true };
    }
    function stateJson() {
        return {
            tabs: tabs.map(t => ({ path: t.doc.path, kind: t.doc.kind, title: t.doc.title, dirty: t.doc.dirty })),
            current: current, path: doc ? doc.path : "", kind: doc ? doc.kind : "", page: view ? view.currentPage + 1 : 0,
            page_count: doc ? doc.pageCount : 0, zoom: view ? Math.round(view.zoom * 100) : 0, fit: view ? view.fit : "",
            layout: layout, selection: view && view.image && view.view ? view.view.selectedText : doc ? doc.selectedText : "", search: doc ? doc.query : "", hits: hitCount,
            locked: doc ? doc.locked : false, dirty: doc ? doc.dirty : false, error: doc ? doc.error : "",
            sidebar: sidebarShown, inspector: inspectorOpen, slideshow: slideshow, markup: markupShown, markup_tool: markupTool
        };
    }
    Connections {
        target: Fili
        function onCommand(id, verb, arg) {
            let answer;
            if (verb === "action")
                answer = win.runAction(arg.split(" ")[0], arg.split(" ").slice(1).join(" "));
            else if (verb === "actions")
                answer = { ok: true, actions: Object.keys(win.actions).map(n => ({ name: n, enabled: win.actions[n].on() })) };
            else if (verb === "state")
                answer = Object.assign({ ok: true }, win.stateJson());
            else if (verb === "open")
                answer = win.openFile(arg, false) ? { ok: true } : { ok: false, error: "cannot open: " + arg };
            else if (verb === "print")
                answer = win.printJob(arg, false);
            else if (verb === "page") {
                const n = parseInt(arg);
                if (!win.hasPages || isNaN(n) || n < 1 || n > win.doc.pageCount)
                    answer = { ok: false, error: "no page " + arg };
                else {
                    win.view.goTo(n - 1, 0);
                    answer = { ok: true, page: n };
                }
            } else if (verb === "zoom")
                answer = win.zoomCommand(arg);
            else if (verb === "search") {
                search.text = arg;
                win.runSearch(arg);
                answer = { ok: true };
            } else if (verb === "text") {
                const p = arg.split(" ").map(x => parseInt(x));
                const from = isNaN(p[0]) ? (win.view ? win.view.currentPage + 1 : 1) : p[0];
                const to = isNaN(p[1]) ? from : p[1];
                answer = win.doc ? { ok: true, text: win.doc.pageText(from - 1, to - 1) } : { ok: false, error: "no document" };
            } else if (verb === "size") {
                // The size of the window (tests of the layout at several widths)
                const wh = arg.split(" ").map(x => parseInt(x));
                win.width = Math.max(win.minimumWidth, wh[0] || win.width);
                win.height = Math.max(win.minimumHeight, wh[1] || win.height);
                answer = { ok: true, width: win.width, height: win.height };
            } else if (verb === "light") {
                // The open light table: mark the picture N (1-based; default the current one) keep, reject or none (tests)
                const a = arg.split(" ");
                if (!lightTable.visible)
                    answer = { ok: false, error: "no light table open (action light-table)" };
                else {
                    if (a[1])
                        lightTable.at(parseInt(a[1]) - 1);
                    if (a[0] === "big")
                        lightTable.big = !lightTable.big;
                    else
                        lightTable.mark(a[0]);
                    answer = { ok: true, kept: lightTable.kept, rejected: lightTable.rejected };
                }
            } else if (verb === "compare") {
                // The open comparison in one mode, at one page (tests): MODE [PAGE]
                const a = arg.split(" ");
                if (!compareView.visible)
                    answer = { ok: false, error: "no comparison open (action compare FILE)" };
                else {
                    compareView.mode = a[0];
                    if (a[1])
                        compareView.turnTo(parseInt(a[1]) - 1);
                    answer = { ok: true, mode: compareView.mode, changes: compareView.changes.length };
                }
            } else if (verb === "mark") {
                // What a tool of the Markup bar does with the mouse, from a script (tests): {tool, page, pts: [[x, y], ...], text}
                answer = win.markCommand(arg);
            } else if (verb === "grab") {
                // A picture of the window (tests, and checking a change without a screen): answered once it is written
                frame.grabToImage(r => Fili.reply(id, JSON.stringify(r.saveToFile(arg) ? { ok: true, path: arg } : { ok: false, error: "cannot write " + arg })));
                return;
            } else
                answer = { ok: false, error: "unknown command: " + verb };
            Fili.reply(id, JSON.stringify(answer));
            if ((verb === "open" || verb === "print") && answer.ok)
                win.requestActivate();
        }
    }
    function markCommand(arg) {
        let m;
        try { m = JSON.parse(arg); } catch (e) { return { ok: false, error: "mark JSON" }; }
        if (!doc || !doc.editable)
            return { ok: false, error: "nothing to mark up" };
        const pts = (m.pts || []).map(q => ({ x: q[0], y: q[1] }));
        if (m.color) markupColor = m.color;
        if (m.font) view.image ? imageFont = m.font : pdfFont = m.font;
        if (m.size) view.image ? imageTextSize = m.size : pdfTextSize = m.size;
        if (m.align !== undefined) textAlign = m.align;
        // A selection dragged from a point and held at the bottom (dy > 0) or top edge of the view; dy 0 lets go (tests)
        if (m.tool === "select-edge") {
            if (m.dy)
                view.view.anchor = { page: m.page || 0, x: pts[0].x, y: pts[0].y };
            view.view.holdAtEdge(m.dy || 0);
            return { ok: true, selected: doc.selectedText.length };
        }
        // The Text tool as a user drives it: a click opens the text in place, then typing, then laying it down
        if (m.tool === "text" && m.text === undefined) {
            markupOn = true;
            markupTool = "text";
            Qt.callLater(() => win.textRequested(m.page || 0, pts[0].x, pts[0].y));
            return { ok: true };
        }
        if (m.tool === "type" || m.tool === "commit") {
            if (!textEditor)
                return { ok: false, error: "no text being typed" };
            m.tool === "type" ? textEditor.type(m.text || "") : textEditor.commit();
            return { ok: true };
        }
        if (view.image && m.hold !== undefined) {
            // A drag of the tool held before its release (tests of what is drawn while dragging): hold false lets it go
            markupOn = true;
            markupTool = m.tool;
            markHeld(m.hold ? pts : []);
            return { ok: true };
        }
        if (view.image) {
            if (["blur", "pixelate", "crop"].includes(m.tool))
                imageRegion(m.tool, [pts[0].x, pts[0].y, pts[1].x - pts[0].x, pts[1].y - pts[0].y]);
            else if (m.tool === "steps")
                addImageMark({ kind: "steps", pts: pts, color: markupColor, width: markupWidth, n: view.marks.filter(k => k.kind === "steps").length + 1 });
            else
                addImageMark({ kind: m.tool, pts: pts, text: m.text || "", color: markupColor, width: markupWidth, size: 14 + markupWidth * 3 });
        } else if (["highlight", "underline", "strike"].includes(m.tool)) {
            doc.select(m.page, pts[0].x, pts[0].y, m.page, pts[1].x, pts[1].y, 0);
            markupTool = m.tool;
            markSelection();
        } else if (m.tool === "text" || m.tool === "note")
            doc.annotate(m.page, annotKinds[m.tool], JSON.stringify(m.tool === "note" ? [pts[0].x, pts[0].y] : [pts[0].x, pts[0].y, pts[1].x, pts[1].y]), markupColor, 0, m.text || "", m.size || pdfTextSize, m.font || pdfFont, m.align ?? textAlign);
        else
            finishMark(m.page, m.tool, pts);
        return { ok: true, marks: view.marks.length, dirty: dirty };
    }
    function zoomCommand(arg) {
        if (!view)
            return { ok: false, error: "no document" };
        if (arg === "fit-width") view.fitWidth();
        else if (arg === "fit-page") view.fitPage();
        else if (arg === "actual") view.zoomActual();
        else if (arg === "in") view.zoomIn();
        else if (arg === "out") view.zoomOut();
        else if (!isNaN(parseFloat(arg))) view.setZoomPercent(parseFloat(arg));
        else return { ok: false, error: "zoom fit-width|fit-page|actual|in|out|PERCENT" };
        return { ok: true, zoom: Math.round(view.zoom * 100) };
    }

    function setSlideshow(on) {
        slideshow = on;
        if (on) {
            win.showFullScreen();
            if (paged)
                layout = "single";
            if (view)
                Qt.callLater(() => win.view.fitPage());
        } else {
            win.showNormal();
            layout = settingLayout;
            if (view)
                Qt.callLater(() => win.view.applyStartZoom());
        }
    }
    function askPage() {
        pageField.text = String(view.currentPage + 1);
        showFooter = showFooter;
        pageField.selectAll();
        pageField.forceActiveFocus();
    }
    function copy() {
        if (!doc)
            return;
        if (view.textual) {
            view.view.copy();
            return;
        }
        if (doc.selectedText !== "") {
            Fili.copyText(doc.selectedText);
            notify(Fili.tr("Copied"));
        } else if (view.image && view.view && view.view.selectedText !== "") {
            // Words selected on the picture
            view.view.copyText();
            notify(Fili.tr("Copied"));
        } else if (view.image)
            composeImage(png => {
                if (Fili.copyImage(png !== "" ? png : doc.display))
                    notify(Fili.tr("Picture copied"));
            });
    }
    function selectAll() {
        if (view.textual)
            view.view.selectAll();
        else if (paged)
            doc.selectPage(view.currentPage);
        else if (view.image && view.view)
            view.view.selectAllText();
    }
    // The picture on the clipboard (a screenshot): opened with the Markup bar, Ctrl+C copies it back marked up, Ctrl+S saves it
    // in the screenshot folder
    function pasteNew() {
        const p = Fili.pasteImage();
        if (p === "") {
            notify(Fili.tr("The clipboard holds no picture"), true);
            return;
        }
        if (openFile(p, false)) {
            tab.clipboard = true;
            markupOn = true;
            markupTool = "arrow";
        }
    }
    // Pictures of the folder: Left / Right go to the previous / next one, in the same tab
    function stepFile(dir) {
        const list = JSON.parse(Fili.siblings(doc.path));
        const i = list.indexOf(doc.path);
        if (list.length < 2 || i < 0)
            return;
        showFile(list[(i + dir + list.length) % list.length]);
    }
    function showFile(path) {
        const at = indexOfPath(path);
        if (at >= 0) {
            select(at);
            return;
        }
        doc.open(path);
        view.applyStartZoom();
        Fili.remember(path, 0);
    }
    // Print…: the Print panel over the window. The file itself when the panel can lay it out (a saved document, text,
    // Markdown, code, a table: on the paper chosen); else what the window shows written as a PDF first (edits, marks, pictures)
    function printDoc() {
        const k = doc.kind;
        const job = { path: doc.path, title: doc.title, app: "fili-preview", remove: false };
        if (doc.path !== "" && ((k === "paged" && !doc.dirty) || ["text", "markdown", "code", "table", "font"].includes(k))) {
            printPanel.start(job, false);
            return;
        }
        const path = Fili.tempFile("pdf");
        writePdf(path, err => err === "" ? printPanel.start(Object.assign(job, { path: path, remove: true }), false) : notify(err, true));
    }
    // A job handed by `fili-preview print` (fili-print): another application's page; busy while a panel is open
    function printJob(json, quitAfter) {
        if (printPanel.visible)
            return { ok: false, error: "a print is under way" };
        let job;
        try { job = JSON.parse(json); } catch (e) { return { ok: false, error: "print JSON" }; }
        for (const f of job.paths || [job.path])
            if (!f || !Fili.exists(f))
                return { ok: false, error: "no such file: " + f };
        printPanel.start(job, quitAfter);
        return { ok: true };
    }
    // The current document as a PDF, then done(error). A picture with marks, or one MuPDF cannot read (AVIF, HEIC, JPEG XL),
    // goes through the picture as the window draws it
    function writePdf(path, done) {
        const marked = view.image && view.marks.length > 0;
        const err = marked ? "" : doc.exportPdf(path);
        if (view.image && (marked || err !== ""))
            composeImage(png => done(doc.saveImage(png, path)));
        else
            done(err);
    }
    // Export As: the file chooser, then the export ("pdf": as a PDF; "clean": the same format without metadata)
    property string exportKind: ""
    function exportAs(kind) {
        exportKind = kind;
        const base = doc.path.replace(/\.[^./]*$/, "");
        const pdf = kind === "pdf" || kind === "extract" || kind === "save-as";
        const ext = pdf || kind === "ocr" ? "pdf" : kind === "image" ? "png" : kind === "reduced" ? reduceDialog.result.ext : doc.path.split(".").pop();
        const pages = targetPages();
        exportDialog.title = ({ pdf: Fili.tr("Export as PDF"), clean: Fili.tr("Export without Metadata"), extract: Fili.tr("Extract Pages"), "save-as": Fili.tr("Save As"), image: Fili.tr("Export Picture"), reduced: Fili.tr("Reduce File Size"), ocr: Fili.tr("Recognise Text") })[kind];
        exportDialog.nameFilters = pdf || kind === "ocr" ? ["PDF (*.pdf)"] : kind === "image" ? ["PNG (*.png)", "JPEG (*.jpg *.jpeg)", "WebP (*.webp)", "TIFF (*.tif *.tiff)", "PDF (*.pdf)"] : [ext.toUpperCase() + " (*." + ext + ")"];
        const suffix = kind === "clean" ? " " + Fili.tr("(clean)") : kind === "reduced" ? " " + Fili.tr("(reduced)") : kind === "ocr" ? " " + Fili.tr("(searchable)") : kind === "image" ? " " + Fili.tr("(marked up)") : kind === "extract" ? " " + Fili.tr("(pages %1)").replace("%1", pages.map(p => p + 1).join(", ")) : kind === "save-as" ? " " + Fili.tr("(copy)") : "";
        exportDialog.selectedFile = Fili.url(base + suffix + "." + ext);
        exportDialog.open();
    }

    // ---- Bookmarks --------------------------------------------------------------------------------------------------
    // Pages marked by the user, per file, kept between two launches
    property int bookmarksRev: 0
    readonly property var marks: {
        bookmarksRev;
        if (!doc)
            return [];
        const v = Fili.uiState("bookmarks:" + doc.path);
        return v === "" ? [] : v.split(",").map(x => parseInt(x)).filter(x => !isNaN(x));
    }
    function toggleBookmark(page) {
        const b = marks.slice();
        const i = b.indexOf(page);
        if (i >= 0) b.splice(i, 1); else b.push(page);
        b.sort((x, y) => x - y);
        Fili.setUiState("bookmarks:" + doc.path, b.join(","));
        bookmarksRev++;
        notify(i >= 0 ? Fili.tr("Bookmark removed") : Fili.tr("Page bookmarked"));
    }

    // ---- Page operations ------------------------------------------------------------------------------------------
    // Pages picked in the sidebar (Ctrl+click, Shift+click); without any, the operations take the page being read
    property var pickedPages: []
    onDocChanged: pickedPages = []
    function targetPages() {
        return pickedPages.length > 0 ? pickedPages.slice().sort((a, b) => a - b) : view && hasPages ? [view.currentPage] : [];
    }
    function pickPage(page, modifiers) {
        if (modifiers & Qt.ControlModifier) {
            const p = pickedPages.slice(), i = p.indexOf(page);
            if (i >= 0) p.splice(i, 1); else p.push(page);
            pickedPages = p;
        } else if ((modifiers & Qt.ShiftModifier) && view) {
            const a = Math.min(view.currentPage, page), b = Math.max(view.currentPage, page), p = [];
            for (let i = a; i <= b; i++) p.push(i);
            pickedPages = p;
        } else
            pickedPages = [];
    }
    function rotate(delta) {
        if (view.image)
            imageGeometry({ op: "rotate", deg: delta });
        else if (doc.rotatePages(JSON.stringify(targetPages()), delta))
            notify(delta < 0 ? Fili.tr("Turned left") : Fili.tr("Turned right"));
    }
    function deletePages() {
        const pages = targetPages(), at = pages[0];
        if (doc.deletePages(JSON.stringify(pages))) {
            pickedPages = [];
            notify(pages.length === 1 ? Fili.tr("Page deleted (Ctrl+Z to undo)") : Fili.tr("%1 pages deleted (Ctrl+Z to undo)").replace("%1", pages.length));
            Qt.callLater(() => win.view.goTo(Math.min(at, win.doc.pageCount - 1), 0));
        }
    }
    function saveCurrent(then) {
        finishTyping();
        if (view.image) {
            // A screenshot from the clipboard goes to the screenshot folder; a picture of a folder is saved over itself
            const dest = tab.clipboard ? Fili.screenshotPath() : "";
            composeImage(png => {
                const err = doc.saveImage(png, dest);
                if (err === "") {
                    view.marks = [];
                    redoMarks = [];
                    tabsRev++;
                }
                notify(err !== "" ? err : dest !== "" ? Fili.tr("Saved in %1").replace("%1", dest.replace(/^\/home\/[^/]+/, "~")) : Fili.tr("Saved (fili-tx undo gives the original back)"), err !== "");
                if (err === "" && then)
                    then();
            });
            return false;
        }
        const err = doc.save();
        notify(err === "" ? Fili.tr("Saved (fili-tx undo gives the original back)") : err, err !== "");
        if (err === "" && then)
            then();
        return err === "";
    }
    function revert() {
        const wasDirty = doc.dirty;
        const err = doc.revert();
        notify(err === "" ? (wasDirty ? Fili.tr("Edits dropped") : Fili.tr("The original is back")) : err, err !== "");
    }
    // A page dropped on a thumbnail (`at`: the place) or on a tab (at the end): moved within the document, copied from
    // another one, or the pages of dropped files inserted
    function dropPages(target, drop, at) {
        if (drop.source === ghost && ghost.docId > 0) {
            if (target.docId === ghost.docId) {
                if (at >= 0 && target.movePage(ghost.page, at))
                    notify(Fili.tr("Page moved (Ctrl+Z to undo)"));
            } else if (!target.editable)
                notify(Fili.tr("Pages can only be added to a PDF"), true);
            else {
                const err = target.insertFrom(ghost.docId, ghost.page, at);
                notify(err === "" ? Fili.tr("Page added to %1").replace("%1", target.title) : err, err !== "");
            }
            drop.accept();
            return true;
        }
        if (drop.hasUrls && target.editable && at >= 0) {
            for (const u of drop.urls) {
                const err = target.insertFile(decodeURIComponent(String(u).replace(/^file:\/\//, "")), at);
                if (err !== "") {
                    notify(err, true);
                    break;
                }
            }
            drop.accept();
            return true;
        }
        return false;
    }

    // ---- Markup -----------------------------------------------------------------------------------------------------
    property bool markupOn: false
    // The text being typed in place (TextPlacer), laid down when the tool or the markup changes
    property Item textEditor: null
    // Where the small windows of the Markup bar are drawn (colours, the ⋯ menu): over everything, in the picture of ctl grab
    readonly property Item layer: frame
    // Font and size of the Text tool, kept between two launches. A PDF takes the base fonts every reader has (written by
    // MuPDF; typed in their metric twins Nimbus Sans, Roman, Mono PS); a picture any font of the system
    readonly property var pdfFonts: [
        { label: "Helvetica", value: "Helv", family: "Nimbus Sans" },
        { label: "Times", value: "TiRo", family: "Nimbus Roman" },
        { label: "Courier", value: "Cour", family: "Nimbus Mono PS" }
    ]
    readonly property var imageFonts: ["Jost", "Inter", "Noto Sans", "DejaVu Sans", "Liberation Sans", "Nimbus Sans", "Noto Serif", "DejaVu Serif", "Liberation Serif", "Nimbus Roman", "JetBrains Mono", "Nimbus Mono PS"].filter(f => f === "Jost" || Qt.fontFamilies().includes(f))
    readonly property var textSizes: [8, 9, 10, 11, 12, 14, 16, 18, 20, 24, 28, 32, 36, 48, 64, 72, 96]
    property string pdfFont: ["Helv", "TiRo", "Cour"].includes(Fili.uiState("pdf_font")) ? Fili.uiState("pdf_font") : "Helv"
    property int pdfTextSize: parseInt(Fili.uiState("pdf_text_size")) || 12
    property string imageFont: Fili.uiState("image_font") || "Jost"
    property int imageTextSize: parseInt(Fili.uiState("image_text_size")) || 28
    onPdfFontChanged: Fili.setUiState("pdf_font", pdfFont)
    onPdfTextSizeChanged: Fili.setUiState("pdf_text_size", String(pdfTextSize))
    onImageFontChanged: Fili.setUiState("image_font", imageFont)
    onImageTextSizeChanged: Fili.setUiState("image_text_size", String(imageTextSize))
    // Alignment of the lines of a text block: 0 left, 1 centre, 2 right
    property int textAlign: ["0", "1", "2"].includes(Fili.uiState("text_align")) ? parseInt(Fili.uiState("text_align")) : 0
    onTextAlignChanged: Fili.setUiState("text_align", String(textAlign))
    readonly property string pdfFamily: (pdfFonts.find(f => f.value === pdfFont) || pdfFonts[0]).family
    signal textRequested(int page, real x, real y)
    // A drag shown without the mouse (ctl mark with hold, tests): the points in pixels of the picture, [] to end it
    signal markHeld(var pts)
    onMarkupToolChanged: {
        if (textEditor)
            textEditor.commit();
        // Redact chosen with words selected: they are redacted at once
        if (markupTool === "redact" && doc && doc.pdf && doc.editable && doc.selectedText !== "")
            markSelection();
    }
    onMarkupOnChanged: if (textEditor) textEditor.commit()
    // The text being typed is laid down before anything that leaves it: another tab, a save, closing
    function finishTyping() {
        if (textEditor)
            textEditor.commit();
    }
    // After a choice of the menu, the text being typed gets the keyboard back
    function finishTypingFocus() {
        if (textEditor)
            textEditor.refocus();
    }
    // The bar takes the style of a text block opened again
    function takeTextStyle(font, size, color, align) {
        if (align >= 0 && align <= 2)
            textAlign = align;
        if (["Helv", "TiRo", "Cour"].includes(font))
            pdfFont = font;
        if (size > 0)
            pdfTextSize = Math.round(size);
        if (/^#[0-9a-f]{6}$/.test(color))
            markupColor = color;
    }
    readonly property bool markupShown: markupOn && doc !== null && doc.editable && !slideshow
    property string markupTool: "highlight"
    property string markupColor: /^#[0-9a-fA-F]{6}$/.test(Fili.setting("markup", "color")) ? Fili.setting("markup", "color").toLowerCase() : "#e5484d"
    property int markupWidth: 4
    // Markup of a picture undone (Redo puts it back)
    property var redoMarks: []
    // The list field of a form whose choices are shown
    property var choiceField: null
    onCurrentChanged: {
        redoMarks = [];
        finishTyping();
    }
    function toggleMarkup() {
        markupOn = !markupOn;
        if (markupOn)
            markupTool = view.image ? "arrow" : "highlight";
    }
    // Kinds of annotation of src/bridge.rs (annotate)
    readonly property var annotKinds: ({ highlight: 0, underline: 1, strike: 2, pen: 3, rect: 4, ellipse: 5, line: 6, text: 7, note: 8, redact: 9, arrow: 10 })
    // What a redaction did, in the footer
    function redacted(json) {
        const r = JSON.parse(json);
        if (r.error !== "")
            notify(r.error, true);
        else if (r.ok)
            notify(r.pictures > 0 ? Fili.tr("Redacted. The page had to become a picture to be sure nothing stays under the box: its text can no longer be selected (Ctrl+Z to undo)") : Fili.tr("Redacted: removed from the document, not just covered (Ctrl+Z to undo)"));
    }
    function markSelection() {
        if (markupTool === "redact") {
            redacted(doc.redactSelection());
            return;
        }
        const k = annotKinds[markupTool];
        if (k === undefined || doc.annotateSelection(k, markupColor) === 0)
            return;
        doc.clearSelection();
    }
    // A shape or a stroke drawn on a page of a PDF becomes its annotation
    function finishMark(page, tool, pts) {
        const flat = [];
        for (const q of pts)
            flat.push(q.x, q.y);
        if (tool === "redact") {
            redacted(doc.redact(page, JSON.stringify(flat)));
            return;
        }
        doc.annotate(page, annotKinds[tool], JSON.stringify(flat), markupColor, markupWidth, "", 0, "", 0);
    }
    // Text typed in place on a page of a PDF: a free text annotation of the size it had on screen
    function placeText(page, x, y, w, h, text, size, font, align) {
        doc.placeText(page, JSON.stringify([x, y, x + w, y + h]), markupColor, text, size, font, align);
    }
    // Note and signature: placed where the click was
    function placeAt(tool, page, x, y) {
        if (tool === "note")
            textDialog.ask(Fili.tr("Note"), "", text => doc.annotate(page, 8, JSON.stringify([x, y]), markupColor, 0, text, 0, "", 0));
        else if (tool === "signature") {
            const sig = signature();
            if (sig === null)
                signatureDialog.ask(() => placeAt(tool, page, x, y));
            else
                placeSignature(page, x, y, sig);
        }
    }
    // The signature: strokes drawn once in the dialog, kept in the state folder, stamped as ink 160 points wide
    function signature() {
        const v = Fili.uiState("signature");
        try { return v === "" ? null : JSON.parse(v); } catch (e) { return null; }
    }
    function placeSignature(page, x, y, sig) {
        const w = 160, h = w * sig.ratio, flat = [];
        for (const stroke of sig.strokes) {
            if (flat.length > 0)
                flat.push(null, null);
            for (const q of stroke)
                flat.push(x + q[0] * w, y + q[1] * h);
        }
        doc.annotate(page, 3, JSON.stringify(flat), "#1c2a5a", 1.5, "", 0, "", 0);
    }
    function applyRedactions() {
        const n = doc.applyRedactions();
        notify(n > 0 ? Fili.tr("Redacted on %1 pages: removed from the document (Ctrl+Z to undo)").replace("%1", n) : Fili.tr("No redaction box in this document: draw one with the Redact tool, it is redacted at once"), n === 0);
    }
    // ---- Markup of a picture
    function addImageMark(mark) {
        view.marks = view.marks.concat([mark]);
        redoMarks = [];
        tabsRev++;
    }
    function undo() {
        if (view.marks.length > 0) {
            redoMarks = redoMarks.concat([view.marks[view.marks.length - 1]]);
            view.marks = view.marks.slice(0, -1);
            tabsRev++;
        } else
            doc.undo();
    }
    function redo() {
        if (redoMarks.length > 0) {
            view.marks = view.marks.concat([redoMarks[redoMarks.length - 1]]);
            redoMarks = redoMarks.slice(0, -1);
            tabsRev++;
        } else
            doc.redo();
    }
    // Blur, pixelate, crop: the pixels change; a crop moves the markup with the picture
    function imageRegion(tool, r) {
        const err = doc.imageOp(JSON.stringify({ op: tool, r: r.map(v => Math.round(v)) }));
        if (err !== "") {
            notify(err, true);
            return;
        }
        if (tool === "crop")
            moveMarks(q => ({ x: q.x - r[0], y: q.y - r[1] }));
    }
    // Turn, flip, resize: the pixels change, and the markup follows them
    function imageGeometry(op) {
        const W = view.view.nativeW, H = view.view.nativeH;
        const err = doc.imageOp(JSON.stringify(op));
        if (err !== "") {
            notify(err, true);
            return;
        }
        const d = op.op === "rotate" ? ((op.deg % 360) + 360) % 360 : 0;
        if (d === 90) moveMarks(q => ({ x: H - q.y, y: q.x }));
        else if (d === 180) moveMarks(q => ({ x: W - q.x, y: H - q.y }));
        else if (d === 270) moveMarks(q => ({ x: q.y, y: W - q.x }));
        else if (op.op === "flip-h") moveMarks(q => ({ x: W - q.x, y: q.y }));
        else if (op.op === "flip-v") moveMarks(q => ({ x: q.x, y: H - q.y }));
        else if (op.op === "resize") moveMarks(q => ({ x: q.x * op.w / W, y: q.y * op.h / H }));
        Qt.callLater(() => win.view.applyStartZoom());
    }
    function moveMarks(f) {
        if (view.marks.length === 0)
            return;
        view.marks = view.marks.map(k => Object.assign({}, k, { pts: k.pts.map(f) }));
    }
    // The picture with its markup as a PNG at its own size, given to `done` (no markup: "" and the picture is used as it is).
    // The view goes to 100 % for the time of the grab, so that the markup is drawn sharp, then back.
    function composeImage(done) {
        if (!view.image || view.marks.length === 0) {
            done("");
            return;
        }
        const v = view.view, keep = { zoom: v.zoom, fit: v.fit };
        v.fit = "";
        v.setZoom(1, false);
        v.grabbing = true;
        composer.task = { view: v, keep: keep, done: done, tries: 0 };
        composer.start();
    }
    Timer {
        id: composer
        property var task: null
        interval: 80
        repeat: true
        onTriggered: {
            const t = task;
            if (!t.view.settled && ++t.tries < 40)
                return;
            stop();
            const out = Fili.tempFile("png");
            t.view.canvas.grabToImage(r => {
                const ok = r.saveToFile(out);
                t.view.grabbing = false;
                t.view.fit = t.keep.fit;
                if (t.keep.fit !== "") t.view.applyFit(); else t.view.setZoom(t.keep.zoom, false);
                ok ? t.done(out) : win.notify(Fili.tr("The picture could not be composed"), true);
            }, Qt.size(Math.round(t.view.nativeW), Math.round(t.view.nativeH)));
        }
    }

    // ---- Shortcuts ----------------------------------------------------------------------------------------------
    Shortcut { sequence: "Ctrl+O"; onActivated: win.runAction("open") }
    Shortcut { sequence: "Ctrl+Shift+V"; onActivated: win.runAction("paste-new") }
    Shortcut { sequence: "Ctrl+W"; onActivated: win.tab ? win.runAction("close-tab") : win.quit() }
    Shortcut { sequence: "Ctrl+Q"; onActivated: win.runAction("close") }
    Shortcut { sequence: "Ctrl+P"; onActivated: win.runAction("print") }
    Shortcut { sequence: "Ctrl+C"; enabled: !win.typing; onActivated: win.runAction("copy") }
    Shortcut { sequence: "Ctrl+A"; enabled: !win.typing; onActivated: win.runAction("select-all") }
    Shortcut { sequence: "Ctrl+F"; onActivated: win.runAction("find") }
    Shortcut { sequence: "Ctrl+G"; onActivated: win.runAction("find-next") }
    Shortcut { sequence: "Ctrl+Shift+G"; onActivated: win.runAction("find-previous") }
    Shortcut { sequence: "F9"; onActivated: win.runAction("toggle-sidebar") }
    Shortcut { sequence: "Ctrl+I"; onActivated: win.runAction("inspector") }
    Shortcut { sequences: ["Ctrl++", "Ctrl+="]; onActivated: win.runAction("zoom-in") }
    Shortcut { sequence: "Ctrl+-"; onActivated: win.runAction("zoom-out") }
    Shortcut { sequence: "Ctrl+0"; onActivated: win.runAction("zoom-actual") }
    Shortcut { sequence: "Ctrl+8"; onActivated: win.runAction("zoom-fit-width") }
    Shortcut { sequence: "Ctrl+9"; onActivated: win.runAction("zoom-fit-page") }
    Shortcut { sequence: "F5"; onActivated: win.runAction("slideshow") }
    Shortcut { sequence: "Ctrl+Alt+G"; onActivated: win.runAction("go-to-page") }
    Shortcut { sequence: "Ctrl+D"; onActivated: win.runAction("bookmark") }
    Shortcut { sequence: "Ctrl+Tab"; onActivated: win.runAction("next-tab") }
    Shortcut { sequence: "Ctrl+Shift+Tab"; onActivated: win.runAction("previous-tab") }
    Shortcut { sequence: "Ctrl+Shift+R"; onActivated: win.runAction("reload") }
    Shortcut { sequence: "Ctrl+Z"; enabled: !win.typing; onActivated: win.runAction("undo") }
    Shortcut { sequence: "Ctrl+Shift+Z"; enabled: !win.typing; onActivated: win.runAction("redo") }
    Shortcut { sequence: "Ctrl+S"; onActivated: win.runAction("save") }
    Shortcut { sequence: "Ctrl+Shift+S"; onActivated: win.runAction("save-as") }
    Shortcut { sequence: "Ctrl+L"; onActivated: win.runAction("rotate-left") }
    Shortcut { sequence: "Ctrl+R"; onActivated: win.runAction("rotate-right") }
    Shortcut { sequence: "Ctrl+Backspace"; enabled: !win.typing; onActivated: win.runAction("delete-pages") }
    Shortcut { sequence: "Ctrl+Shift+A"; onActivated: win.runAction("markup") }
    Shortcut { sequence: "Ctrl+Shift+L"; onActivated: win.runAction("debug") }
    Shortcut { sequence: "F7"; enabled: !lightTable.visible; onActivated: win.runAction("light-table") }
    Shortcut { sequence: "Ctrl+Shift+W"; enabled: win.windowButtons; onActivated: win.runAction("window-actions") }
    Shortcut { sequence: "F1"; onActivated: win.runAction("shortcuts") }
    Shortcut { sequences: ["PgDown", "Space"]; enabled: !win.typing && win.view !== null; onActivated: win.view.scrollScreen(1) }
    Shortcut { sequences: ["PgUp", "Shift+Space"]; enabled: !win.typing && win.view !== null; onActivated: win.view.scrollScreen(-1) }
    Shortcut { sequence: "Home"; enabled: !win.typing; onActivated: win.runAction("first-page") }
    Shortcut { sequence: "End"; enabled: !win.typing; onActivated: win.runAction("last-page") }
    Shortcut { sequence: "Down"; enabled: !win.typing && win.view !== null; onActivated: win.view.scrollBy(0, 60) }
    Shortcut { sequence: "Up"; enabled: !win.typing && win.view !== null; onActivated: win.view.scrollBy(0, -60) }
    // Right / Left: next / previous picture of the folder, page in single page or slideshow, else sideways
    Shortcut {
        sequence: "Right"
        enabled: !win.typing && win.view !== null
        onActivated: win.view.image ? win.stepFile(1) : win.paged && win.layout === "single" ? win.view.nextPage() : win.view.scrollBy(60, 0)
    }
    Shortcut {
        sequence: "Left"
        enabled: !win.typing && win.view !== null
        onActivated: win.view.image ? win.stepFile(-1) : win.paged && win.layout === "single" ? win.view.prevPage() : win.view.scrollBy(-60, 0)
    }
    Shortcut {
        sequence: "Escape"
        onActivated: {
            if (win.textEditor)
                win.textEditor.commit();
            else if (win.slideshow)
                win.setSlideshow(false);
            else if (win.searchOpen || search.text !== "") {
                search.text = "";
                win.runSearch("");
                win.searchOpen = false;
                if (win.view)
                    win.view.forceActiveFocus();
            } else if (win.inspectorOpen)
                win.inspectorOpen = false;
            else if (win.doc)
                win.doc.clearSelection();
        }
    }

    readonly property var outlineModel: doc && doc.outline !== "" ? JSON.parse(doc.outline) : []
    property var recentFiles: JSON.parse(Fili.recents())
    onTabsChanged: if (tabs.length === 0) recentFiles = JSON.parse(Fili.recents())

    // The entries of the menus: functions of the window, every caller says win.
    function zoomMenu() {
        return [
            { id: "zoom-fit-width", label: Fili.tr("Fit Width"), hint: "Ctrl+8", enabled: !win.view.textual },
            { id: "zoom-fit-page", label: Fili.tr("Fit Page"), hint: "Ctrl+9", enabled: !win.view.textual },
            { id: "zoom-actual", label: Fili.tr("Actual Size"), hint: "Ctrl+0" },
            { id: "separator", separator: true },
            { id: "zoom:50", label: "50 %" }, { id: "zoom:100", label: "100 %" }, { id: "zoom:150", label: "150 %" },
            { id: "zoom:200", label: "200 %" }, { id: "zoom:400", label: "400 %" }
        ];
    }
    // The separators of a table, the one in use checked; Automatic says which one it found
    function separatorMenu() {
        const t = view && view.view && view.view.table ? view.view.table : { sep: "comma", auto: true };
        const names = { comma: Fili.tr("Comma"), semicolon: Fili.tr("Semicolon"), tab: Fili.tr("Tab"), pipe: Fili.tr("Pipe"), colon: Fili.tr("Colon"), space: Fili.tr("Space") };
        const items = [{ id: "separator-auto", label: Fili.tr("Automatic (%1)").replace("%1", names[t.sep] || t.sep), checked: t.auto !== false }];
        for (const k of Object.keys(names))
            items.push({ id: "separator-" + k, label: names[k], checked: t.auto === false && t.sep === k });
        return items;
    }
    function contextMenu() {
        const items = [];
        if (doc && (doc.selectedText !== "" || (view.textual && view.view.selectedText !== "")))
            items.push({ id: "copy", label: Fili.tr("Copy"), hint: "Ctrl+C" });
        // The selected words of a PDF removed for good
        if (doc && doc.editable && doc.pdf && doc.selectedText !== "")
            items.push({ id: "redact-selection", label: Fili.tr("Redact"), danger: true });
        if (view && view.image)
            items.push({ id: "copy", label: Fili.tr("Copy Picture"), hint: "Ctrl+C" });
        items.push({ id: "select-all", label: Fili.tr("Select All"), hint: "Ctrl+A" });
        if (isTable)
            items.push({ id: "separator-menu", label: Fili.tr("Separator"), children: separatorMenu() });
        items.push({ id: "separator1", separator: true });
        if (hasPages)
            items.push({ id: "bookmark", label: marks.includes(view.currentPage) ? Fili.tr("Remove Bookmark") : Fili.tr("Bookmark This Page"), hint: "Ctrl+D" });
        items.push({ id: "inspector", label: Fili.tr("Inspector"), hint: "Ctrl+I" });
        items.push({ id: "reveal", label: Fili.tr("Show in Casier") });
        return items;
    }
    function pageMenu(page) {
        const n = targetPages().length, many = n > 1;
        const items = [
            { id: "bookmark-page:" + page, label: marks.includes(page) ? Fili.tr("Remove Bookmark") : Fili.tr("Bookmark This Page") },
            { id: "copy-page-text:" + page, label: Fili.tr("Copy Text of the Page") }
        ];
        if (doc.editable)
            items.push({ id: "separator1", separator: true },
                { id: "rotate-left", label: Fili.tr("Rotate Left"), hint: "Ctrl+L" },
                { id: "rotate-right", label: Fili.tr("Rotate Right"), hint: "Ctrl+R" },
                { id: "insert-pages", label: Fili.tr("Insert Pages from File…") },
                { id: "extract-pages", label: many ? Fili.tr("Extract %1 Pages…").replace("%1", n) : Fili.tr("Extract Page…") },
                { id: "separator2", separator: true },
                { id: "delete-pages", label: many ? Fili.tr("Delete %1 Pages").replace("%1", n) : Fili.tr("Delete Page"), hint: "Ctrl+Backspace", enabled: actions["delete-pages"].on() });
        else
            items.push({ id: "extract-pages", label: Fili.tr("Extract Page…") });
        return items;
    }

    // Everything that is drawn, dialogs included, in one item: `ctl grab` takes a picture of it
    Item {
        id: frame
        anchors.fill: parent

        // ---- Header ---------------------------------------------------------------------------------------------------
        Rectangle {
            id: toolbar
            width: parent.width
            height: win.headerShown ? FiliTheme.toolbarHeight : 0
            visible: win.headerShown
            color: win.attending ? FiliTheme.accentColor : FiliTheme.background
            MouseArea { anchors.fill: parent; z: -1; enabled: win.attending; onClicked: win.attentionText = "" }
            Rectangle {
                anchors.bottom: parent.bottom
                width: parent.width
                height: FiliTheme.borderWidth
                color: FiliTheme.divider
            }
            FiliIconButton {
                id: sidebarButton
                x: FiliTheme.margin - FiliTheme.space1
                anchors.verticalCenter: parent.verticalCenter
                name: "sidebar"
                tip: Fili.tr("Sidebar")
                hint: "F9"
                toggled: win.sidebarShown
                enabledState: win.view !== null && !win.view.textual
                accented: win.attending
                ink: win.attending ? win.onAccent : FiliTheme.text
                onClicked: win.runAction("toggle-sidebar")
            }
            // Title: the file, and where we are in it
            Column {
                anchors { left: sidebarButton.right; leftMargin: FiliTheme.space3; right: tools.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                Text {
                    width: parent.width
                    text: win.doc ? win.doc.title + (win.dirty ? " — " + Fili.tr("Edited") : "") : "Épreuve"
                    elide: Text.ElideMiddle
                    font.family: FiliTheme.font
                    font.pixelSize: win.hasPages ? FiliTheme.sizeList : FiliTheme.size
                    font.weight: FiliTheme.weightAccent
                    color: win.attending ? win.onAccent : FiliTheme.text
                }
                Text {
                    visible: win.hasPages
                    width: parent.width
                    text: win.hasPages ? Fili.tr("Page %1 of %2").replace("%1", win.view.currentPage + 1).replace("%2", win.doc.pageCount) : ""
                    elide: Text.ElideRight
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeSmall
                    color: win.attending ? win.onAccent : FiliTheme.textSecondary
                }
            }
            Row {
                id: tools
                anchors { right: search.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                spacing: FiliTheme.space1
                visible: win.tab !== null
                width: visible ? implicitWidth : 0
                FiliIconButton { name: "zoom-out"; tip: Fili.tr("Zoom Out"); hint: "Ctrl+-"; accented: win.attending; ink: win.attending ? win.onAccent : FiliTheme.text; onClicked: win.runAction("zoom-out") }
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: 52
                    height: 24
                    radius: FiliTheme.radiusControl
                    color: zoomArea.containsMouse ? FiliTheme.hoverFill : "transparent"
                    Text {
                        anchors.centerIn: parent
                        text: win.view ? Math.round(win.view.zoom * 100) + " %" : ""
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeSmall
                        color: win.attending ? win.onAccent : FiliTheme.textSecondary
                    }
                    MouseArea {
                        id: zoomArea
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: {
                            const p = mapToItem(null, 0, height);
                            win.openMenuAt(menu, p.x, p.y + 4, win.zoomMenu());
                        }
                    }
                    Accessible.role: Accessible.Button
                    Accessible.name: Fili.tr("Zoom")
                }
                FiliIconButton { name: "zoom-in"; tip: Fili.tr("Zoom In"); hint: "Ctrl++"; accented: win.attending; ink: win.attending ? win.onAccent : FiliTheme.text; onClicked: win.runAction("zoom-in") }
                Item { width: FiliTheme.space2; height: 1 }
                FiliIconButton {
                    name: "reset"
                    visible: win.doc !== null && win.doc.editable
                    tip: Fili.tr("Rotate Left")
                    hint: "Ctrl+L"
                    accented: win.attending
                    ink: win.attending ? win.onAccent : FiliTheme.text
                    onClicked: win.runAction("rotate-left")
                }
                FiliIconButton {
                    name: "pen-tool"
                    visible: win.doc !== null && win.doc.editable
                    tip: Fili.tr("Markup")
                    hint: "Ctrl+Shift+A"
                    toggled: win.markupOn
                    accented: win.attending
                    ink: win.attending ? win.onAccent : FiliTheme.text
                    onClicked: win.runAction("markup")
                }
                FiliIconButton {
                    name: "share"
                    visible: win.canShare
                    enabledState: win.doc !== null
                    tip: Fili.tr("Share…")
                    accented: win.attending
                    ink: win.attending ? win.onAccent : FiliTheme.text
                    onClicked: win.runAction("share")
                }
                FiliIconButton {
                    name: "info"
                    tip: Fili.tr("Inspector")
                    hint: "Ctrl+I"
                    toggled: win.inspectorOpen
                    accented: win.attending
                    ink: win.attending ? win.onAccent : FiliTheme.text
                    onClicked: win.runAction("inspector")
                }
            }
            // Search field: Return finds the next place, Shift+Return the previous one
            FiliTextField {
                id: search
                visible: win.tab !== null
                anchors { right: liaButton.visible ? liaButton.left : windowButton.visible ? windowButton.left : closeButton.visible ? closeButton.left : parent.right; rightMargin: liaButton.visible || windowButton.visible || closeButton.visible ? FiliTheme.space3 : FiliTheme.margin; verticalCenter: parent.verticalCenter }
                // Narrower in a narrow window, so that the title keeps some room
                width: visible ? (win.width < 900 ? 130 : 180) : 0
                height: 26
                placeholder: Fili.tr("Search")
                clearable: true
                onTextEdited: searchDelay.restart()
                onAccepted: win.findNext(1)
                onCleared: win.runSearch("")
                Keys.onPressed: e => {
                    if ((e.key === Qt.Key_Return || e.key === Qt.Key_Enter) && (e.modifiers & Qt.ShiftModifier)) {
                        win.findNext(-1);
                        e.accepted = true;
                    }
                }
            }
            Timer { id: searchDelay; interval: 250; onTriggered: win.runSearch(search.text) }
            FiliLiaButton {
                id: liaButton
                visible: Fili.liaAvailable()
                anchors { right: windowButton.visible ? windowButton.left : closeButton.visible ? closeButton.left : parent.right; rightMargin: windowButton.visible || closeButton.visible ? FiliTheme.space1 : FiliTheme.margin; verticalCenter: parent.verticalCenter }
                ink: win.attending ? win.onAccent : FiliTheme.text
            }
            FiliWindowButton {
                id: windowButton
                visible: win.windowButtons
                panel: windowPanel
                anchors { right: closeButton.left; rightMargin: FiliTheme.space1; verticalCenter: parent.verticalCenter }
                ink: win.attending ? win.onAccent : FiliTheme.text
                hoverColor: FiliTheme.hoverFill
            }
            Rectangle {
                id: closeButton
                visible: win.windowButtons
                anchors { right: parent.right; rightMargin: (toolbar.height - height) / 2; verticalCenter: parent.verticalCenter }
                width: 28
                height: 24
                radius: FiliTheme.radiusControl
                color: closeArea.pressed ? FiliTheme.danger : closeArea.containsMouse ? FiliTheme.alpha(FiliTheme.danger, 0.75) : "transparent"
                WindowGlyph {
                    anchors.centerIn: parent
                    kind: "close"
                    width: 16
                    height: 16
                    color: closeArea.containsMouse ? "#ffffff" : win.attending ? win.onAccent : FiliTheme.text
                }
                MouseArea {
                    id: closeArea
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: win.quit()
                }
                Accessible.role: Accessible.Button
                Accessible.name: Fili.tr("Close window")
            }
        }

        MarkupBar {
            id: markupBar
            host: win
            anchors { top: toolbar.bottom; left: parent.left; right: parent.right }
            visible: win.markupShown
            height: win.markupShown ? FiliTheme.tabBarHeight : 0
        }

        // ---- Sidebar --------------------------------------------------------------------------------------------------
        FiliSidebar {
            id: side
            visible: win.sidebarShown
            anchors { top: markupBar.bottom; bottom: debug.top; left: parent.left }
            width: visible ? FiliTheme.sidebarWidth : 0
            // A paged document: its pages, contents and bookmarks
            FiliSidebarSection {
                id: thumbsSection
                visible: win.hasPages
                title: Fili.tr("Pages")
                Repeater {
                    id: thumbs
                    model: win.hasPages ? win.doc.pageCount : 0
                    Item {
                        id: thumb
                        required property int index
                        readonly property var size: win.view && win.view.view && win.view.view.sizes ? win.view.view.sizes[index] ?? [612, 792] : [612, 792]
                        readonly property real scale: Math.min(120 / size[0], 150 / size[1])
                        readonly property bool current: win.view !== null && win.view.currentPage === index
                        readonly property bool picked: win.pickedPages.includes(index)
                        width: parent ? parent.width : 0
                        height: size[1] * scale + FiliTheme.space2 + FiliTheme.sizeSmall + FiliTheme.space3
                        // Drawn only once it comes near the visible part of the sidebar
                        readonly property real topY: thumbsSection.y + FiliTheme.sideRowHeight + FiliTheme.space4 + y
                        // (y is 0 for every delegate until the column lays them out: only the first page is really there)
                        readonly property bool inView: !thumbsSection.folded && (index === 0 || y > 0) && topY + height > side.flick.contentY - 300 && topY < side.flick.contentY + side.flick.height + 300
                        // The thumbnail itself only near the visible part of the sidebar: an empty box of the right height elsewhere
                        // (a book of 1500 pages would otherwise hold 1500 page views, their mouse and drop areas)
                        Loader {
                            anchors.fill: parent
                            active: thumb.inView
                            sourceComponent: Component {
                                Item {
                                    Rectangle {
                                        anchors.horizontalCenter: parent.horizontalCenter
                                        y: FiliTheme.space1
                                        width: pv.width + 8
                                        height: pv.height + 8
                                        radius: FiliTheme.radiusControl
                                        color: thumb.current || thumb.picked ? FiliTheme.selection : "transparent"
                                        border.width: thumb.current || thumb.picked ? 1 : 0
                                        border.color: FiliTheme.textSecondary
                                }
                                Rectangle {
                                    x: pv.x - 1
                                    y: pv.y - 1
                                    width: pv.width + 2
                                    height: pv.height + 2
                                    color: "#ffffff"
                                    border.width: 1
                                    border.color: FiliTheme.border
                                }
                                PageView {
                                    id: pv
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    y: FiliTheme.space1 + 4
                                    width: thumb.size[0] * thumb.scale
                                    height: thumb.size[1] * thumb.scale
                                    readonly property var key: [win.doc ? win.doc.docId : 0, thumb.index, thumb.scale, win.view && win.view.view ? win.view.view.dpr : 1, win.doc ? win.doc.revision : 0, thumb.inView, width]
                                    onKeyChanged: if (thumb.inView) show(key[0], key[1], key[2], key[3], key[4], 0, 0, 0, 0, true)
                                    Component.onCompleted: show(key[0], key[1], key[2], key[3], key[4], 0, 0, 0, 0, true)
                                    // Gone with the view: its render, if still queued, is dropped
                                    Component.onDestruction: forget()
                                }
                                Text {
                                    anchors { horizontalCenter: parent.horizontalCenter; top: pv.bottom; topMargin: FiliTheme.space1 + 4 }
                                    text: (thumb.index + 1) + (win.marks.includes(thumb.index) ? "  ★" : "")
                                    font.family: FiliTheme.font
                                    font.pixelSize: FiliTheme.sizeSmall
                                    font.weight: thumb.current ? FiliTheme.weightAccent : Font.Normal
                                    color: thumb.current ? FiliTheme.text : FiliTheme.textSecondary
                                }
                                // Click: show the page (Ctrl / Shift: pick pages for the operations); drag: move it, or onto a tab
                                MouseArea {
                                    id: thumbArea
                                    anchors.fill: parent
                                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                                    property point start
                                    onPressed: m => start = Qt.point(m.x, m.y)
                                    onPositionChanged: m => {
                                        if (!pressed || ghost.Drag.active || Math.abs(m.x - start.x) + Math.abs(m.y - start.y) < 8)
                                            return;
                                        const p = mapToItem(ghost.parent, m.x, m.y);
                                        ghost.page = thumb.index;
                                        ghost.docId = win.doc.docId;
                                        ghost.x = p.x - ghost.width / 2;
                                        ghost.y = p.y - ghost.height / 2;
                                        ghost.Drag.active = true;
                                    }
                                    drag.target: ghost.Drag.active ? ghost : null
                                    onReleased: {
                                        if (ghost.Drag.active) {
                                            ghost.Drag.drop();
                                            ghost.Drag.active = false;
                                        }
                                    }
                                    onClicked: m => {
                                        if (m.button === Qt.RightButton) {
                                            if (!thumb.picked)
                                                win.pickedPages = [];
                                            win.view.goTo(thumb.index, 0);
                                            const p = mapToItem(null, m.x, m.y);
                                            win.openMenuAt(menu, p.x, p.y, win.pageMenu(thumb.index));
                                            return;
                                        }
                                        win.pickPage(thumb.index, m.modifiers);
                                        win.view.goTo(thumb.index, 0);
                                    }
                                }
                                // A page dropped here goes before this one (after it on the lower half); files are inserted
                                DropArea {
                                    anchors.fill: parent
                                    keys: ["text/uri-list"]
                                    onEntered: dropMark.visible = win.doc.editable
                                    onExited: dropMark.visible = false
                                    onPositionChanged: d => dropMark.after = d.y > height / 2
                                    onDropped: d => {
                                        dropMark.visible = false;
                                        win.dropPages(win.doc, d, thumb.index + (d.y > height / 2 ? 1 : 0));
                                    }
                                }
                                Rectangle {
                                    id: dropMark
                                    visible: false
                                    property bool after: false
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    y: after ? parent.height - 2 : 0
                                    width: pv.width + 16
                                    height: 2
                                    radius: 1
                                    color: FiliTheme.accentColor
                                }
                                }
                            }
                        }
                        Accessible.role: Accessible.ListItem
                        Accessible.name: Fili.tr("Page %1").replace("%1", index + 1)
                    }
                }
            }
            FiliSidebarSection {
                visible: win.hasPages && win.outlineModel.length > 0
                folded: true
                title: Fili.tr("Contents")
                Repeater {
                    model: win.hasPages ? win.outlineModel : []
                    FiliSidebarRow {
                        required property var modelData
                        label: "   ".repeat(Math.min(4, modelData.level)) + modelData.title
                        count: modelData.page >= 0 ? String(modelData.page + 1) : ""
                        onClicked: if (modelData.page >= 0) win.view.goTo(modelData.page, modelData.y)
                    }
                }
            }
            FiliSidebarSection {
                visible: win.hasPages && win.marks.length > 0
                title: Fili.tr("Bookmarks")
                Repeater {
                    model: win.hasPages ? win.marks : []
                    FiliSidebarRow {
                        required property int modelData
                        label: Fili.tr("Page %1").replace("%1", modelData + 1)
                        selected: win.view !== null && win.view.currentPage === modelData
                        onClicked: win.view.goTo(modelData, 0)
                        onContextRequested: (x, y) => win.openMenuAt(menu, x, y, [{ id: "bookmark-page:" + modelData, label: Fili.tr("Remove Bookmark") }])
                    }
                }
            }
            FiliSidebarSection {
            id: annotSection
            readonly property var list: win.hasPages && win.doc.pdf && win.doc.annotRev >= 0 && !folded ? JSON.parse(win.doc.annotations()) : []
            visible: win.hasPages && win.doc.pdf
            folded: true
            title: Fili.tr("Annotations")
            Repeater {
                model: annotSection.list
                FiliSidebarRow {
                    required property var modelData
                    readonly property var names: ({ 0: Fili.tr("Note"), 2: Fili.tr("Text"), 3: Fili.tr("Line"), 4: Fili.tr("Rectangle"), 5: Fili.tr("Ellipse"), 8: Fili.tr("Highlight"), 9: Fili.tr("Underline"), 11: Fili.tr("Strike Out"), 12: Fili.tr("Redaction"), 13: Fili.tr("Stamp"), 15: Fili.tr("Pen") })
                    label: (names[modelData.type] || Fili.tr("Annotation")) + (modelData.contents !== "" ? " · " + modelData.contents : "")
                    count: String(modelData.page + 1)
                    onClicked: win.view.reveal(modelData.page, modelData.r)
                    onContextRequested: (x, y) => win.openMenuAt(menu, x, y, [{ id: "annot-delete:" + modelData.page + ":" + modelData.index, label: Fili.tr("Delete Annotation"), danger: true }])
                }
            }
            Text {
                visible: annotSection.list.length === 0
                x: FiliTheme.margin
                height: FiliTheme.sideRowHeight
                verticalAlignment: Text.AlignVCenter
                text: Fili.tr("None yet")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.muted
            }
        }
        // A picture: the other pictures of its folder
            FiliSidebarSection {
                visible: win.view !== null && win.view.image
                title: Fili.tr("This Folder")
                Repeater {
                    model: win.view !== null && win.view.image && win.doc ? JSON.parse(Fili.siblings(win.doc.path)) : []
                    Item {
                        id: sib
                        required property string modelData
                        readonly property bool current: win.doc !== null && win.doc.path === modelData
                        width: parent ? parent.width : 0
                        height: 56
                        Rectangle {
                            anchors { fill: parent; leftMargin: FiliTheme.space2 + 2; rightMargin: FiliTheme.space2 + 2; topMargin: 2; bottomMargin: 2 }
                            radius: FiliTheme.radiusControl
                            color: sib.current ? FiliTheme.selection : sibArea.containsMouse ? FiliTheme.hoverFill : "transparent"
                        }
                        Image {
                            id: sibImage
                            x: FiliTheme.margin / 2
                            anchors.verticalCenter: parent.verticalCenter
                            width: 44
                            height: 44
                            asynchronous: true
                            fillMode: Image.PreserveAspectFit
                            sourceSize: Qt.size(88, 88)
                            source: Fili.url(sib.modelData)
                        }
                        Text {
                            anchors { left: sibImage.right; leftMargin: FiliTheme.space2; right: parent.right; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                            text: sib.modelData.split("/").pop()
                            elide: Text.ElideMiddle
                            font.family: FiliTheme.font
                            font.pixelSize: FiliTheme.sizeSmall
                            color: sib.current ? FiliTheme.text : FiliTheme.text
                        }
                        MouseArea {
                            id: sibArea
                            anchors.fill: parent
                            hoverEnabled: true
                            onClicked: if (!sib.current) win.showFile(sib.modelData)
                        }
                        Accessible.role: Accessible.ListItem
                        Accessible.name: sib.modelData.split("/").pop()
                    }
                }
            }
        }

        // ---- Tabs and views -------------------------------------------------------------------------------------------
        FiliTabBar {
            id: tabBar
            visible: win.tabs.length > 1 && !win.slideshow
            anchors { top: markupBar.bottom; left: side.right; right: inspector.left }
            height: visible ? FiliTheme.tabBarHeight : 0
            model: win.tabModel
            currentIndex: win.current
            onTabClicked: i => win.select(i)
            onCloseRequested: i => win.closeTab(i, false)
            onDetachRequested: i => win.detachTab(i)
            onReordered: (from, to) => win.moveTab(from, to)
        // A page thumbnail dropped on a tab is added at the end of that document; files open in tabs
        onTabDropped: (i, d) => {
            if (!win.dropPages(win.tabs[i].doc, d, -1) && d.hasUrls)
                for (const u of d.urls)
                    win.openFile(decodeURIComponent(String(u).replace(/^file:\/\//, "")), false);
        }
            onContextRequested: (i, x, y) => {
                win.select(i);
                win.openMenuAt(menu, x, y, [{ id: "close-tab", label: Fili.tr("Close Tab"), hint: "Ctrl+W" }, { id: "detach-tab", label: Fili.tr("Move Tab to New Window"), enabled: win.actions["detach-tab"].on() }, { id: "separator", separator: true }, { id: "reveal", label: Fili.tr("Show in Casier") }]);
            }
        }
        Item {
            id: stage
            anchors { top: tabBar.bottom; left: side.right; right: inspector.left; bottom: debug.top }
            // Files dropped on the window open in tabs
            DropArea {
                anchors.fill: parent
                z: 10
                keys: ["text/uri-list"]
                onDropped: drop => {
                    for (const u of drop.urls)
                        win.openFile(decodeURIComponent(String(u).replace(/^file:\/\//, "")), false);
                    drop.accept();
                }
            }
            // No file yet: the recent ones, and how to open one
            Item {
                anchors.fill: parent
                visible: win.tabs.length === 0
                Column {
                    anchors.centerIn: parent
                    width: Math.min(460, parent.width - 2 * FiliTheme.margin)
                    spacing: FiliTheme.space3
                    Image {
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: 72
                        height: 72
                        source: "qrc:/qt/qml/Fili/Epreuve/icons/fili-preview.svg"
                        sourceSize: Qt.size(144, 144)
                    }
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: Fili.tr("Open a document or a picture")
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeTitle
                        font.weight: Font.Light
                        color: FiliTheme.text
                    }
                    Text {
                        width: parent.width
                        horizontalAlignment: Text.AlignHCenter
                        wrapMode: Text.Wrap
                        text: Fili.tr("PDF, EPUB, comics, pictures, text and Markdown. Drop files here, press Ctrl+O, or Ctrl+Shift+V for the picture on the clipboard.")
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        color: FiliTheme.textSecondary
                    }
                    Row {
                        anchors.horizontalCenter: parent.horizontalCenter
                        spacing: FiliTheme.space2
                        FiliButton { label: Fili.tr("Open…"); primary: true; onClicked: win.runAction("open") }
                        FiliButton { label: Fili.tr("Paste Picture"); onClicked: win.runAction("paste-new") }
                    }
                    Item { width: 1; height: FiliTheme.space3; visible: win.recentFiles.length > 0 }
                    Text {
                        visible: win.recentFiles.length > 0
                        text: Fili.tr("Recent")
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeSmall
                        font.weight: FiliTheme.weightAccent
                        color: FiliTheme.muted
                    }
                    Repeater {
                        model: win.recentFiles.slice(0, 8)
                        Rectangle {
                            id: recent
                            required property string modelData
                            width: parent.width
                            height: FiliTheme.sideRowHeight
                            radius: FiliTheme.radiusControl
                            color: recentArea.containsMouse ? FiliTheme.hoverFill : "transparent"
                            Text {
                                id: recentName
                                anchors { left: parent.left; leftMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                                width: Math.min(implicitWidth, parent.width * 0.6)
                                text: recent.modelData.split("/").pop()
                                elide: Text.ElideMiddle
                                font.family: FiliTheme.font
                                font.pixelSize: FiliTheme.size
                                color: FiliTheme.text
                            }
                            Text {
                                anchors { left: recentName.right; leftMargin: FiliTheme.space2; right: parent.right; rightMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
                                text: recent.modelData.substring(0, recent.modelData.lastIndexOf("/")).replace(/^\/home\/[^/]+/, "~")
                                elide: Text.ElideLeft
                                horizontalAlignment: Text.AlignRight
                                font.family: FiliTheme.font
                                font.pixelSize: FiliTheme.sizeSmall
                                color: FiliTheme.muted
                            }
                            MouseArea {
                                id: recentArea
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: win.openFile(recent.modelData, false)
                            }
                            Accessible.role: Accessible.Button
                            Accessible.name: recent.modelData.split("/").pop()
                        }
                    }
                }
            }
            // A locked document: its password, in place
            Column {
                anchors.centerIn: parent
                z: 5
                visible: win.doc !== null && win.doc.locked
                spacing: FiliTheme.space3
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: Fili.tr("This document is protected by a password")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeTitle
                    font.weight: Font.Light
                    color: FiliTheme.text
                }
                FiliButton { anchors.horizontalCenter: parent.horizontalCenter; label: Fili.tr("Unlock…"); primary: true; onClicked: passwordDialog.ask() }
            }
        }

        // ---- Inspector ------------------------------------------------------------------------------------------------
        Rectangle {
            id: inspector
            anchors { top: markupBar.bottom; bottom: debug.top; right: parent.right }
            width: win.inspectorOpen && win.doc !== null && !win.slideshow ? 300 : 0
            visible: width > 0
            color: FiliTheme.backgroundDeep
            Rectangle {
                width: FiliTheme.borderWidth
                height: parent.height
                color: FiliTheme.divider
            }
            readonly property var info: visible && win.doc && win.doc.revision >= 0 ? JSON.parse(win.doc.metadata()) : null
            Flickable {
                id: inspectorFlick
                anchors { fill: parent; leftMargin: FiliTheme.space4; rightMargin: FiliTheme.space3 }
                contentHeight: inspectorColumn.height + 2 * FiliTheme.space4
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                KineticScroll {}
                Column {
                    id: inspectorColumn
                    y: FiliTheme.space4
                    width: parent.width
                    spacing: FiliTheme.space2
                    Text {
                        width: parent.width
                        text: win.doc ? win.doc.title : ""
                        wrapMode: Text.WrapAnywhere
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        font.weight: FiliTheme.weightAccent
                        color: FiliTheme.text
                    }
                    // Warnings: what the file says about whoever made it
                    Repeater {
                        model: inspector.info ? inspector.info.warnings : []
                        Rectangle {
                            id: warning
                            required property string modelData
                            width: inspectorColumn.width
                            height: warnText.implicitHeight + 2 * FiliTheme.space2
                            radius: FiliTheme.radiusControl
                            color: FiliTheme.alpha(FiliTheme.warning, 0.14)
                            border.width: 1
                            border.color: FiliTheme.alpha(FiliTheme.warning, 0.5)
                            Text {
                                id: warnText
                                anchors { fill: parent; margins: FiliTheme.space2 }
                                text: warning.modelData
                                wrapMode: Text.Wrap
                                font.family: FiliTheme.font
                                font.pixelSize: FiliTheme.sizeSmall
                                color: FiliTheme.text
                            }
                        }
                    }
                    FiliButton {
                        visible: inspector.info !== null && inspector.info.strippable
                        label: Fili.tr("Export without Metadata…")
                        onClicked: win.runAction("export-clean")
                    }
                    Repeater {
                        model: inspector.info ? [[Fili.tr("File"), inspector.info.file], [Fili.tr("Document"), inspector.info.document]] : []
                        Column {
                            id: group
                            required property var modelData
                            width: inspectorColumn.width
                            spacing: FiliTheme.space1
                            visible: modelData[1].length > 0
                            Item { width: 1; height: FiliTheme.space2 }
                            Text {
                                text: group.modelData[0]
                                font.family: FiliTheme.font
                                font.pixelSize: FiliTheme.sizeSmall
                                font.weight: FiliTheme.weightAccent
                                color: FiliTheme.muted
                            }
                            Repeater {
                                model: group.modelData[1]
                                Row {
                                    id: infoRow
                                    required property var modelData
                                    width: group.width
                                    spacing: FiliTheme.space2
                                    Text {
                                        width: 96
                                        text: infoRow.modelData[0]
                                        elide: Text.ElideRight
                                        font.family: FiliTheme.font
                                        font.pixelSize: FiliTheme.sizeSmall
                                        color: FiliTheme.textSecondary
                                    }
                                    Text {
                                        width: parent.width - 96 - FiliTheme.space2
                                        // Times come as "@seconds": shown in the language of the user
                                        text: String(infoRow.modelData[1]).startsWith("@") ? Qt.formatDateTime(new Date(parseInt(infoRow.modelData[1].substring(1)) * 1000), "d MMM yyyy  HH:mm") : infoRow.modelData[1]
                                        wrapMode: Text.WrapAnywhere
                                        font.family: FiliTheme.font
                                        font.pixelSize: FiliTheme.sizeSmall
                                        color: FiliTheme.text
                                    }
                                }
                            }
                        }
                    }
                }
            }
            FiliScrollBar {
                flick: inspectorFlick
                anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
            }
        }

        // Debug panel (View > Debug Logs): the log of the window above the footer
        FiliDebugPanel {
            id: debug
            anchors { bottom: statusbar.top; left: parent.left; right: parent.right }
        }

        // ---- Footer ---------------------------------------------------------------------------------------------------
        Rectangle {
            id: statusbar
            anchors.bottom: parent.bottom
            width: parent.width
            height: win.footerShown || pageField.activeFocus ? FiliTheme.statusHeight : 0
            visible: height > 0
            color: win.attending ? FiliTheme.accentColor : FiliTheme.backgroundDeep
            MouseArea { anchors.fill: parent; z: -1; enabled: win.attending; onClicked: win.attentionText = "" }
            Rectangle {
                width: parent.width
                height: FiliTheme.borderWidth
                color: FiliTheme.divider
            }
            // What the app waits for, over the usual content
            Text {
                anchors { fill: parent; leftMargin: FiliTheme.space3; rightMargin: FiliTheme.space3; topMargin: 1 }
                visible: win.attending
                verticalAlignment: Text.AlignVCenter
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideMiddle
                text: win.attentionText
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                font.weight: FiliTheme.weightAccent
                color: win.onAccent
            }
            // A notice or an error takes the whole bar
            readonly property string message: win.notice !== "" ? win.notice : win.doc && win.doc.changedOnDisk ? Fili.tr("The file changed on disk; your edits are kept until you save or revert") : ""
            readonly property bool alarming: win.noticeError || (win.notice === "" && win.doc !== null && win.doc.changedOnDisk)
            Text {
                anchors { fill: parent; leftMargin: FiliTheme.margin; rightMargin: FiliTheme.margin; topMargin: 1 }
                visible: statusbar.message !== "" && !win.attending && !pageField.activeFocus
                verticalAlignment: Text.AlignVCenter
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideMiddle
                text: statusbar.message
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                font.weight: statusbar.alarming ? FiliTheme.weightAccent : Font.Normal
                color: statusbar.alarming ? FiliTheme.danger : FiliTheme.textSecondary
                MouseArea { anchors.fill: parent; onClicked: win.notice = "" }
            }
            // Where we are: the page (a field: type a number and Return), or the file
            Row {
                id: footLeft
                visible: (statusbar.message === "" || pageField.activeFocus) && !win.attending
                anchors { left: parent.left; leftMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter; verticalCenterOffset: 1 }
                spacing: FiliTheme.space1
                Text {
                    visible: win.hasPages
                    anchors.verticalCenter: parent.verticalCenter
                    text: Fili.tr("Page")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeSmall
                    color: FiliTheme.textSecondary
                }
                Rectangle {
                    visible: win.hasPages
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.max(28, pageField.contentWidth + 2 * FiliTheme.space1 + 2)
                    height: 18
                    radius: FiliTheme.radiusMark
                    color: pageField.activeFocus ? FiliTheme.surface : "transparent"
                    border.width: pageField.activeFocus ? 1 : 0
                    border.color: FiliTheme.accentColor
                    TextInput {
                        id: pageField
                        anchors.centerIn: parent
                        text: win.view ? String(win.view.currentPage + 1) : ""
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeSmall
                        font.weight: FiliTheme.weightAccent
                        color: FiliTheme.text
                        selectByMouse: true
                        selectionColor: FiliTheme.selectionText
                        validator: IntValidator { bottom: 1; top: 99999 }
                        onAccepted: {
                            win.view.goTo(parseInt(text) - 1, 0);
                            win.view.forceActiveFocus();
                        }
                        onActiveFocusChanged: if (!activeFocus) text = Qt.binding(() => win.view ? String(win.view.currentPage + 1) : "")
                        Keys.onEscapePressed: win.view.forceActiveFocus()
                        Accessible.name: Fili.tr("Go to Page")
                    }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: win.hasPages ? Fili.tr("of %1").replace("%1", win.doc.pageCount) : win.doc ? win.doc.path.replace(/^\/home\/[^/]+/, "~") : ""
                    elide: Text.ElideMiddle
                    width: Math.min(implicitWidth, statusbar.width / 2 - FiliTheme.margin - 60)
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeSmall
                    color: FiliTheme.textSecondary
                }
            }
            Text {
                visible: statusbar.message === "" && !win.attending
                anchors { right: parent.right; rightMargin: FiliTheme.margin; left: parent.horizontalCenter; top: parent.top; topMargin: 1; bottom: parent.bottom }
                verticalAlignment: Text.AlignVCenter
                horizontalAlignment: Text.AlignRight
                elide: Text.ElideLeft
                text: {
                    if (!win.doc)
                        return "";
                    if (search.text !== "" && (win.doc.searching || win.doc.query !== "" || win.view.textual))
                        return win.doc.searching ? Fili.tr("Searching…") + "  " + win.hitCount : win.hitCount === 0 ? Fili.tr("Not found") : (win.hitIndex >= 0 ? (win.hitIndex + 1) + " / " : "") + win.hitCount + " " + Fili.tr("found");
                    if (win.doc.selectedText !== "")
                        return win.doc.selectedText.length + " " + Fili.tr("characters selected");
                    const parts = [];
                    if (win.view)
                        parts.push(Math.round(win.view.zoom * 100) + " %");
                    if (win.view && win.view.image && win.view.view)
                        parts.push(Math.round(win.view.view.nativeW) + " × " + Math.round(win.view.view.nativeH) + " px");
                    parts.push(win.doc.path.split(".").pop().toUpperCase());
                    return parts.join("  ·  ");
                }
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.textSecondary
            }
        }

        // ---- Menus, dialogs, About --------------------------------------------------------------------------------------
        FiliWindowPanel {
            id: windowPanel
            anchorRight: width - (toolbar.height - closeButton.height) / 2
            anchorTop: toolbar.height + 1
        }
        FiliMenu {
            id: menu
            onActivated: id => {
                if (id.startsWith("zoom:"))
                    win.view.setZoomPercent(parseInt(id.substring(5)));
                else if (id.startsWith("choice:") && win.choiceField)
                    win.doc.setField(win.choiceField.page, win.choiceField.index, id.substring(7), false);
                else if (id.startsWith("annot-delete:")) {
                    const a = id.split(":");
                    win.doc.deleteAnnotation(parseInt(a[1]), parseInt(a[2]));
                }
                else if (id.startsWith("bookmark-page:"))
                    win.toggleBookmark(parseInt(id.split(":")[1]));
                else if (id === "redact-selection")
                    win.redacted(win.doc.redactSelection());
                else if (id.startsWith("copy-page-text:")) {
                    const p = parseInt(id.split(":")[1]);
                    Fili.copyText(win.doc.pageText(p, p));
                    win.notify(Fili.tr("Copied"));
                } else
                    win.runAction(id);
            }
        }
        FiliAboutCard {
            id: aboutCard
            parent: frame
            appName: "Épreuve"
            tagline: Fili.tr("Reads, checks and marks up documents and pictures")
            iconSource: "qrc:/qt/qml/Fili/Epreuve/icons/fili-preview.svg"
        }
        FiliShortcutsCard {
            id: shortcutsCard
            parent: frame
            groups: [
                { title: Fili.tr("Documents"), rows: [["Ctrl+O", Fili.tr("Open…")], ["Ctrl+Shift+V", Fili.tr("New from Clipboard")], ["Ctrl+P", Fili.tr("Print…")], ["Ctrl+W", Fili.tr("Close Tab")], ["Ctrl+Shift+R", Fili.tr("Reload")], ["Ctrl+S", Fili.tr("Save")]] },
                { title: Fili.tr("Reading"), rows: [["Space / PgDown", Fili.tr("Next screen")], ["Home / End", Fili.tr("First / last page")], ["Ctrl+Alt+G", Fili.tr("Go to Page…")], ["Ctrl+D", Fili.tr("Bookmark This Page")], ["← / →", Fili.tr("Previous / next picture")], ["F5", Fili.tr("Slideshow")]] },
                { title: Fili.tr("Zoom"), rows: [["Ctrl++ / Ctrl+-", Fili.tr("Zoom In / Out")], ["Ctrl+0", Fili.tr("Actual Size")], ["Ctrl+8", Fili.tr("Fit Width")], ["Ctrl+9", Fili.tr("Fit Page")], ["Ctrl+wheel", Fili.tr("Zoom around the pointer")]] },
                { title: Fili.tr("Text"), rows: [["Ctrl+F", Fili.tr("Find")], ["Ctrl+G / Ctrl+Shift+G", Fili.tr("Next / previous")], ["Ctrl+C", Fili.tr("Copy")], ["Ctrl+A", Fili.tr("Select All")]] }
            ]
        }
        // The password of a protected document
        FiliDialog {
            id: passwordDialog
            parent: frame
            title: Fili.tr("Password")
            confirmLabel: Fili.tr("Unlock")
            cardWidth: 360
            property bool wrong: false
            function ask() {
                wrong = false;
                passwordField.text = "";
                open();
                passwordField.forceActiveFocus();
            }
            onAccepted: {
                if (!win.doc.unlock(passwordField.text)) {
                    wrong = true;
                    open();
                    passwordField.forceActiveFocus();
                }
            }
            Text {
                width: parent ? parent.width : 300
                text: passwordDialog.wrong ? Fili.tr("Wrong password, try again") : Fili.tr("%1 is protected").replace("%1", win.doc ? win.doc.title : "")
                wrapMode: Text.Wrap
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: passwordDialog.wrong ? FiliTheme.danger : FiliTheme.textSecondary
            }
            FiliTextField {
                id: passwordField
                width: parent ? parent.width : 300
                secret: true
                placeholder: Fili.tr("Password")
                onAccepted: passwordDialog.accept()
            }
        }
    // Share… (header button, File menu): the document to Facteur, Conversations, Bluetooth or LocalSend (fili-share)
    FiliShareSheet {
        id: shareSheet
        parent: frame
        onSent: name => win.notify(Fili.tr("Sending to %1…").replace("%1", name), false)
    }
        // A text to place (Text, Note of the Markup bar): `then(text)` when confirmed
    FiliDialog {
        id: textDialog
        parent: frame
        confirmLabel: Fili.tr("Place")
        cardWidth: 400
        confirmEnabled: textField.text.trim() !== ""
        property var then: null
        function ask(title, value, cb) {
            textDialog.title = title;
            textField.text = value;
            then = cb;
            open();
            textField.forceActiveFocus();
        }
        onAccepted: if (then) then(textField.text.trim())
        FiliTextField {
            id: textField
            width: parent ? parent.width : 360
            placeholder: Fili.tr("Text")
            onAccepted: textDialog.accept()
        }
    }
    // The signature, drawn once with the mouse or a pen (kept in the state folder of Épreuve, never in a file you share)
    FiliDialog {
        id: signatureDialog
        parent: frame
        title: Fili.tr("Signature")
        confirmLabel: Fili.tr("Keep")
        cardWidth: 460
        confirmEnabled: pad.strokes.length > 0
        property var then: null
        function ask(cb) {
            then = cb;
            pad.strokes = [];
            pad.requestPaint();
            open();
        }
        onAccepted: {
            // Normalised to the box of the strokes: x 0..1, y 0..ratio
            const all = [].concat(...pad.strokes);
            const x0 = Math.min(...all.map(p => p[0])), x1 = Math.max(...all.map(p => p[0]));
            const y0 = Math.min(...all.map(p => p[1])), y1 = Math.max(...all.map(p => p[1]));
            const w = Math.max(1, x1 - x0), h = Math.max(1, y1 - y0);
            const sig = { ratio: h / w, strokes: pad.strokes.map(s => s.map(p => [(p[0] - x0) / w, (p[1] - y0) / h])) };
            Fili.setUiState("signature", JSON.stringify(sig));
            win.notify(Fili.tr("Signature kept: click with the Signature tool to place it"));
            if (then)
                then();
        }
        Text {
            width: parent ? parent.width : 420
            text: Fili.tr("Sign in the box below. It stays on this computer, in the state folder of Épreuve.")
            wrapMode: Text.Wrap
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.textSecondary
        }
        Canvas {
            id: pad
            width: parent ? parent.width : 420
            height: 160
            property var strokes: []
            onPaint: {
                const c = getContext("2d");
                c.reset();
                c.fillStyle = "#ffffff";
                c.fillRect(0, 0, width, height);
                c.strokeStyle = "#cdc8bd";
                c.beginPath();
                c.moveTo(20, height - 36);
                c.lineTo(width - 20, height - 36);
                c.stroke();
                c.strokeStyle = "#1c2a5a";
                c.lineWidth = 2.5;
                c.lineCap = "round";
                c.lineJoin = "round";
                for (const s of strokes) {
                    c.beginPath();
                    c.moveTo(s[0][0], s[0][1]);
                    for (const p of s)
                        c.lineTo(p[0], p[1]);
                    c.stroke();
                }
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.CrossCursor
                onPressed: m => { pad.strokes = pad.strokes.concat([[[m.x, m.y]]]); }
                onPositionChanged: m => {
                    const s = pad.strokes.slice();
                    s[s.length - 1] = s[s.length - 1].concat([[m.x, m.y]]);
                    pad.strokes = s;
                    pad.requestPaint();
                }
            }
        }
        actions: FiliButton { label: Fili.tr("Clear"); onClicked: { pad.strokes = []; pad.requestPaint(); } }
    }
    // Recognise Text…: tesseract reads the pages without text (a scan, a photo of a page) into a searchable copy; the
    // languages from the user's locale, page by page with a progress bar, then Save As… keeps the copy
    FiliDialog {
        id: ocrDialog
        parent: frame
        title: Fili.tr("Recognise Text")
        cardWidth: 440
        property var info: ({ program: false, languages: [], default: "" })
        property alias languages: langField.text
        property int run: -1
        property int page: 0
        property int count: 0
        property var result: null
        readonly property bool busy: run >= 0 && result === null
        confirmLabel: result !== null && result.ok ? Fili.tr("Save As…") : Fili.tr("Recognise")
        confirmEnabled: info.program && !busy && (result !== null ? result.ok && result.read > 0 : langField.text.trim() !== "")
        function ask() {
            info = JSON.parse(Fili.ocrInfo());
            langField.text = Fili.uiState("ocr_languages") !== "" ? Fili.uiState("ocr_languages") : info.default;
            run = -1;
            result = null;
            page = 0;
            count = 0;
            open();
        }
        onAccepted: {
            if (result !== null && result.ok) {
                win.exportAs("ocr");
                return;
            }
            Fili.setUiState("ocr_languages", langField.text.trim());
            result = null;
            run = win.doc.recognise(langField.text.trim());
            // The dialog stays open while it works
            open();
        }
        // Closed while it works: the run stops
        onRejected: if (busy && win.doc) win.doc.recognise("")
        Connections {
            target: win.doc
            function onRecognising(run, page, count) {
                if (run === ocrDialog.run) {
                    ocrDialog.page = page;
                    ocrDialog.count = count;
                }
            }
            function onRecognised(run, json) {
                if (run === ocrDialog.run)
                    ocrDialog.result = JSON.parse(json);
            }
        }
        Text {
            width: parent ? parent.width : 400
            text: !ocrDialog.info.program ? Fili.tr("Recognising text needs tesseract and its languages: sudo xbps-install tesseract-ocr tesseract-ocr-fra tesseract-ocr-eng")
                : ocrDialog.busy ? (ocrDialog.count > 0 ? Fili.tr("Reading page %1 of %2…").replace("%1", ocrDialog.page + 1).replace("%2", ocrDialog.count) : Fili.tr("Preparing…"))
                : ocrDialog.result === null ? Fili.tr("The pages without text are read by tesseract; the copy can then be searched, selected and copied. Pages that already have text stay as they are.")
                : !ocrDialog.result.ok ? ocrDialog.result.error
                : ocrDialog.result.read === 0 ? Fili.tr("Every page already has text: nothing to recognise.")
                : Fili.tr("Pages read: %1 · already text: %2 · searchable copy: %3").replace("%1", ocrDialog.result.read).replace("%2", ocrDialog.result.kept).replace("%3", ocrDialog.result.size_text)
            wrapMode: Text.Wrap
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: ocrDialog.result !== null && !ocrDialog.result.ok ? FiliTheme.danger : FiliTheme.textSecondary
        }
        FiliProgressBar {
            width: parent ? parent.width : 400
            visible: ocrDialog.busy
            indeterminate: ocrDialog.count === 0
            value: ocrDialog.count > 0 ? ocrDialog.page / ocrDialog.count : 0
        }
        Row {
            visible: ocrDialog.info.program && ocrDialog.result === null && !ocrDialog.busy
            spacing: FiliTheme.space2
            Text { anchors.verticalCenter: parent.verticalCenter; text: Fili.tr("Languages"); font.family: FiliTheme.font; font.pixelSize: FiliTheme.size; color: FiliTheme.text }
            FiliTextField {
                id: langField
                width: 160
                placeholder: "fra+eng"
                onAccepted: ocrDialog.accept()
            }
            Text {
                anchors.verticalCenter: parent.verticalCenter
                width: 160
                text: Fili.tr("installed: %1").replace("%1", ocrDialog.info.languages.join(", "))
                elide: Text.ElideRight
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.textSecondary
            }
        }
    }
    // Compare With…: another open tab (a document or a picture), or a file opened for it
    FiliDialog {
        id: compareDialog
        parent: frame
        title: Fili.tr("Compare With")
        showConfirm: false
        cardWidth: 420
        property var others: []
        function ask() {
            others = win.tabs.filter(t => t.doc !== win.doc && (t.doc.kind === "paged" || t.doc.kind === "image"));
            open();
        }
        Text {
            width: parent ? parent.width : 380
            text: compareDialog.others.length > 0 ? Fili.tr("Compare %1 with:").replace("%1", win.doc ? win.doc.title : "") : Fili.tr("Choose the other version of %1.").replace("%1", win.doc ? win.doc.title : "")
            wrapMode: Text.Wrap
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.textSecondary
        }
        Repeater {
            model: compareDialog.others
            FiliButton {
                required property var modelData
                label: modelData.doc.title
                onClicked: {
                    compareDialog.close();
                    compareView.start(win.doc, modelData.doc);
                }
            }
        }
        actions: FiliButton {
            label: Fili.tr("Choose a File…")
            onClicked: {
                compareDialog.close();
                compareFileDialog.open();
            }
        }
    }
    LightTable {
        id: lightTable
        parent: frame
        onClosed: if (win.view) win.view.forceActiveFocus()
        onOpenRequested: p => win.openFile(p, false)
        onNotice: (text, error) => win.notify(text, error)
    }
    CompareView {
        id: compareView
        parent: frame
        onClosed: if (win.view) win.view.forceActiveFocus()
    }
    // Reduce File Size: a copy under a size in MB (the limit of a mail, of a form), computed while the dialog is open and its
    // size shown before anything is written; Save As… then keeps it as a new file
    FiliDialog {
        id: reduceDialog
        parent: frame
        title: Fili.tr("Reduce File Size")
        confirmLabel: Fili.tr("Save As…")
        cardWidth: 420
        // The run waited for (EpDocument.reduce), and the answer of the last one
        property int run: -1
        property var result: null
        // Size of the file in MB, and the usual limits under it (mail services, forms, uploads)
        property real fileMb: 0
        readonly property var presets: [1, 2, 5, 10, 25, 50, 100].filter(m => m < fileMb)
        readonly property bool busy: run >= 0 && result === null
        readonly property real megabytes: parseFloat(targetField.text.replace(",", "."))
        confirmEnabled: result !== null && result.ok && !result.already
        function ask() {
            const size = JSON.parse(Fili.fileInfo(win.doc.path)).size / 1e6;
            fileMb = size;
            const kept = parseFloat(Fili.uiState("reduce-mb"));
            // The last target, or half of the file
            const mb = kept > 0 && kept < size ? kept : Number((size / 2).toPrecision(2));
            targetField.text = String(mb);
            open();
            targetField.forceActiveFocus();
            compute();
        }
        function compute() {
            if (!(megabytes > 0))
                return;
            result = null;
            run = win.doc.reduce(megabytes);
        }
        onAccepted: {
            Fili.setUiState("reduce-mb", String(megabytes));
            win.exportAs("reduced");
        }
        onRejected: run = -1
        Connections {
            target: win.doc
            function onReduced(run, json) {
                if (run === reduceDialog.run)
                    reduceDialog.result = JSON.parse(json);
            }
        }
        Timer {
            id: reduceTimer
            interval: 600
            onTriggered: reduceDialog.compute()
        }
        Row {
            spacing: FiliTheme.space2
            Text { anchors.verticalCenter: parent.verticalCenter; text: Fili.tr("Under"); font.family: FiliTheme.font; font.pixelSize: FiliTheme.size; color: FiliTheme.text }
            FiliTextField {
                id: targetField
                width: 96
                placeholder: "MB"
                onTextEdited: reduceTimer.restart()
                onAccepted: {
                    reduceTimer.stop();
                    if (reduceDialog.confirmEnabled)
                        reduceDialog.accept();
                    else
                        reduceDialog.compute();
                }
            }
            Text { anchors.verticalCenter: parent.verticalCenter; text: Fili.tr("MB"); font.family: FiliTheme.font; font.pixelSize: FiliTheme.size; color: FiliTheme.textSecondary }
        }
        // The usual limits as the notches of a slider (the field above stays for an exact size): moving it fills the field,
        // letting it go computes
        Item {
            width: parent ? parent.width : 380
            height: presetSlider.height + FiliTheme.space1 + FiliTheme.sizeSmall + 4
            visible: reduceDialog.presets.length > 1
            readonly property int last: reduceDialog.presets.length - 1
            FiliSlider {
                id: presetSlider
                width: parent.width
                steps: parent.last
                // The notch of the size in the field (the nearest one under it)
                value: {
                    const p = reduceDialog.presets;
                    let i = 0;
                    while (i < p.length - 1 && p[i + 1] <= reduceDialog.megabytes)
                        i++;
                    return parent.last > 0 ? i / parent.last : 0;
                }
                onMoved: v => {
                    targetField.text = String(reduceDialog.presets[Math.round(v * parent.last)]);
                    reduceTimer.restart();
                }
                onReleased: {
                    reduceTimer.stop();
                    reduceDialog.compute();
                }
            }
            Repeater {
                model: reduceDialog.presets
                Text {
                    required property int index
                    required property int modelData
                    y: presetSlider.height + FiliTheme.space1
                    x: Math.max(0, Math.min(presetSlider.width - width, index / Math.max(1, reduceDialog.presets.length - 1) * presetSlider.width - width / 2))
                    text: modelData
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeSmall
                    color: reduceDialog.megabytes === modelData ? FiliTheme.text : FiliTheme.textSecondary
                }
            }
        }
        // What the copy will weigh, or why not
        Text {
            width: parent ? parent.width : 380
            wrapMode: Text.Wrap
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            readonly property var r: reduceDialog.result
            color: r && (!r.ok || !r.reached) ? FiliTheme.danger : FiliTheme.textSecondary
            text: reduceDialog.busy ? Fili.tr("Computing the smallest copy…")
                : !r ? ""
                : !r.ok ? r.error
                : r.already ? Fili.tr("%1 is already under that size (%2).").replace("%1", win.doc ? win.doc.title : "").replace("%2", r.original_text)
                : (r.reached ? Fili.tr("The copy will weigh %1 instead of %2.") : Fili.tr("The smallest copy weighs %1 (%2 now): not under the size asked.")).replace("%1", r.size_text).replace("%2", r.original_text)
        }
        Text {
            width: parent ? parent.width : 380
            visible: text !== ""
            wrapMode: Text.Wrap
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeSmall
            color: FiliTheme.textSecondary
            text: reduceDialog.result && reduceDialog.result.ok && !reduceDialog.result.already
                ? reduceDialog.result.detail.charAt(0).toUpperCase() + reduceDialog.result.detail.slice(1)
                : ""
        }
    }
    // New size of a picture, its proportions kept
    FiliDialog {
        id: resizeDialog
        parent: frame
        title: Fili.tr("Resize")
        confirmLabel: Fili.tr("Resize")
        cardWidth: 340
        property real ratio: 1
        function ask() {
            const v = win.view.view;
            ratio = v.nativeH / Math.max(1, v.nativeW);
            widthField.text = String(Math.round(v.nativeW));
            heightField.text = String(Math.round(v.nativeH));
            open();
            widthField.forceActiveFocus();
        }
        confirmEnabled: parseInt(widthField.text) > 0 && parseInt(heightField.text) > 0
        onAccepted: win.imageGeometry({ op: "resize", w: parseInt(widthField.text), h: parseInt(heightField.text) })
        Row {
            spacing: FiliTheme.space2
            FiliTextField { id: widthField; width: 120; placeholder: Fili.tr("Width"); onTextEdited: heightField.text = String(Math.round(parseInt(text) * resizeDialog.ratio) || "") }
            Text { anchors.verticalCenter: parent.verticalCenter; text: "×"; font.family: FiliTheme.font; font.pixelSize: FiliTheme.size; color: FiliTheme.textSecondary }
            FiliTextField { id: heightField; width: 120; placeholder: Fili.tr("Height"); onTextEdited: widthField.text = String(Math.round(parseInt(text) / resizeDialog.ratio) || "") }
            Text { anchors.verticalCenter: parent.verticalCenter; text: "px"; font.family: FiliTheme.font; font.pixelSize: FiliTheme.size; color: FiliTheme.textSecondary }
        }
    }
    // Closing a document with edits: save them or not
        FiliDialog {
            id: unsavedDialog
            parent: frame
            title: Fili.tr("Unsaved changes")
            confirmLabel: Fili.tr("Save")
            cardWidth: 420
            // The tab to close, or -2 to quit
            property int target: -1
            function ask(i) {
                target = i;
                open();
            }
            onAccepted: {
                const t = target;
                win.saveCurrent(() => t === -2 ? win.quit() : win.closeTab(t, false));
            }
            actions: FiliButton {
                label: Fili.tr("Don't Save")
                onClicked: {
                    unsavedDialog.close();
                    if (unsavedDialog.target === -2)
                        win.leave();
                    else
                        win.closeTab(unsavedDialog.target, true);
                }
            }
            Text {
                width: parent ? parent.width : 380
                text: Fili.tr("%1 has edits that are not saved.").replace("%1", win.doc ? win.doc.title : "")
                wrapMode: Text.Wrap
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.textSecondary
            }
        }
        FileDialog {
            id: openDialog
            title: Fili.tr("Open")
            fileMode: FileDialog.OpenFiles
            nameFilters: [Fili.tr("Documents and pictures") + " (*.pdf *.epub *.cbz *.xps *.fb2 *.png *.jpg *.jpeg *.gif *.webp *.avif *.heic *.jxl *.svg *.tif *.tiff *.bmp *.txt *.md *.csv *.tsv *.ttf *.otf *.ttc)", Fili.tr("All files") + " (*)"]
            onAccepted: {
                for (const u of selectedFiles)
                    win.openFile(decodeURIComponent(String(u).replace(/^file:\/\//, "")), false);
            }
        }
        FileDialog {
            id: compareFileDialog
            title: Fili.tr("Compare With")
            fileMode: FileDialog.OpenFile
            nameFilters: [Fili.tr("Documents and pictures") + " (*.pdf *.epub *.cbz *.xps *.png *.jpg *.jpeg *.webp *.tif *.tiff *.bmp)", Fili.tr("All files") + " (*)"]
            onAccepted: {
                const first = win.doc;
                if (win.openFile(decodeURIComponent(String(selectedFile).replace(/^file:\/\//, "")), false) && win.doc !== first)
                    compareView.start(first, win.doc);
            }
        }
        FileDialog {
            id: insertDialog
            title: Fili.tr("Insert Pages from File")
            fileMode: FileDialog.OpenFiles
            nameFilters: [Fili.tr("Documents and pictures") + " (*.pdf *.epub *.cbz *.xps *.png *.jpg *.jpeg *.tif *.tiff *.bmp)", Fili.tr("All files") + " (*)"]
            onAccepted: {
                let at = win.targetPages().length > 0 ? win.targetPages().slice(-1)[0] + 1 : -1;
                for (const u of selectedFiles) {
                    const before = win.doc.pageCount;
                    const err = win.doc.insertFile(decodeURIComponent(String(u).replace(/^file:\/\//, "")), at);
                    if (err !== "") {
                        win.notify(err, true);
                        return;
                    }
                    if (at >= 0)
                        at += win.doc.pageCount - before;
                }
                win.notify(Fili.tr("Pages inserted (Ctrl+Z to undo)"));
            }
        }
        FileDialog {
            id: exportDialog
            fileMode: FileDialog.SaveFile
            onAccepted: done(win.exportKind, decodeURIComponent(String(selectedFile).replace(/^file:\/\//, "")))
            // The export of kind `k` written to `path` (the chooser accepted, or `ctl action export-pdf FILE`)
            function done(k, path) {
                if (k === "image") {
                    // The picture with its marks drawn in, written in the format of the chosen name (PNG, JPEG, WebP, TIFF, PDF)
                    win.composeImage(png => {
                        const e = win.doc.saveImage(png, path);
                        win.notify(e === "" ? Fili.tr("Exported: %1").replace("%1", path.split("/").pop()) : e, e !== "");
                    });
                    return;
                }
                if (k === "pdf") {
                    win.writePdf(path, e => win.notify(e === "" ? Fili.tr("Exported: %1").replace("%1", path.split("/").pop()) : e, e !== ""));
                    return;
                }
                const err = k === "clean" ? win.doc.exportClean(path) : k === "reduced" ? win.doc.keepReduced(reduceDialog.result.path, path) : k === "ocr" ? win.doc.keepReduced(ocrDialog.result.path, path) : k === "extract" ? win.doc.extractPages(JSON.stringify(win.targetPages()), path) : win.doc.saveAs(path);
                const said = k === "save-as" ? Fili.tr("Saved as %1") : Fili.tr("Exported: %1");
                win.notify(err === "" ? said.replace("%1", path.split("/").pop()) : err, err !== "");
            }
        }
    }

    // The page being dragged from the sidebar: a small card under the pointer
    Rectangle {
        id: ghost
        parent: frame
        property int page: -1
        property int docId: 0
        visible: Drag.active
        z: 400
        width: 64
        height: 80
        radius: FiliTheme.radiusControl
        color: FiliTheme.surface
        border.width: 1
        border.color: FiliTheme.accentColor
        opacity: 0.9
        Drag.keys: ["text/uri-list"]
        Drag.hotSpot.x: width / 2
        Drag.hotSpot.y: height / 2
        Drag.source: ghost
        Text {
            anchors.centerIn: parent
            text: ghost.page + 1
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeTitle
            color: FiliTheme.text
        }
    }

    // Button labels of the kit (showTip / hideTip): drawn by the window
    function showTip(owner, text) { tooltip.show(owner, { text: text }); }
    function hideTip(owner) { tooltip.hide(owner); }
    FiliTooltip { id: tooltip }

    // The Print panel; a window started only to print closes once the job is sent or cancelled
    PrintPanel {
        id: printPanel
        parent: frame
        onFinished: (sent, message, error) => {
            if (quitAfter && win.tabs.length === 0) {
                if (message !== "")
                    Fili.desktopNotify(message);
                Qt.quit();
            } else if (message !== "")
                win.notify(message, error);
        }
    }

    Component.onCompleted: {
        for (const f of JSON.parse(Fili.startFiles()))
            openFile(f, false);
        if (Fili.startPrintJob() !== "")
            printJob(Fili.startPrintJob(), true);
        if (Fili.startClipboard())
            pasteNew();
        contextTimer.restart();
    }
}
