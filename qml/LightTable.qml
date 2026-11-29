// Light table (View > Light Table): the pictures of a folder in a grid, sorted from the keyboard like slides on a light box.
// P keeps, X rejects, U clears, the arrows move, Space shows the picture big (again: back to the grid), Return opens it in a tab,
// Esc closes. The marks stay per folder between two launches; Move Rejected to Trash sends the rejected ones to the Trash in
// one fili-tx transaction (`fili-tx undo` brings them back). RAW photos show the preview they carry (Fili.previewOf).
import QtQuick
import Fili.Epreuve
import Fili.UI

Rectangle {
    id: lt
    visible: false
    color: FiliTheme.background
    z: 240
    focus: visible
    anchors.fill: parent

    property string folder: ""
    property var files: []
    // path -> "keep" | "reject"
    property var marks: ({})
    property string filter: "all"
    property bool big: false
    readonly property var shown: filter === "all" ? files : files.filter(f => (marks[f] || "none") === filter)
    readonly property string current: grid.currentIndex >= 0 && grid.currentIndex < shown.length ? shown[grid.currentIndex] : ""
    readonly property int kept: files.filter(f => marks[f] === "keep").length
    readonly property int rejected: files.filter(f => marks[f] === "reject").length
    signal closed()
    signal openRequested(string path)
    signal notice(string text, bool error)

    // The folder of `path` (a picture), the grid on it
    function start(path) {
        files = JSON.parse(Fili.siblings(path));
        folder = path.replace(/\/[^/]*$/, "");
        const kept = Fili.uiState("lighttable:" + folder);
        try { marks = kept !== "" ? JSON.parse(kept) : {}; } catch (e) { marks = {}; }
        filter = "all";
        big = false;
        visible = true;
        grid.currentIndex = Math.max(0, files.indexOf(path));
        grid.positionViewAtIndex(grid.currentIndex, GridView.Contain);
        grid.forceActiveFocus();
    }
    function close() {
        visible = false;
        closed();
    }
    function at(i) { grid.currentIndex = Math.max(0, Math.min(shown.length - 1, i)); }
    function mark(kind) {
        if (current === "")
            return;
        const m = Object.assign({}, marks);
        if (kind === "none")
            delete m[current];
        else
            m[current] = kind;
        // Only the marks of files still there are kept
        for (const k of Object.keys(m))
            if (!files.includes(k))
                delete m[k];
        marks = m;
        Fili.setUiState("lighttable:" + folder, JSON.stringify(m));
        // On to the next picture, like a sorting session (the filtered list may lose the current one)
        if (filter === "all" && grid.currentIndex < shown.length - 1)
            grid.currentIndex++;
    }
    function trashRejected() {
        const list = files.filter(f => marks[f] === "reject");
        const r = JSON.parse(Fili.trashFiles(JSON.stringify(list)));
        if (!r.ok) {
            notice(r.error, true);
            return;
        }
        files = files.filter(f => !list.includes(f) || Fili.exists(f));
        const m = Object.assign({}, marks);
        for (const f of list)
            delete m[f];
        marks = m;
        Fili.setUiState("lighttable:" + folder, JSON.stringify(m));
        notice(Fili.tr("%1 pictures moved to the Trash (fili-tx undo brings them back)").replace("%1", r.count), false);
    }

    Keys.onPressed: e => {
        if (confirm.visible)
            return;
        if (e.key === Qt.Key_Escape)
            big ? big = false : close();
        else if (e.key === Qt.Key_P)
            mark("keep");
        else if (e.key === Qt.Key_X)
            mark("reject");
        else if (e.key === Qt.Key_U)
            mark("none");
        else if (e.key === Qt.Key_Space)
            big = !big;
        else if ((e.key === Qt.Key_Return || e.key === Qt.Key_Enter) && current !== "") {
            const p = current;
            close();
            openRequested(p);
        } else if (big && (e.key === Qt.Key_Left || e.key === Qt.Key_Right))
            grid.currentIndex = Math.max(0, Math.min(shown.length - 1, grid.currentIndex + (e.key === Qt.Key_Right ? 1 : -1)));
        else
            return;
        e.accepted = true;
    }
    MouseArea { anchors.fill: parent }

    // ---- Header ----------------------------------------------------------------------------------------------------
    Item {
        id: head
        anchors { left: parent.left; right: parent.right; top: parent.top }
        height: 44
        Column {
            anchors { left: parent.left; leftMargin: FiliTheme.margin; right: filters.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            Text {
                width: parent.width
                text: Fili.tr("Light Table")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                font.weight: FiliTheme.weightAccent
                color: FiliTheme.text
            }
            Text {
                width: parent.width
                text: lt.folder.split("/").pop() + " · " + Fili.tr("P keep · X reject · U clear · Space enlarge · Return open")
                elide: Text.ElideRight
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: FiliTheme.textSecondary
            }
        }
        FiliViewSwitch {
            id: filters
            anchors { right: closeButton.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            mode: lt.filter
            modes: [{ key: "all", icon: "image", tip: Fili.tr("All") }, { key: "keep", icon: "check", tip: Fili.tr("Kept") }, { key: "reject", icon: "x", tip: Fili.tr("Rejected") }, { key: "none", icon: "square-dashed", tip: Fili.tr("Not sorted yet") }]
            onChose: m => {
                lt.filter = m;
                grid.currentIndex = 0;
                grid.forceActiveFocus();
            }
        }
        FiliIconButton {
            id: closeButton
            anchors { right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
            name: "x"
            tip: Fili.tr("Close")
            onClicked: lt.close()
        }
        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: FiliTheme.border }
    }

    // ---- Grid --------------------------------------------------------------------------------------------------------
    GridView {
        id: grid
        anchors { left: parent.left; right: parent.right; top: head.bottom; bottom: foot.top; leftMargin: FiliTheme.margin; topMargin: FiliTheme.space3 }
        visible: !lt.big
        clip: true
        focus: true
        model: lt.shown
        cellWidth: Math.floor(width / Math.max(1, Math.floor(width / 188)))
        cellHeight: 176
        boundsBehavior: Flickable.StopAtBounds
        keyNavigationEnabled: true
        highlightMoveDuration: 0
        KineticScroll {}
        delegate: Item {
            id: cell
            required property int index
            required property string modelData
            readonly property string mark: lt.marks[modelData] || "none"
            width: grid.cellWidth
            height: grid.cellHeight
            Rectangle {
                anchors { fill: parent; margins: FiliTheme.space1 }
                radius: FiliTheme.radiusControl
                color: grid.currentIndex === cell.index ? FiliTheme.selection : "transparent"
                border.width: grid.currentIndex === cell.index ? 1 : 0
                border.color: FiliTheme.accentColor
            }
            Image {
                id: thumb
                anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: FiliTheme.space2 }
                width: parent.width - 2 * FiliTheme.space3
                height: 128
                fillMode: Image.PreserveAspectFit
                asynchronous: true
                sourceSize: Qt.size(320, 320)
                source: Fili.url(Fili.previewOf(cell.modelData))
                opacity: cell.mark === "reject" ? 0.35 : 1
            }
            // The mark, in the corner of the picture
            Rectangle {
                visible: cell.mark !== "none"
                anchors { right: thumb.right; top: thumb.top; margins: FiliTheme.space1 }
                width: 22
                height: 22
                radius: 11
                color: cell.mark === "keep" ? "#2e9650" : "#d73a3a"
                FiliIcon { anchors.centerIn: parent; name: cell.mark === "keep" ? "check" : "x"; size: 14; color: "#ffffff" }
            }
            Text {
                anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: FiliTheme.space2 }
                horizontalAlignment: Text.AlignHCenter
                text: cell.modelData.split("/").pop()
                elide: Text.ElideMiddle
                textFormat: Text.PlainText
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                color: grid.currentIndex === cell.index ? FiliTheme.text : FiliTheme.textSecondary
            }
            MouseArea {
                anchors.fill: parent
                onClicked: {
                    grid.currentIndex = cell.index;
                    grid.forceActiveFocus();
                }
                onDoubleClicked: lt.big = true
            }
        }
    }
    FiliScrollBar { flick: grid; anchors { top: grid.top; bottom: grid.bottom; right: parent.right } }
    Text {
        anchors.centerIn: grid
        visible: lt.shown.length === 0 && !lt.big
        text: lt.files.length === 0 ? Fili.tr("No pictures in this folder") : Fili.tr("No picture here")
        font.family: FiliTheme.font
        font.pixelSize: FiliTheme.size
        color: FiliTheme.textSecondary
    }
    // The current picture, big
    Image {
        anchors { left: parent.left; right: parent.right; top: head.bottom; bottom: foot.top; margins: FiliTheme.margin }
        visible: lt.big
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        source: lt.big && lt.current !== "" ? Fili.url(Fili.previewOf(lt.current)) : ""
        MouseArea { anchors.fill: parent; onDoubleClicked: lt.big = false }
    }

    // ---- Footer: counts and the action on the rejected ---------------------------------------------------------------
    Rectangle {
        id: foot
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 40
        color: FiliTheme.backgroundDeep
        Text {
            anchors { left: parent.left; leftMargin: FiliTheme.margin; right: trashButton.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            text: Fili.tr("%1 pictures · %2 kept · %3 rejected").replace("%1", lt.files.length).replace("%2", lt.kept).replace("%3", lt.rejected)
                + (lt.big && lt.current !== "" ? " · " + lt.current.split("/").pop() : "")
            elide: Text.ElideRight
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.sizeSmall
            color: FiliTheme.textSecondary
        }
        FiliButton {
            id: trashButton
            anchors { right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
            label: Fili.tr("Move Rejected to Trash…")
            enabledState: lt.rejected > 0
            onClicked: if (lt.rejected > 0) confirm.open()
        }
    }
    FiliDialog {
        id: confirm
        title: Fili.tr("Move Rejected to Trash")
        confirmLabel: Fili.tr("Move to Trash")
        cardWidth: 400
        onAccepted: lt.trashRejected()
        onVisibleChanged: if (!visible) grid.forceActiveFocus()
        Text {
            width: parent ? parent.width : 360
            text: Fili.tr("%1 rejected pictures go to the Trash. fili-tx undo brings them back.").replace("%1", lt.rejected)
            wrapMode: Text.Wrap
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.textSecondary
        }
    }
}
