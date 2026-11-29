// Compare two versions (File > Compare With…): a sheet over the window with three modes. Changes: the line diff of the
// texts, GitHub's way (removed lines on red, added on green, the changed words marked), a click shows the page. Overlay: one
// page of each at the same scale, the ink both share faded, ink only in the old version red, only in the new one green, each
// changed place framed. Side by side: the two pages. The older file (by date) is the old version. Left/Right turn both pages,
// Esc closes. The work runs in Rust off the interface thread (Fili.compareText / comparePage, src/compare.rs).
import QtQuick
import Fili.Epreuve
import Fili.UI

Rectangle {
    id: cmp
    visible: false
    color: FiliTheme.background
    z: 240
    focus: visible
    anchors.fill: parent

    property var oldDoc: null
    property var newDoc: null
    property string mode: "changes"
    property int pageOld: 0
    property int pageNew: 0
    // Answers of the Rust side, and the runs they are for
    property var changes: []
    property var rows: []
    property bool truncated: false
    property bool textBusy: false
    property var result: null
    property int textRun: 0
    property int pageRun: 0
    readonly property bool hasText: oldDoc !== null && newDoc !== null && oldDoc.kind === "paged" && newDoc.kind === "paged"
    readonly property int countOld: oldDoc ? Math.max(1, oldDoc.pageCount) : 1
    readonly property int countNew: newDoc ? Math.max(1, newDoc.pageCount) : 1
    readonly property int pages: Math.max(countOld, countNew)
    signal closed()

    function idOf(d) { return d.kind === "paged" ? d.docId : 0; }
    function fileOf(d) { return d.kind === "image" ? d.display : d.path; }
    // `a` and `b`: two open documents; the one modified first is the old version
    function start(a, b) {
        const ma = JSON.parse(Fili.fileInfo(a.path)).modified, mb = JSON.parse(Fili.fileInfo(b.path)).modified;
        oldDoc = ma <= mb ? a : b;
        newDoc = ma <= mb ? b : a;
        changes = [];
        rows = [];
        truncated = false;
        result = null;
        pageOld = 0;
        pageNew = 0;
        mode = hasText ? "changes" : "overlay";
        visible = true;
        forceActiveFocus();
        if (hasText) {
            textBusy = true;
            Fili.compareText(++textRun, oldDoc.docId, newDoc.docId);
        }
        render();
    }
    function close() {
        visible = false;
        closed();
    }
    function render() {
        if (!visible || !oldDoc || !newDoc)
            return;
        result = null;
        const w = Math.round((mode === "side" ? stage.width / 2 : stage.width) * Screen.devicePixelRatio);
        Fili.comparePage(++pageRun, idOf(oldDoc), fileOf(oldDoc), pageOld, idOf(newDoc), fileOf(newDoc), pageNew, Math.max(200, w));
    }
    // Both pages to page `i` (each kept within its document)
    function turnTo(i) {
        i = Math.max(0, Math.min(pages - 1, i));
        pageOld = Math.min(i, countOld - 1);
        pageNew = Math.min(i, countNew - 1);
        render();
    }
    function show(change) {
        pageOld = change.page_old;
        pageNew = change.page_new;
        mode = "overlay";
        render();
    }
    onModeChanged: if (mode !== "changes") render()

    Connections {
        target: Fili
        function onCompared(run, json) {
            if (run !== cmp.textRun)
                return;
            const r = JSON.parse(json);
            cmp.changes = r.changes;
            cmp.rows = r.rows || [];
            cmp.truncated = r.truncated;
            cmp.textBusy = false;
        }
        function onComparedPage(run, json) {
            if (run === cmp.pageRun)
                cmp.result = JSON.parse(json);
        }
    }
    Keys.onEscapePressed: close()
    Keys.onLeftPressed: turnTo(Math.max(pageOld, pageNew) - 1)
    Keys.onRightPressed: turnTo(Math.max(pageOld, pageNew) + 1)
    // Clicks do not reach the window below
    MouseArea { anchors.fill: parent }

    // ---- Header ----------------------------------------------------------------------------------------------------
    Item {
        id: head
        anchors { left: parent.left; right: parent.right; top: parent.top }
        height: 44
        Column {
            anchors { left: parent.left; leftMargin: FiliTheme.margin; right: modes.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            Text {
                width: parent.width
                text: Fili.tr("Compare")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                font.weight: FiliTheme.weightAccent
                color: FiliTheme.text
            }
            Text {
                width: parent.width
                text: cmp.oldDoc && cmp.newDoc ? Fili.tr("%1 (old) → %2 (new)").replace("%1", cmp.oldDoc.title).replace("%2", cmp.newDoc.title) : ""
                elide: Text.ElideMiddle
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.textSecondary
            }
        }
        FiliViewSwitch {
            id: modes
            anchors { right: closeButton.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            mode: cmp.mode
            modes: cmp.hasText
                ? [{ key: "changes", icon: "menu", tip: Fili.tr("Changes") }, { key: "overlay", icon: "layers", tip: Fili.tr("Overlay") }, { key: "side", icon: "layout-right", tip: Fili.tr("Side by Side") }]
                : [{ key: "overlay", icon: "layers", tip: Fili.tr("Overlay") }, { key: "side", icon: "layout-right", tip: Fili.tr("Side by Side") }]
            onChose: m => cmp.mode = m
        }
        FiliIconButton {
            id: closeButton
            anchors { right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
            name: "x"
            tip: Fili.tr("Close")
            onClicked: cmp.close()
        }
        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: FiliTheme.border }
    }

    // ---- Changes ---------------------------------------------------------------------------------------------------
    Item {
        anchors { left: parent.left; right: parent.right; top: head.bottom; bottom: foot.top }
        visible: cmp.mode === "changes"
        Text {
            id: summary
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: FiliTheme.margin }
            wrapMode: Text.Wrap
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.textSecondary
            readonly property int removed: cmp.changes.filter(c => c.new === "").length
            readonly property int added: cmp.changes.filter(c => c.old === "").length
            text: cmp.textBusy ? Fili.tr("Comparing the texts…")
                : cmp.changes.length === 0 ? Fili.tr("The texts are the same. The pictures may still differ: see Overlay.")
                : [Fili.tr("%1 changes").replace("%1", cmp.changes.length)].concat(
                    [[cmp.changes.length - removed - added, Fili.tr("%1 replaced")], [removed, Fili.tr("%1 removed")], [added, Fili.tr("%1 added")]]
                        .filter(k => k[0] > 0).map(k => k[1].replace("%1", k[0]))).join(" · ")
                    + (cmp.truncated ? " · " + Fili.tr("only the first ones are listed") : "")
        }
        // The line diff, GitHub's way: each group under its page, lines both versions share in plain, removed lines on red,
        // added lines on green, and inside a changed line the words that changed marked stronger. A click shows the page.
        ListView {
            id: list
            anchors { left: parent.left; right: parent.right; top: summary.bottom; bottom: parent.bottom; topMargin: FiliTheme.space2 }
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: cmp.rows
            KineticScroll {}
            delegate: Item {
                id: row
                required property var modelData
                required property int index
                readonly property string k: modelData.k
                readonly property real gutter: 40
                width: list.width
                height: k === "p" ? 36 : Math.max(24, line.implicitHeight + 6)
                // Page heading
                Rectangle {
                    visible: row.k === "p"
                    anchors { fill: parent; topMargin: row.index > 0 ? FiliTheme.space2 : 0 }
                    color: FiliTheme.alpha(FiliTheme.accentColor, 0.10)
                    Text {
                        anchors { left: parent.left; leftMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
                        text: row.k !== "p" ? "" : row.modelData.old === row.modelData.new
                            ? Fili.tr("Page %1").replace("%1", row.modelData.old + 1)
                            : Fili.tr("Page %1 (old), %2 (new)").replace("%1", row.modelData.old + 1).replace("%2", row.modelData.new + 1)
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeSmall
                        font.weight: FiliTheme.weightAccent
                        color: FiliTheme.textSecondary
                    }
                }
                // A line: its background by its kind, the line numbers of each version, the sign, the text
                Rectangle {
                    visible: row.k !== "p"
                    anchors.fill: parent
                    color: row.k === "-" ? FiliTheme.alpha("#d73a3a", 0.13) : row.k === "+" ? FiliTheme.alpha("#2e9650", 0.15) : rowArea.containsMouse ? FiliTheme.hoverFill : "transparent"
                    Row {
                        id: numbers
                        anchors { left: parent.left; leftMargin: FiliTheme.space2; top: parent.top; topMargin: 3 }
                        Repeater {
                            model: row.k === "p" ? [] : [row.k === "+" ? "" : row.modelData.o, row.k === "-" ? "" : row.modelData.n]
                            Text {
                                required property var modelData
                                width: row.gutter
                                horizontalAlignment: Text.AlignRight
                                rightPadding: FiliTheme.space2
                                text: modelData
                                font.family: FiliTheme.mono
                                font.pixelSize: FiliTheme.sizeSmall
                                color: FiliTheme.muted
                            }
                        }
                        Text {
                            width: 18
                            horizontalAlignment: Text.AlignHCenter
                            text: row.k === " " ? "" : row.k === "-" ? "−" : "+"
                            font.family: FiliTheme.mono
                            font.pixelSize: FiliTheme.sizeSmall
                            color: row.k === "-" ? "#d73a3a" : "#2e9650"
                        }
                    }
                    Text {
                        id: line
                        anchors { left: numbers.right; leftMargin: FiliTheme.space1; right: parent.right; rightMargin: FiliTheme.margin; top: parent.top; topMargin: 3 }
                        function esc(t) { return t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;"); }
                        // The changed words on a stronger background
                        readonly property string strong: row.k === "-" ? "rgba(215, 58, 58, 0.42)" : "rgba(46, 150, 80, 0.45)"
                        text: row.k === "p" ? "" : row.modelData.parts.map(p => p[1] ? "<span style=\"background-color: " + strong + "\">" + esc(p[0]) + "</span>" : esc(p[0])).join("")
                        textFormat: Text.RichText
                        wrapMode: Text.Wrap
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        color: row.k === " " ? FiliTheme.textSecondary : FiliTheme.text
                    }
                }
                MouseArea {
                    id: rowArea
                    anchors.fill: parent
                    enabled: row.k !== "p"
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: cmp.show({ page_old: row.modelData.po, page_new: row.modelData.pn })
                }
            }
        }
        FiliScrollBar { flick: list; anchors { top: list.top; bottom: list.bottom; right: list.right } }
    }

    // ---- Overlay and side by side ----------------------------------------------------------------------------------
    Item {
        id: stage
        anchors { left: parent.left; right: parent.right; top: head.bottom; bottom: foot.top; margins: FiliTheme.margin }
        visible: cmp.mode !== "changes"
        onWidthChanged: resize.restart()
        Timer { id: resize; interval: 300; onTriggered: cmp.render() }
        Image {
            anchors.fill: parent
            visible: cmp.mode === "overlay"
            fillMode: Image.PreserveAspectFit
            asynchronous: true
            cache: false
            source: cmp.result && cmp.result.ok ? "file://" + cmp.result.overlay : ""
        }
        Row {
            anchors.fill: parent
            visible: cmp.mode === "side"
            spacing: FiliTheme.space3
            Repeater {
                model: ["old", "new"]
                Column {
                    id: side
                    required property string modelData
                    width: (stage.width - FiliTheme.space3) / 2
                    height: stage.height
                    spacing: FiliTheme.space1
                    Text {
                        width: parent.width
                        horizontalAlignment: Text.AlignHCenter
                        text: side.modelData === "old" ? Fili.tr("Old · page %1").replace("%1", cmp.pageOld + 1) : Fili.tr("New · page %1").replace("%1", cmp.pageNew + 1)
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeSmall
                        color: FiliTheme.textSecondary
                    }
                    Image {
                        width: parent.width
                        height: parent.height - FiliTheme.sizeSmall - FiliTheme.space2
                        fillMode: Image.PreserveAspectFit
                        asynchronous: true
                        cache: false
                        source: cmp.result && cmp.result.ok ? "file://" + cmp.result[side.modelData] : ""
                    }
                }
            }
        }
        Text {
            anchors.centerIn: parent
            visible: cmp.result === null || !cmp.result.ok
            text: cmp.result === null ? Fili.tr("Rendering…") : (cmp.result.error || "")
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: cmp.result === null ? FiliTheme.textSecondary : FiliTheme.danger
        }
    }

    // ---- Footer: pages, share changed, legend ----------------------------------------------------------------------
    Rectangle {
        id: foot
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 28
        color: FiliTheme.backgroundDeep
        Row {
            anchors { left: parent.left; leftMargin: FiliTheme.space2; verticalCenter: parent.verticalCenter }
            spacing: FiliTheme.space1
            visible: cmp.mode !== "changes"
            FiliIconButton { name: "chevron-left"; tip: Fili.tr("Previous Page"); enabledState: Math.max(cmp.pageOld, cmp.pageNew) > 0; onClicked: cmp.turnTo(Math.max(cmp.pageOld, cmp.pageNew) - 1) }
            FiliIconButton { name: "chevron-right"; tip: Fili.tr("Next Page"); enabledState: Math.max(cmp.pageOld, cmp.pageNew) < cmp.pages - 1; onClicked: cmp.turnTo(Math.max(cmp.pageOld, cmp.pageNew) + 1) }
            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: cmp.pageOld === cmp.pageNew
                    ? Fili.tr("Page %1 of %2").replace("%1", cmp.pageOld + 1).replace("%2", cmp.pages)
                    : Fili.tr("Page %1 (old) and %2 (new)").replace("%1", cmp.pageOld + 1).replace("%2", cmp.pageNew + 1)
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.textSecondary
            }
        }
        Row {
            anchors { right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
            spacing: FiliTheme.space3
            visible: cmp.mode === "overlay"
            Text {
                anchors.verticalCenter: parent.verticalCenter
                visible: cmp.result !== null && cmp.result.ok
                text: cmp.result && cmp.result.ok
                    ? (cmp.result.zones === 0 ? Fili.tr("No visible change") : (cmp.result.zones === 1 ? Fili.tr("1 place changed") : Fili.tr("%1 places changed").replace("%1", cmp.result.zones))
                        + " · " + (cmp.result.changed < 0.001 ? Fili.tr("under 0.1 % of the page") : Fili.tr("%1 % of the page").replace("%1", (cmp.result.changed * 100).toFixed(1))))
                    : ""
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.textSecondary
            }
            Repeater {
                model: [["#d73a3a", Fili.tr("Only in the old")], ["#2e9650", Fili.tr("Only in the new")], ["#f09600", Fili.tr("Changed place")]]
                Row {
                    required property var modelData
                    anchors.verticalCenter: parent ? parent.verticalCenter : undefined
                    spacing: FiliTheme.space1
                    Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 10; height: 10; radius: 2; color: parent.modelData[0] }
                    Text { text: parent.modelData[1]; font.family: FiliTheme.font; font.pixelSize: FiliTheme.sizeSmall; color: FiliTheme.textSecondary }
                }
            }
        }
    }
}
