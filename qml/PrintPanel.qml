// The Print panel, as the print sheet of Mac OS X: the pages as they will come out on the left, the printer and its options on
// the right, Save as PDF… next to Cancel and Print. Opened by Épreuve's own Print (the current document) and by
// `fili-preview print FILE` (fili-print: a page another application wrote to be printed). The file is laid out on the
// chosen paper (HTML, text, EPUB, pictures; a PDF as it is), then sent with `lp`.
import QtQuick
import QtQuick.Window
import QtQuick.Dialogs
import Fili.Epreuve
import Fili.UI

FiliDialog {
    id: panel
    title: job ? Fili.tr("Print “%1”").replace("%1", job.title) : Fili.tr("Print")
    cardWidth: 660
    confirmLabel: Fili.tr("Print")
    confirmEnabled: ready && printer !== null && !busy && !copiesField.error && (allPages || /^\s*[0-9]+(\s*-\s*[0-9]+)?(\s*,\s*[0-9]+(\s*-\s*[0-9]+)?)*\s*$/.test(rangeField.text))

    // What prints: {path, title, app, remove} (+ paths: several files, one job); quitAfter: Épreuve was started only for this job
    property var job: null
    property bool quitAfter: false
    signal finished(bool sent, string message, bool error)

    property var info: ({ cups: false, printers: [] })
    property var printer: null
    property string paper: "A4"
    property bool landscape: false
    property string duplex: "off"
    property string colour: "colour"
    property bool allPages: true
    property string pdf: ""
    property bool laidOut: false
    property bool ready: false
    property bool busy: false
    property string problem: ""
    property int shown: 0
    readonly property var previewDoc: docComp.createObject(panel)
    readonly property var sizes: previewDoc && previewDoc.sizes !== "" ? JSON.parse(previewDoc.sizes) : []
    readonly property var papers: printer && printer.paper ? printer.paper.choices
        : [{ value: "A4", label: "A4" }, { value: "Letter", label: "US Letter" }, { value: "A5", label: "A5" }]

    Component { id: docComp; EpDocument {} }

    function start(j, quit) {
        job = j;
        quitAfter = quit === true;
        problem = "";
        shown = 0;
        allPages = true;
        rangeField.text = "";
        copiesField.text = "1";
        info = JSON.parse(Fili.printers());
        const saved = savedOptions();
        printer = info.printers.find(p => p.name === saved.printer) ?? info.printers[0] ?? null;
        applyPrinter(saved);
        landscape = saved.landscape === true;
        open();
        prepare();
    }
    function savedOptions() {
        try { return JSON.parse(Fili.uiState("print_" + (job.app || "fili-preview")) || "{}"); } catch (e) { return {}; }
    }
    function saveOptions() {
        Fili.setUiState("print_" + (job.app || "fili-preview"), JSON.stringify({ printer: printer ? printer.name : "", paper: paper, duplex: duplex, colour: colour, landscape: landscape }));
    }
    // The defaults of the printer's driver, or what was chosen last for this application when the printer offers it
    function applyPrinter(saved) {
        const s = saved || {};
        const old = paper;
        const p = printer;
        paper = p && p.paper ? (p.paper.choices.some(c => c.value === s.paper) ? s.paper : p.paper.default) : (s.paper || "A4");
        duplex = p && p.duplex ? (["off", "long", "short"].includes(s.duplex) && (s.duplex !== "short" || p.duplex.short !== "") ? s.duplex : p.duplex.default) : "off";
        colour = p && p.colour ? (s.colour === "grey" || s.colour === "colour" ? s.colour : p.colour.default) : "colour";
        if (ready && old !== paper && laidOut)
            prepare();
    }
    // The file as the PDF that goes out, laid out again when the paper or the orientation changes
    function prepare() {
        ready = false;
        dropPreview();
        const r = JSON.parse(Fili.printPrepare(job.paths ? job.paths.join("\n") : job.path, paper, landscape));
        if (!r.ok) {
            problem = r.error;
            return;
        }
        pdf = r.pdf;
        laidOut = r.laid_out;
        if (!previewDoc.open(pdf)) {
            problem = previewDoc.error;
            return;
        }
        shown = Math.min(shown, previewDoc.pageCount - 1);
        ready = true;
    }
    function dropPreview() {
        if (previewDoc)
            previewDoc.close();
        if (laidOut && pdf !== "")
            Fili.discardPrintFile(pdf);
        pdf = "";
        laidOut = false;
    }
    function options() {
        const o = {};
        const p = printer;
        if (p && p.paper)
            o[p.paper.key] = paper;
        if (p && p.duplex)
            o[p.duplex.key] = p.duplex[duplex] || p.duplex.off;
        if (p && p.colour)
            o[p.colour.key] = p.colour[colour];
        return o;
    }
    function finish(sent, message, error) {
        dropPreview();
        if (job && job.remove)
            for (const f of job.paths || [job.path])
                Fili.discardPrintFile(f);
        finished(sent, message, error);
        job = null;
    }

    onAccepted: {
        busy = true;
        const r = JSON.parse(Fili.printSend(pdf, JSON.stringify({ printer: printer.name, copies: parseInt(copiesField.text) || 1, pages: allPages ? "" : rangeField.text, title: job.title, options: options() })));
        busy = false;
        if (!r.ok) {
            problem = r.error;
            open();
            return;
        }
        saveOptions();
        finish(true, Fili.tr("Sent to %1").replace("%1", printer.name.replace(/_/g, " ")), false);
    }
    onRejected: finish(false, "", false)

    actions: [
        FiliButton {
            label: Fili.tr("Save as PDF…")
            enabledState: panel.ready
            onClicked: {
                const base = panel.job.title.replace(/\.[^.]*$/, "").replace(/[\/]/g, "-");
                saveDialog.selectedFile = Fili.url(Fili.home() + "/" + (base || "document") + ".pdf");
                saveDialog.open();
            }
        }
    ]
    FileDialog {
        id: saveDialog
        title: Fili.tr("Save as PDF")
        fileMode: FileDialog.SaveFile
        nameFilters: ["PDF (*.pdf)"]
        onAccepted: {
            const dest = decodeURIComponent(String(selectedFile).replace(/^file:\/\//, ""));
            const err = Fili.printSave(panel.pdf, dest);
            if (err !== "") {
                panel.problem = err;
                return;
            }
            panel.close();
            panel.finish(false, Fili.tr("Saved as %1").replace("%1", dest.split("/").pop()), false);
        }
    }

    Row {
        width: parent ? parent.width : 600
        spacing: FiliTheme.space4

        // ---- The pages as they will come out ----
        Column {
            id: previewColumn
            width: 220
            spacing: FiliTheme.space2
            Rectangle {
                width: parent.width
                height: 280
                color: FiliTheme.backgroundDeep
                radius: FiliTheme.radiusControl
                readonly property var size: panel.sizes[panel.shown] ?? [595, 842]
                readonly property real fit: Math.min((width - 24) / size[0], (height - 24) / size[1])
                // A white sheet under the page, as on paper
                Rectangle {
                    anchors.centerIn: parent
                    visible: panel.ready
                    width: parent.size[0] * parent.fit + 2
                    height: parent.size[1] * parent.fit + 2
                    color: "white"
                    border.width: 1
                    border.color: FiliTheme.border
                }
                PageView {
                    anchors.centerIn: parent
                    visible: panel.ready
                    width: parent.size[0] * parent.fit
                    height: parent.size[1] * parent.fit
                    readonly property var key: [panel.previewDoc ? panel.previewDoc.docId : 0, panel.shown, parent.fit, Screen.devicePixelRatio, panel.previewDoc ? panel.previewDoc.revision : 0, width, panel.ready]
                    onKeyChanged: { if (panel.ready) show(key[0], key[1], key[2], key[3], key[4], 0, 0, 0, 0, false) }
                    Component.onCompleted: { if (panel.ready) show(key[0], key[1], key[2], key[3], key[4], 0, 0, 0, 0, false) }
                }
                FiliSpinner { anchors.centerIn: parent; size: 48; visible: !panel.ready && panel.problem === "" }
            }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: FiliTheme.space2
                FiliIconButton { name: "chevron-left"; tip: Fili.tr("Previous Page"); enabledState: panel.shown > 0; onClicked: panel.shown-- ; anchors.verticalCenter: parent.verticalCenter }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: panel.ready ? Fili.tr("Page %1 of %2").replace("%1", panel.shown + 1).replace("%2", panel.previewDoc.pageCount) : ""
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeSmall
                    color: FiliTheme.textSecondary
                }
                FiliIconButton { name: "chevron-right"; tip: Fili.tr("Next Page"); enabledState: panel.ready && panel.shown < panel.previewDoc.pageCount - 1; onClicked: panel.shown++; anchors.verticalCenter: parent.verticalCenter }
            }
        }

        // ---- Printer and options: labels on the right edge of their column, as in a Mac sheet ----
        Grid {
            id: form
            columns: 2
            columnSpacing: FiliTheme.space3
            rowSpacing: FiliTheme.space3
            verticalItemAlignment: Grid.AlignVCenter
            readonly property int labelWidth: 110
            readonly property int fieldWidth: parent.width - previewColumn.width - parent.spacing - labelWidth - columnSpacing

            component Label: Text {
                width: form.labelWidth
                horizontalAlignment: Text.AlignRight
                elide: Text.ElideRight
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.text
            }

            Label { text: Fili.tr("Printer:") }
            FiliSelect {
                width: form.fieldWidth
                enabledState: panel.info.printers.length > 0
                placeholder: !panel.info.cups ? Fili.tr("No CUPS") : Fili.tr("No printer")
                model: panel.info.printers.map(p => ({ value: p.name, label: p.name.replace(/_/g, " ") + (p.state === "stopped" ? " — " + Fili.tr("stopped") : p.state === "printing" ? " — " + Fili.tr("printing") : "") }))
                current: panel.printer ? panel.printer.name : null
                onPicked: v => {
                    panel.printer = panel.info.printers.find(p => p.name === v) ?? null;
                    panel.applyPrinter(panel.savedOptions());
                }
            }

            Label { text: Fili.tr("Copies:") }
            FiliTextField {
                id: copiesField
                width: 64
                inputMethodHints: Qt.ImhDigitsOnly
                error: !/^[1-9][0-9]{0,2}$/.test(text)
                onAccepted: panel.accept()
            }

            Label { text: Fili.tr("Pages:") }
            Row {
                spacing: FiliTheme.space3
                FiliRadioButton { anchors.verticalCenter: parent.verticalCenter; label: Fili.tr("All"); checked: panel.allPages; onClicked: panel.allPages = true }
                FiliRadioButton { anchors.verticalCenter: parent.verticalCenter; label: Fili.tr("From"); checked: !panel.allPages; onClicked: { panel.allPages = false; rangeField.forceActiveFocus(); } }
                FiliTextField {
                    id: rangeField
                    width: 110
                    placeholder: "1-3, 5"
                    onTextEdited: panel.allPages = text === ""
                    onAccepted: panel.accept()
                }
            }

            Label { text: Fili.tr("Paper:") }
            FiliSelect {
                width: Math.min(form.fieldWidth, 200)
                model: panel.papers
                current: panel.paper
                onPicked: v => {
                    panel.paper = v;
                    if (panel.laidOut)
                        panel.prepare();
                }
            }

            Label { text: Fili.tr("Orientation:"); visible: panel.laidOut }
            Row {
                visible: panel.laidOut
                spacing: FiliTheme.space3
                FiliRadioButton { label: Fili.tr("Portrait"); checked: !panel.landscape; onClicked: { panel.landscape = false; panel.prepare(); } }
                FiliRadioButton { label: Fili.tr("Landscape"); checked: panel.landscape; onClicked: { panel.landscape = true; panel.prepare(); } }
            }

            Label { text: Fili.tr("Two-sided:"); visible: panel.printer !== null && panel.printer.duplex !== null }
            FiliSelect {
                visible: panel.printer !== null && panel.printer.duplex !== null
                width: Math.min(form.fieldWidth, 200)
                model: [{ value: "off", label: Fili.tr("Off") }, { value: "long", label: Fili.tr("Long edge") }]
                    .concat(panel.printer && panel.printer.duplex && panel.printer.duplex.short !== "" ? [{ value: "short", label: Fili.tr("Short edge") }] : [])
                current: panel.duplex
                onPicked: v => panel.duplex = v
            }

            Label { text: Fili.tr("Colour:"); visible: panel.printer !== null && panel.printer.colour !== null }
            Row {
                visible: panel.printer !== null && panel.printer.colour !== null
                spacing: FiliTheme.space3
                FiliRadioButton { label: Fili.tr("Colour"); checked: panel.colour === "colour"; onClicked: panel.colour = "colour" }
                FiliRadioButton { label: Fili.tr("Grey"); checked: panel.colour === "grey"; onClicked: panel.colour = "grey" }
            }
        }
    }
    // Why it cannot print, or what went wrong
    Text {
        width: parent ? parent.width : 600
        visible: text !== ""
        text: panel.problem !== "" ? panel.problem
            : !panel.info.cups ? Fili.tr("Printing needs CUPS: sudo xbps-install cups cups-filters, then enable its service. Save as PDF works without it.")
            : panel.info.printers.length === 0 ? Fili.tr("No printer is set up: add one at http://localhost:631 (CUPS). Save as PDF works without it.")
            : panel.printer && panel.printer.state === "stopped" ? Fili.tr("This printer is stopped: the job will wait until it is started again.")
            : ""
        wrapMode: Text.Wrap
        font.family: FiliTheme.font
        font.pixelSize: FiliTheme.sizeSmall
        color: panel.problem !== "" ? FiliTheme.danger : FiliTheme.textSecondary
    }
}
