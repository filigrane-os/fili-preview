// Objects exposed to QML (module Fili.Epreuve): Fili, the environment (live theme, translations, window management, files,
// clipboard, like Casier's); EpDocument, one open document (a tab); PageView, one page drawn from MuPDF's pixels (a painted
// item: no shader, the session renders Qt Quick in software).
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qpainter.h");
        type QPainter = cxx_qt_lib::QPainter;
        include!("cxx-qt-lib/qsizef.h");
        type QSizeF = cxx_qt_lib::QSizeF;
        include!(<QtQuick/QQuickPaintedItem>);
        type QQuickPaintedItem;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(bool, light, READ, NOTIFY = theme_changed)]
        #[qproperty(QString, accent, READ, NOTIFY = theme_changed)]
        // Counts the changes of the settings files (fili-preview.toml, theme.toml): bindings that read it, and the headless
        // header (Main.qml, onThemeChanged), follow a change made while the window is open
        #[qproperty(i32, settings_rev, cxx_name = "settingsRev", READ, NOTIFY = theme_changed)]
        #[qproperty(bool, key_nav, cxx_name = "keyNav")]
        type Fili = super::FiliRust;

        #[qsignal]
        #[cxx_name = "themeChanged"]
        fn theme_changed(self: Pin<&mut Fili>);
        // Command of `fili-preview ctl` (the menu of the fili-bar, the assistant, a second launch): number to reply with,
        // verb, argument
        #[qsignal]
        fn command(self: Pin<&mut Fili>, id: i32, verb: &QString, arg: &QString);
        // Answer to a command (see Main.qml, onCommand)
        #[qinvokable]
        fn reply(self: &Fili, id: i32, answer: &QString);

        #[qinvokable]
        #[cxx_name = "themeJson"]
        fn theme_json(self: &Fili) -> QString;
        #[qinvokable]
        fn tr(self: &Fili, text: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "windowControl"]
        fn window_control(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "windowState"]
        fn window_state(self: &Fili) -> QString;
        #[qinvokable]
        fn header(self: &Fili) -> bool;
        #[qinvokable]
        fn footer(self: &Fili) -> bool;
        #[qinvokable]
        fn attention(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "windowButtons"]
        fn window_buttons(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "setWindowButtons"]
        fn set_window_buttons(self: &Fili, on: bool);
        #[qinvokable]
        #[cxx_name = "windowAction"]
        fn window_action(self: &Fili, name: &QString) -> bool;
        // Small interface state kept between two launches, value as text, empty when absent
        #[qinvokable]
        #[cxx_name = "uiState"]
        fn ui_state(self: &Fili, key: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "setUiState"]
        fn set_ui_state(self: &Fili, key: &QString, value: &QString);
        // A setting of fili-preview.toml ([view] zoom, sidebar...), as text, empty when absent
        #[qinvokable]
        fn setting(self: &Fili, section: &QString, key: &QString) -> QString;
        // About card: rows [[label, value]] as JSON
        #[qinvokable]
        #[cxx_name = "aboutRows"]
        fn about_rows(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "copyText"]
        fn copy_text(self: &Fili, text: &QString);
        // Debug panel (src/logs.rs): the log entries after number `since` as JSON {"seq": last number, "entries": [[level,
        // text], ...]}, the file of the log, a way to empty the panel, the file opened by its application, and "Ask Lia"
        #[qinvokable]
        fn logs(self: &Fili, since: i32) -> QString;
        #[qinvokable]
        #[cxx_name = "logFile"]
        fn log_file(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "clearLogs"]
        fn clear_logs(self: &Fili);
        #[qinvokable]
        #[cxx_name = "openPath"]
        fn open_path(self: &Fili, path: &QString);
        #[qinvokable]
        #[cxx_name = "askLia"]
        fn ask_lia(self: &Fili);
        #[qinvokable]
        #[cxx_name = "liaAvailable"]
        fn lia_available(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "reportProblem"]
        fn report_problem(self: &Fili, text: &QString) -> QString;
        // Opens the options file in the default editor (created with its commented defaults the first time)
        #[qinvokable]
        #[cxx_name = "openSettings"]
        fn open_settings(self: &Fili);

        // Files of the command line (absolute paths) as JSON, and whether the clipboard image was asked for (--clipboard)
        #[qinvokable]
        #[cxx_name = "startFiles"]
        fn start_files(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "startClipboard"]
        fn start_clipboard(self: &Fili) -> bool;
        // "paged", "image", "text", "markdown", "code", or "" for a file Épreuve does not show
        #[qinvokable]
        #[cxx_name = "kindOf"]
        fn kind_of(self: &Fili, path: &QString) -> QString;
        #[qinvokable]
        fn exists(self: &Fili, path: &QString) -> bool;
        // A file:// URL for a path (every character a URL would misread is escaped)
        #[qinvokable]
        fn url(self: &Fili, path: &QString) -> QString;
        // The pictures of the folder of `path`, sorted like Casier (natural order), as JSON paths
        #[qinvokable]
        fn siblings(self: &Fili, path: &QString) -> QString;
        // Casier shows the file in its folder
        #[qinvokable]
        fn reveal(self: &Fili, path: &QString);
        // Opens a link of a document (http, mailto...) with its application
        #[qinvokable]
        #[cxx_name = "openUrl"]
        fn open_url(self: &Fili, url: &QString);
        // The image on the clipboard saved as a PNG file (empty when there is none)
        #[qinvokable]
        #[cxx_name = "pasteImage"]
        fn paste_image(self: &Fili) -> QString;
        // Puts an image file on the clipboard (its type from its extension)
        #[qinvokable]
        #[cxx_name = "copyImage"]
        fn copy_image(self: &Fili, path: &QString) -> bool;
        // A fresh file in the state folder for a temporary export (screenshots, prints), with this extension
        #[qinvokable]
        #[cxx_name = "tempFile"]
        fn temp_file(self: &Fili, ext: &QString) -> QString;
        // The Print panel: the printers and what their drivers offer (JSON, see printing::printers)
        #[qinvokable]
        fn printers(self: &Fili) -> QString;
        // A file as the PDF that goes to the printer, laid out on `paper` (turned when `landscape`):
        // {ok, pdf, laid_out, error}; a PDF stays as it is (laid_out false)
        #[qinvokable]
        #[cxx_name = "printPrepare"]
        fn print_prepare(self: &Fili, path: &QString, paper: &QString, landscape: bool) -> QString;
        // Sends a PDF with `lp`: job = {printer, copies, pages, title, options}; answer {ok, job, error}
        #[qinvokable]
        #[cxx_name = "printSend"]
        fn print_send(self: &Fili, pdf: &QString, job: &QString) -> QString;
        // The print job Épreuve was started for (`fili-preview print`), JSON or ""
        #[qinvokable]
        #[cxx_name = "startPrintJob"]
        fn start_print_job(self: &Fili) -> QString;
        // Save as PDF… of the Print panel: a copy of the PDF that would be printed; "" or the error
        #[qinvokable]
        #[cxx_name = "printSave"]
        fn print_save(self: &Fili, pdf: &QString, dest: &QString) -> QString;
        // A desktop notification (notify-send), for a window that closes right after (started only to print)
        #[qinvokable]
        #[cxx_name = "desktopNotify"]
        fn desktop_notify(self: &Fili, text: &QString);
        // The home folder
        #[qinvokable]
        #[cxx_name = "home"]
        fn home_dir(self: &Fili) -> QString;
        // Removes a file written only to be printed (only in the print folders)
        #[qinvokable]
        #[cxx_name = "discardPrintFile"]
        fn discard_print_file(self: &Fili, path: &QString);
        // The context of the window for the assistant ($XDG_RUNTIME_DIR/fili/context/<pid>.json); "" removes it
        #[qinvokable]
        #[cxx_name = "publishContext"]
        fn publish_context(self: &Fili, json: &QString);
        // Recent files (JSON list of paths, newest first) and the last page of a document
        #[qinvokable]
        fn recents(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "lastPage"]
        fn last_page(self: &Fili, path: &QString) -> i32;
        #[qinvokable]
        fn remember(self: &Fili, path: &QString, page: i32);
        // Size of a picture in pixels after its EXIF orientation, JSON [w, h]; [0, 0] when its header cannot be read here
        #[qinvokable]
        #[cxx_name = "imageSize"]
        fn image_size(self: &Fili, path: &QString) -> QString;
        // Where an annotated screenshot is saved (a new file name in the screenshot folder)
        #[qinvokable]
        #[cxx_name = "screenshotPath"]
        fn screenshot_path(self: &Fili) -> QString;
        // A new window of Épreuve on this file (a tab moved out of the window)
        #[qinvokable]
        #[cxx_name = "spawnWindow"]
        fn spawn_window(self: &Fili, path: &QString);
        // Size of a file in bytes, its modification time (seconds) as JSON {size, modified}
        #[qinvokable]
        #[cxx_name = "fileInfo"]
        fn file_info(self: &Fili, path: &QString) -> QString;
        // Recognise Text: whether tesseract is there and its languages, JSON {program, languages: [...], default: "fra+eng"}
        #[qinvokable]
        #[cxx_name = "ocrInfo"]
        fn ocr_info(self: &Fili) -> QString;
        // Light table: the files of the JSON list to the Trash in one fili-tx transaction; "" or the error, and the count in
        // the JSON answer {ok, count, error}
        #[qinvokable]
        #[cxx_name = "trashFiles"]
        fn trash_files(self: &Fili, paths: &QString) -> QString;
        // The file a picture is drawn from: a RAW photo's embedded JPEG preview, else the file itself
        #[qinvokable]
        #[cxx_name = "previewOf"]
        fn preview_of(self: &Fili, path: &QString) -> QString;

        // Compare two versions (see src/compare.rs). Each side is a document number (a paged document open in a tab), or 0
        // with the path of a picture. `compareText`: the words removed and added, answered by `compared(run, json)` with
        // JSON {changes: [{old, new, page_old, page_new}], truncated, rows} (old empty: added; new empty: removed; rows: the
        // line diff, see compare_text)
        #[qinvokable]
        #[cxx_name = "compareText"]
        fn compare_text(self: &Fili, run: i32, old_doc: i32, new_doc: i32);
        #[qsignal]
        fn compared(self: Pin<&mut Fili>, run: i32, json: &QString);
        // One page of each rendered `width` pixels wide (the same scale for both), answered by `comparedPage(run, json)`:
        // {ok, error, old, new (PNG paths), page_old, page_new}
        #[qinvokable]
        #[cxx_name = "comparePage"]
        fn compare_page(
            self: &Fili,
            run: i32,
            old_doc: i32,
            old_path: &QString,
            page_old: i32,
            new_doc: i32,
            new_path: &QString,
            page_new: i32,
            width: i32,
        );
        #[qsignal]
        #[cxx_name = "comparedPage"]
        fn compared_page(self: Pin<&mut Fili>, run: i32, json: &QString);

        // Share sheet of the kit (FiliShareSheet, through fili-share): whether fili-share is installed; the destinations
        // (`fili-share protocols --apps`) answered by `shareProtocolsReady(json)`, the peers of one answered by
        // `sharePeersReady(proto, tag, json)`, and the sending (detached: fili-share notifies the end). `paths`: one per line
        #[qinvokable]
        #[cxx_name = "shareAvailable"]
        fn share_available(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "shareProtocols"]
        fn share_protocols(self: Pin<&mut Fili>);
        #[qsignal]
        #[cxx_name = "shareProtocolsReady"]
        fn share_protocols_ready(self: Pin<&mut Fili>, json: &QString);
        #[qinvokable]
        #[cxx_name = "sharePeers"]
        fn share_peers(self: Pin<&mut Fili>, proto: &QString, tag: &QString);
        #[qsignal]
        #[cxx_name = "sharePeersReady"]
        fn share_peers_ready(self: Pin<&mut Fili>, proto: &QString, tag: &QString, json: &QString);
        #[qinvokable]
        #[cxx_name = "shareSend"]
        fn share_send(self: &Fili, proto: &QString, id: &QString, name: &QString, paths: &QString);
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i32, doc_id, cxx_name = "docId", READ, NOTIFY = changed)]
        #[qproperty(QString, path, READ, NOTIFY = changed)]
        // "paged", "image", "text", "markdown", "code"; "" before a file is open
        #[qproperty(QString, kind, READ, NOTIFY = changed)]
        #[qproperty(QString, title, READ, NOTIFY = changed)]
        #[qproperty(i32, page_count, cxx_name = "pageCount", READ, NOTIFY = changed)]
        // Sizes of the pages in points, JSON [[w, h], ...]
        #[qproperty(QString, sizes, READ, NOTIFY = changed)]
        // Table of contents, JSON [{level, page, y, title, uri}]
        #[qproperty(QString, outline, READ, NOTIFY = changed)]
        #[qproperty(QString, error, READ, NOTIFY = changed)]
        // The document asks for a password (unlock)
        #[qproperty(bool, locked, READ, NOTIFY = changed)]
        #[qproperty(bool, pdf, READ, NOTIFY = changed)]
        // Edits not saved yet
        #[qproperty(bool, dirty, READ, NOTIFY = changed)]
        // Counts every change of the pages (reload, edit): the page views draw again
        #[qproperty(i32, revision, READ, NOTIFY = changed)]
        // Text, Markdown or highlighted code (HTML) of a text document
        #[qproperty(QString, text, READ, NOTIFY = changed)]
        // The file changed on disk while the document has edits: shown in the footer, not reloaded
        #[qproperty(bool, changed_on_disk, cxx_name = "changedOnDisk", READ, NOTIFY = changed)]
        // Search: query, number of places found, still looking
        #[qproperty(QString, query, READ, NOTIFY = search_changed)]
        #[qproperty(i32, hit_count, cxx_name = "hitCount", READ, NOTIFY = search_changed)]
        #[qproperty(bool, searching, READ, NOTIFY = search_changed)]
        #[qproperty(i32, search_rev, cxx_name = "searchRev", READ, NOTIFY = search_changed)]
        // Selection of text: what it says, counter of its changes (the overlays read selectionOn(page))
        #[qproperty(QString, selected_text, cxx_name = "selectedText", READ, NOTIFY = selection_changed)]
        #[qproperty(i32, selection_rev, cxx_name = "selectionRev", READ, NOTIFY = selection_changed)]
        // Edits: possible on this document (a PDF), and what Undo / Redo would do
        #[qproperty(bool, editable, READ, NOTIFY = changed)]
        #[qproperty(bool, can_undo, cxx_name = "canUndo", READ, NOTIFY = changed)]
        #[qproperty(bool, can_redo, cxx_name = "canRedo", READ, NOTIFY = changed)]
        // The last save went through fili-tx: Revert to Original can undo it
        #[qproperty(bool, reversible, READ, NOTIFY = changed)]
        // The file a picture is shown from: the original, or its copy after an operation of the Markup bar
        #[qproperty(QString, display, READ, NOTIFY = changed)]
        // Counts the changes of the annotations (the sidebar reads annotations() again)
        #[qproperty(i32, annot_rev, cxx_name = "annotRev", READ, NOTIFY = changed)]
        type EpDocument = super::EpDocumentRust;

        #[qsignal]
        fn changed(self: Pin<&mut EpDocument>);
        #[qsignal]
        #[cxx_name = "searchChanged"]
        fn search_changed(self: Pin<&mut EpDocument>);
        #[qsignal]
        #[cxx_name = "selectionChanged"]
        fn selection_changed(self: Pin<&mut EpDocument>);
        // The file was written by someone else (debounced by the window, which then reloads)
        #[qsignal]
        #[cxx_name = "fileChanged"]
        fn file_changed(self: Pin<&mut EpDocument>);

        #[qinvokable]
        fn open(self: Pin<&mut EpDocument>, path: &QString) -> bool;
        #[qinvokable]
        fn reload(self: Pin<&mut EpDocument>) -> bool;
        // Reads a table again with this separator (comma, semicolon, tab, pipe, colon, space; "auto": guessed)
        #[qinvokable]
        #[cxx_name = "setSeparator"]
        fn set_separator(self: Pin<&mut EpDocument>, name: &QString) -> bool;
        #[qinvokable]
        fn close(self: Pin<&mut EpDocument>);
        #[qinvokable]
        fn unlock(self: Pin<&mut EpDocument>, password: &QString) -> bool;
        // Metadata of the file and the document (Inspector), JSON {file: [[k, v]], document: [[k, v]], warnings: [..]}
        #[qinvokable]
        fn metadata(self: &EpDocument) -> QString;
        // Links of a page, JSON [{r: [x0, y0, x1, y1], page, y, uri}]
        #[qinvokable]
        #[cxx_name = "linksOn"]
        fn links_on(self: &EpDocument, page: i32) -> QString;
        #[qinvokable]
        fn search(self: Pin<&mut EpDocument>, query: &QString);
        // Places found on a page, JSON [[[x0, y0, x1, y1], ...], ...] (one list of boxes per place)
        #[qinvokable]
        #[cxx_name = "hitsOn"]
        fn hits_on(self: &EpDocument, page: i32) -> QString;
        // The n-th place found (0-based), JSON {page, r: [x0, y0, x1, y1]} or null
        #[qinvokable]
        fn hit(self: &EpDocument, index: i32) -> QString;
        // Selects text from point a to point b (points of the pages), by character (mode 0), word (1) or line (2)
        #[qinvokable]
        fn select(self: Pin<&mut EpDocument>, page_a: i32, xa: f64, ya: f64, page_b: i32, xb: f64, yb: f64, mode: i32);
        // Selects the text inside a rectangle of a page (Ctrl + drag), line by line (points of the page)
        #[qinvokable]
        #[cxx_name = "selectBlock"]
        fn select_block(self: Pin<&mut EpDocument>, page: i32, x0: f64, y0: f64, x1: f64, y1: f64);
        #[qinvokable]
        #[cxx_name = "selectPage"]
        fn select_page(self: Pin<&mut EpDocument>, page: i32);
        #[qinvokable]
        #[cxx_name = "clearSelection"]
        fn clear_selection(self: Pin<&mut EpDocument>);
        // Boxes of the selection on a page, JSON [[x0, y0, x1, y1], ...]
        #[qinvokable]
        #[cxx_name = "selectionOn"]
        fn selection_on(self: &EpDocument, page: i32) -> QString;
        // Writes the document as a PDF file (a copy of a PDF with its edits, an EPUB or a picture redrawn); "" or the error
        #[qinvokable]
        #[cxx_name = "exportPdf"]
        fn export_pdf(self: &EpDocument, dest: &QString) -> QString;
        // A copy without what the file says about who made it (Export without Metadata): a PDF without its information and
        // XMP, a picture re-encoded without EXIF; "" or the error
        #[qinvokable]
        #[cxx_name = "exportClean"]
        fn export_clean(self: &EpDocument, dest: &QString) -> QString;
        // Page operations of a PDF (pages as JSON lists of 0-based numbers); each is one step of Undo. False or "" when done,
        // else the error for the ones that answer text
        #[qinvokable]
        #[cxx_name = "rotatePages"]
        fn rotate_pages(self: Pin<&mut EpDocument>, pages: &QString, delta: i32) -> bool;
        #[qinvokable]
        #[cxx_name = "deletePages"]
        fn delete_pages(self: Pin<&mut EpDocument>, pages: &QString) -> bool;
        // Moves page `from` to the place `to` (before the page that is there now; the page count puts it last)
        #[qinvokable]
        #[cxx_name = "movePage"]
        fn move_page(self: Pin<&mut EpDocument>, from: i32, to: i32) -> bool;
        // The pages of a file (any document or picture) inserted at `at` (-1: at the end)
        #[qinvokable]
        #[cxx_name = "insertFile"]
        fn insert_file(self: Pin<&mut EpDocument>, path: &QString, at: i32) -> QString;
        // A page of another open document (its docId) inserted at `at`: a thumbnail dragged onto this tab
        #[qinvokable]
        #[cxx_name = "insertFrom"]
        fn insert_from(self: Pin<&mut EpDocument>, other: i32, page: i32, at: i32) -> QString;
        // The pages written as a new PDF file
        #[qinvokable]
        #[cxx_name = "extractPages"]
        fn extract_pages(self: &EpDocument, pages: &QString, dest: &QString) -> QString;
        #[qinvokable]
        fn undo(self: Pin<&mut EpDocument>);
        #[qinvokable]
        fn redo(self: Pin<&mut EpDocument>);
        // Writes the edits over the file (through fili-tx); "" or the error
        #[qinvokable]
        fn save(self: Pin<&mut EpDocument>) -> QString;
        // Writes the document to another file, which the tab then shows
        #[qinvokable]
        #[cxx_name = "saveAs"]
        fn save_as(self: Pin<&mut EpDocument>, dest: &QString) -> QString;
        // Drops the edits (the file is read again); after a save, gives the original back (fili-tx undo)
        #[qinvokable]
        fn revert(self: Pin<&mut EpDocument>) -> QString;
        // Markup of a PDF. kind: 0 highlight, 1 underline, 2 strike out, 3 ink, 4 rectangle, 5 ellipse, 6 line, 7 text, 8 note,
        // 9 redaction box, 10 arrow; points as JSON [x, y, x, y...] in points of the page (ink strokes separated by null);
        // colour "#rrggbb"
        #[qinvokable]
        fn annotate(
            self: Pin<&mut EpDocument>,
            page: i32,
            kind: i32,
            points: &QString,
            color: &QString,
            width: f64,
            text: &QString,
            size: f64,
            // Text: Helv, TiRo or Cour (the base fonts of PDF: Helvetica, Times, Courier), aligned 0 left, 1 centre, 2 right
            font: &QString,
            align: i32,
        ) -> bool;
        // Highlight, underline, strike out or redact the selected text; the number of pages marked
        #[qinvokable]
        #[cxx_name = "annotateSelection"]
        fn annotate_selection(self: Pin<&mut EpDocument>, kind: i32, color: &QString) -> i32;
        // Every annotation, JSON [{page, index, type, r, contents}]
        #[qinvokable]
        fn annotations(self: &EpDocument) -> QString;
        // The annotations of one page, JSON [{index, type, r, contents, font, size, color}] (a text block clicked again)
        #[qinvokable]
        #[cxx_name = "annotsOn"]
        fn annots_on(self: &EpDocument, page: i32) -> QString;
        #[qinvokable]
        #[cxx_name = "deleteAnnotation"]
        fn delete_annotation(self: Pin<&mut EpDocument>, page: i32, index: i32) -> bool;
        // A text block clicked again with the Text tool: taken off the page while it is typed again. `placeText` then lays the
        // new text down in the same step of Undo (or none, unchanged); `forgetReopen` when the typing ends with nothing
        #[qinvokable]
        #[cxx_name = "reopenText"]
        fn reopen_text(self: Pin<&mut EpDocument>, page: i32, index: i32) -> bool;
        #[qinvokable]
        #[cxx_name = "placeText"]
        fn place_text(
            self: Pin<&mut EpDocument>,
            page: i32,
            points: &QString,
            color: &QString,
            text: &QString,
            size: f64,
            font: &QString,
            align: i32,
        ) -> bool;
        #[qinvokable]
        #[cxx_name = "forgetReopen"]
        fn forget_reopen(self: Pin<&mut EpDocument>);
        // Removes for good what is under the redaction boxes already in the file (text, pictures, drawings); the number of pages
        // changed
        #[qinvokable]
        #[cxx_name = "applyRedactions"]
        fn apply_redactions(self: Pin<&mut EpDocument>) -> i32;
        // Redacts at once, one step of Undo: boxes of a page (JSON [x0, y0, x1, y1, ...] in points), or the selected text.
        // JSON {ok, pictures (pages that had to become pictures), error}; see Mu::redact
        #[qinvokable]
        fn redact(self: Pin<&mut EpDocument>, page: i32, points: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "redactSelection"]
        fn redact_selection(self: Pin<&mut EpDocument>) -> QString;
        // Form fields of a page, JSON [{index, kind, r, name, value, options}]; a field set (text, choice) or toggled
        #[qinvokable]
        #[cxx_name = "fieldsOn"]
        fn fields_on(self: &EpDocument, page: i32) -> QString;
        #[qinvokable]
        #[cxx_name = "setField"]
        fn set_field(self: Pin<&mut EpDocument>, page: i32, index: i32, value: &QString, toggle: bool) -> bool;
        // An operation on the pixels of a picture (see src/imageops.rs, Op::parse); "" or the error
        #[qinvokable]
        #[cxx_name = "imageOp"]
        fn image_op(self: Pin<&mut EpDocument>, op: &QString) -> QString;
        // Writes a picture: `composed` is the PNG of the picture with its markup grabbed by the window ("" without markup);
        // over the file (`dest` empty, through fili-tx) or to `dest` in the format of its name (PNG, JPEG, WebP, TIFF,
        // BMP, PDF); "" or the error
        #[qinvokable]
        #[cxx_name = "saveImage"]
        fn save_image(self: Pin<&mut EpDocument>, composed: &QString, dest: &QString) -> QString;
        // Reduce File Size: a copy under `megabytes` computed away from the window; the number of this run, its result comes by
        // `reduced(run, json)`, JSON {ok, error, path, size, original, reached, detail, ext, already}
        #[qinvokable]
        fn reduce(self: Pin<&mut EpDocument>, megabytes: f64) -> i32;
        #[qsignal]
        fn reduced(self: Pin<&mut EpDocument>, run: i32, json: &QString);
        // Recognise Text: tesseract reads the pages without text into a copy, away from the window (src/ocr.rs); the number
        // of this run, `recognising(run, page, count)` before each page, then `recognised(run, json)`: {ok, error, path, read,
        // kept, size_text}. A new run (or `languages` empty) stops the one going on.
        #[qinvokable]
        fn recognise(self: Pin<&mut EpDocument>, languages: &QString) -> i32;
        #[qsignal]
        fn recognising(self: Pin<&mut EpDocument>, run: i32, page: i32, count: i32);
        #[qsignal]
        fn recognised(self: Pin<&mut EpDocument>, run: i32, json: &QString);
        // The words of a picture (its text selectable in place), read by tesseract once and cached: `wordsRead(run, json)`,
        // {ok, error, words: [{t, r: [x0, y0, x1, y1] in pixels of the picture as shown, l: line}]}
        #[qinvokable]
        #[cxx_name = "readWords"]
        fn read_words(self: Pin<&mut EpDocument>, languages: &QString) -> i32;
        #[qsignal]
        #[cxx_name = "wordsRead"]
        fn words_read(self: Pin<&mut EpDocument>, run: i32, json: &QString);
        // Keeps a result of `reduce` or `recognise` at `dest` (a new file, registered with fili-tx); "" or the error
        #[qinvokable]
        #[cxx_name = "keepReduced"]
        fn keep_reduced(self: &EpDocument, path: &QString, dest: &QString) -> QString;
        // The text of pages `from..=to` (0-based), for the assistant and Copy
        #[qinvokable]
        #[cxx_name = "pageText"]
        fn page_text(self: &EpDocument, from: i32, to: i32) -> QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QQuickPaintedItem]
        // Time of the last render in milliseconds (the footer of the debug build shows it)
        #[qproperty(f64, render_ms, cxx_name = "renderMs", READ, NOTIFY = rendered)]
        type PageView = super::PageViewRust;

        #[qsignal]
        fn rendered(self: Pin<&mut PageView>);
        // What to draw: document, page, logical pixels per point, device pixel ratio, revision of the document, the visible
        // part of the item (x, y, w, h in item pixels; w <= 0 for all of it), and whether it is a thumbnail (rendered after
        // the pages on screen)
        #[qinvokable]
        fn show(
            self: Pin<&mut PageView>,
            doc: i32,
            page: i32,
            zoom: f64,
            dpr: f64,
            revision: i32,
            vx: f64,
            vy: f64,
            vw: f64,
            vh: f64,
            thumbnail: bool,
        );

        // The item left the view (a thumbnail scrolled away): its queued render is skipped and its frames let go (the cache
        // keeps them while it has room); the next `show` asks again
        #[qinvokable]
        fn forget(self: Pin<&mut PageView>);

        #[cxx_override]
        unsafe fn paint(self: Pin<&mut PageView>, painter: *mut QPainter);
    }

    unsafe extern "RustQt" {
        #[inherit]
        fn size(self: &PageView) -> QSizeF;
        #[inherit]
        fn update(self: Pin<&mut PageView>);
    }

    impl cxx_qt::Threading for Fili {}
    impl cxx_qt::Initialize for Fili {}
    impl cxx_qt::Threading for EpDocument {}
    impl cxx_qt::Threading for PageView {}
    // QQuickPaintedItem takes a QQuickItem parent, not the QObject of the default constructor; QML sets the parent itself
    impl cxx_qt::Constructor<()> for PageView {}
}

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QImage, QImageFormat, QPainterRenderHint, QRect, QString, c_void};
use serde_json::json;

use crate::doc::engine::{self, Priority};
use crate::doc::mupdf::{Char, Pixels};
use crate::doc::{self, Kind};
use crate::{files, i18n, theme, window};

fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}

pub fn state_dir() -> PathBuf {
    PathBuf::from(std::env::var("XDG_STATE_HOME").unwrap_or_else(|_| format!("{}/.local/state", home()))).join("filigrane")
}

/// The folder of Épreuve's own state: recent files, last pages, signatures, temporary exports
pub fn app_state_dir() -> PathBuf {
    state_dir().join("fili-preview")
}

/// Where Recognise Text works (one folder per window and run)
fn work_dir() -> PathBuf {
    app_state_dir().join("work").join(std::process::id().to_string())
}

/// Where the steps of Reduce File Size are written (one folder per window, emptied at each new reduction)
fn reduce_dir() -> PathBuf {
    app_state_dir().join("reduce").join(std::process::id().to_string())
}

fn ui_file() -> PathBuf {
    state_dir().join("fili-preview-ui")
}

// `key=value` lines: reading of a key
fn ui_get(text: &str, key: &str) -> String {
    text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v.trim().to_string())).unwrap_or_default()
}

// The same text with the key set (or removed when the value is empty)
fn ui_set(text: &str, key: &str, value: &str) -> String {
    let clean = |s: &str| s.replace(['\n', '\r'], " ");
    let (key, value) = (clean(key).replace('=', "-"), clean(value));
    let mut lines: Vec<String> =
        text.lines().filter(|l| l.split_once('=').is_none_or(|(k, _)| k != key)).map(String::from).collect();
    if !value.trim().is_empty() {
        lines.push(format!("{key}={}", value.trim()));
    }
    lines.sort();
    if lines.is_empty() { String::new() } else { lines.join("\n") + "\n" }
}

fn ui_store(key: &str, value: &str) {
    let path = ui_file();
    let text = ui_set(&std::fs::read_to_string(&path).unwrap_or_default(), key, value);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, text);
}

// State of fili-theme ("light" or "dark"), like FiliTheme.qml of the fili-shell
fn read_light() -> bool {
    std::fs::read_to_string(state_dir().join("theme")).is_ok_and(|t| t.trim() == "light")
}

fn read_accent() -> String {
    std::fs::read_to_string(state_dir().join("accent")).map_or_else(|_| "default".into(), |t| t.trim().to_string())
}

pub fn args() -> Vec<String> {
    std::env::args().skip(1).collect()
}

/// fili-share: on the PATH, or in ~/.local/bin where the Filigrane bootstrap links it (a window started by niri may
/// have a PATH without it)
fn share_bin() -> Option<PathBuf> {
    let on_path =
        std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join("fili-share")).find(|f| f.is_file()));
    on_path.or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/bin/fili-share")).filter(|f| f.is_file()))
}

/// Output of `fili-share ARGS` (JSON); an empty list when it is missing or fails
fn share_run(args: &[&str]) -> String {
    let Some(bin) = share_bin() else { return "[]".to_string() };
    let out = std::process::Command::new(bin)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output();
    match out {
        Ok(o) if o.status.success() && !o.stdout.is_empty() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => "[]".to_string(),
    }
}

fn quiet(cmd: &mut std::process::Command) -> &mut std::process::Command {
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
}

/// Waits for changes in a directory (inotify, blocked on read: nothing wakes up while nothing changes) and calls `then`
/// with the name of the file that changed until it returns false.
pub fn watch_dir(dir: PathBuf, then: impl Fn(&str) -> bool + Send + 'static) {
    // Each read is whole events: a 16-byte header (wd, mask, cookie, len of the name) then the name, NUL-padded
    const HEADER: usize = std::mem::size_of::<libc::inotify_event>();
    std::thread::spawn(move || {
        let _ = std::fs::create_dir_all(&dir);
        let mask = libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO | libc::IN_CREATE | libc::IN_DELETE | libc::IN_MOVED_FROM;
        let Some(mut events) = crate::sys::inotify(&dir, mask) else {
            return;
        };
        let mut buf = [0u8; 8192];
        while let Ok(n @ 1..) = std::io::Read::read(&mut events, &mut buf) {
            let mut at = 0usize;
            while at + HEADER <= n {
                let len = u32::from_ne_bytes([buf[at + 12], buf[at + 13], buf[at + 14], buf[at + 15]]) as usize;
                let name_end = (at + HEADER + len).min(n);
                let raw = &buf[at + HEADER..name_end];
                let name = String::from_utf8_lossy(raw.split(|b| *b == 0).next().unwrap_or(&[]));
                at = name_end;
                if !then(&name) {
                    return;
                }
            }
        }
    });
}

#[derive(Default)]
pub struct FiliRust {
    light: bool,
    accent: QString,
    settings_rev: i32,
    key_nav: bool,
}

/// The work folders of windows that are gone (a reduction, a recognition, a comparison not cleaned up by a window that
/// stopped): removed at startup; each folder is named after the process of its window
fn clean_stale_work() {
    for kind in ["reduce", "work", "compare"] {
        let Ok(read) = std::fs::read_dir(app_state_dir().join(kind)) else { continue };
        for e in read.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.parse::<u32>().is_ok_and(|pid| !Path::new(&format!("/proc/{pid}")).exists()) {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }
}

impl cxx_qt::Initialize for qobject::Fili {
    fn initialize(mut self: Pin<&mut Self>) {
        std::thread::spawn(clean_stale_work);
        self.as_mut().rust_mut().light = read_light();
        self.as_mut().rust_mut().accent = QString::from(&read_accent());
        // The settings directory (fili-preview.toml, theme.toml written by `fili-theme font|header` or by hand)
        let qt = self.qt_thread();
        if let Some(dir) = theme::path().parent() {
            watch_dir(dir.to_path_buf(), move |_| {
                qt.queue(|mut f| {
                    let rev = f.settings_rev.wrapping_add(1);
                    f.as_mut().rust_mut().settings_rev = rev;
                    f.as_mut().theme_changed();
                })
                .is_ok()
            });
        }
        // The state directory (light or dark, accent)
        let qt = self.qt_thread();
        watch_dir(state_dir(), move |name| {
            if name != "theme" && name != "accent" {
                return true;
            }
            let (light, accent) = (read_light(), read_accent());
            qt.queue(move |mut f| {
                if f.light != light || f.accent.to_string() != accent {
                    f.as_mut().rust_mut().light = light;
                    f.as_mut().rust_mut().accent = QString::from(&accent);
                    f.as_mut().theme_changed();
                }
            })
            .is_ok()
        });
        // Commands from `fili-preview ctl` (and from a second launch: `open FILE`)
        let qt = self.qt_thread();
        crate::ctl::serve(move |id, verb, arg| {
            let _ = qt.queue(move |mut f| f.as_mut().command(id, &QString::from(&verb), &QString::from(&arg)));
        });
    }
}

// QML invokables: cxx-qt exposes them as methods of the object, used or not
#[expect(clippy::unused_self)]
impl qobject::Fili {
    pub fn ocr_info(&self) -> QString {
        let langs = crate::ocr::languages();
        let default = crate::ocr::default_languages(&langs, &std::env::var("LANG").unwrap_or_default());
        QString::from(&json!({ "program": crate::ocr::program().is_some(), "languages": langs, "default": default }).to_string())
    }

    pub fn trash_files(&self, paths: &QString) -> QString {
        let list: Vec<String> = serde_json::from_str(&paths.to_string()).unwrap_or_default();
        let answer = match crate::save::trash_all(&list, "Épreuve: light table") {
            Ok(n) => json!({ "ok": true, "count": n }),
            Err(e) => json!({ "ok": false, "error": e }),
        };
        QString::from(&answer.to_string())
    }

    pub fn preview_of(&self, path: &QString) -> QString {
        let p = PathBuf::from(path.to_string());
        if crate::imageops::is_raw(&p)
            && let Some(out) = crate::imageops::raw_preview(&p, &app_state_dir().join("raw"))
        {
            return QString::from(&out.display().to_string());
        }
        path.clone()
    }

    pub fn compare_text(&self, run: i32, old_doc: i32, new_doc: i32) {
        let qt = self.qt_thread();
        engine::spawn(Priority::Urgent, move |mu| {
            let text_of = |mu: &mut crate::doc::mupdf::Mu, id: i32| -> Vec<String> {
                if id <= 0 {
                    return Vec::new();
                }
                let n = mu.count(id as u32).unwrap_or(0);
                (0..n)
                    .map(|p| {
                        let chars = mu.chars(id as u32, p).unwrap_or_default();
                        doc::text_lines(&chars)
                    })
                    .collect()
            };
            let (old, new) = (text_of(mu, old_doc), text_of(mu, new_doc));
            std::thread::spawn(move || {
                let changes = crate::compare::text_changes(&old, &new);
                let truncated = changes.len() >= crate::compare::MAX_CHANGES;
                let list: Vec<_> = changes
                    .iter()
                    .map(|c| json!({ "old": c.old, "new": c.new, "page_old": c.page_old, "page_new": c.page_new }))
                    .collect();
                // The line diff, GitHub's way: {k: "p", old, new} a page heading, {k: " " | "-" | "+", o, n, po, pn, parts}
                let rows: Vec<_> = crate::compare::line_diff(&old, &new)
                    .into_iter()
                    .map(|r| match r {
                        crate::compare::Row::Page { old, new } => json!({ "k": "p", "old": old, "new": new }),
                        crate::compare::Row::Line { sign, old_no, new_no, page_old, page_new, parts } => json!({
                            "k": sign.to_string(), "o": old_no, "n": new_no, "po": page_old, "pn": page_new,
                            "parts": parts.iter().map(|(t, e)| json!([t, e])).collect::<Vec<_>>() }),
                    })
                    .collect();
                let answer = json!({ "changes": list, "truncated": truncated, "rows": rows }).to_string();
                let _ = qt.queue(move |mut f| f.as_mut().compared(run, &QString::from(&answer)));
            });
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compare_page(
        &self,
        run: i32,
        old_doc: i32,
        old_path: &QString,
        page_old: i32,
        new_doc: i32,
        new_path: &QString,
        page_new: i32,
        width: i32,
    ) {
        let qt = self.qt_thread();
        let (old_path, new_path) = (old_path.to_string(), new_path.to_string());
        // Pictures of one run in a folder of their own, the older runs removed (the window's Image would keep a cached
        // picture under the same name)
        let base = app_state_dir().join("compare").join(std::process::id().to_string());
        if let Ok(read) = std::fs::read_dir(&base) {
            for e in read.flatten().filter(|e| e.file_name().to_string_lossy() != run.to_string()) {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
        let dir = base.join(run.to_string());
        engine::spawn(Priority::Urgent, move |mu| {
            // A picture is opened for the time of the rendering under a number of its own
            let mut render = |doc: i32, path: &str, page: i32, tmp: u32, scale: Option<f32>| -> Result<(Pixels, f32), String> {
                let id = if doc > 0 { doc as u32 } else { mu.open(tmp, path).map(|()| tmp)? };
                let r = (|| {
                    let b = mu.bounds(id, page)?;
                    let s = scale.unwrap_or(width.max(64) as f32 / (b[2] - b[0]).max(1.0));
                    mu.render(id, page, s, None).map(|p| (p, s))
                })();
                if doc <= 0 {
                    mu.close(tmp);
                }
                r
            };
            let pair = render(old_doc, &old_path, page_old, u32::MAX - 10, None)
                .and_then(|(old, s)| render(new_doc, &new_path, page_new, u32::MAX - 11, Some(s)).map(|(new, _)| (old, new)));
            std::thread::spawn(move || {
                let answer = match pair.and_then(|(old, new)| {
                    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                    let name = |what: &str| dir.join(format!("{what}-{page_old}-{page_new}.png"));
                    let save = |p: &Path, data: Vec<u8>, w: i32, h: i32| {
                        image::RgbaImage::from_raw(w as u32, h as u32, data)
                            .ok_or_else(|| "bad picture".to_string())?
                            .save(p)
                            .map_err(|e| e.to_string())
                    };
                    let (po, pn) = (name("old"), name("new"));
                    save(&po, old.data, old.w, old.h)?;
                    save(&pn, new.data, new.w, new.h)?;
                    let s = |p: &Path| p.display().to_string();
                    Ok(json!({ "ok": true, "old": s(&po), "new": s(&pn),
                        "page_old": page_old, "page_new": page_new }))
                }) {
                    Ok(j) => j,
                    Err(e) => json!({ "ok": false, "error": e }),
                };
                let answer = answer.to_string();
                let _ = qt.queue(move |mut f| f.as_mut().compared_page(run, &QString::from(&answer)));
            });
        });
    }

    pub fn reply(&self, id: i32, answer: &QString) {
        crate::ctl::reply(id, &answer.to_string());
    }

    pub fn theme_json(&self) -> QString {
        QString::from(&theme::theme_json())
    }

    pub fn tr(&self, text: &QString) -> QString {
        QString::from(i18n::tr(&text.to_string()))
    }

    pub fn window_control(&self) -> bool {
        window::available()
    }

    pub fn window_state(&self) -> QString {
        QString::from(&window::state())
    }

    // Header of the window (toolbar): false = headless (settings and --no-header)
    pub fn header(&self) -> bool {
        theme::window_part("header", &args())
    }

    // Header and footer take the accent colour while the app needs the user (settings, --attention / --no-attention)
    pub fn attention(&self) -> bool {
        theme::window_part("attention", &args())
    }

    // Footer (status bar): false = hidden until it has something to say (settings and --no-footer)
    pub fn footer(&self) -> bool {
        theme::window_part("footer", &args())
    }

    pub fn window_buttons(&self) -> bool {
        ui_get(&std::fs::read_to_string(ui_file()).unwrap_or_default(), "window_buttons") != "0"
    }

    pub fn set_window_buttons(&self, on: bool) {
        ui_store("window_buttons", if on { "1" } else { "0" });
    }

    pub fn window_action(&self, name: &QString) -> bool {
        window::run(&name.to_string())
    }

    pub fn ui_state(&self, key: &QString) -> QString {
        QString::from(&ui_get(&std::fs::read_to_string(ui_file()).unwrap_or_default(), &key.to_string()))
    }

    pub fn set_ui_state(&self, key: &QString, value: &QString) {
        ui_store(&key.to_string(), &value.to_string());
    }

    pub fn setting(&self, section: &QString, key: &QString) -> QString {
        QString::from(&theme::setting(&section.to_string(), &key.to_string()).unwrap_or_default())
    }

    pub fn about_rows(&self) -> QString {
        let version =
            option_env!("FILI_PREVIEW_GIT").map(str::to_string).unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
        let rows = [
            (i18n::tr("Also known as"), "fili-preview".to_string()),
            (i18n::tr("Part of"), "Filigrane".to_string()),
            (i18n::tr("Version"), version),
            (i18n::tr("Engine"), format!("MuPDF {}", crate::doc::mupdf::version())),
            (i18n::tr("Reads"), "PDF, EPUB, CBZ, XPS, FB2, images, text, Markdown".to_string()),
            (i18n::tr("Licence"), "AGPL-3.0-or-later".to_string()),
            (i18n::tr("Settings"), "~/.config/filigrane/fili-preview.toml".to_string()),
        ];
        QString::from(&serde_json::to_string(&rows.iter().map(|(k, v)| [k.to_string(), v.clone()]).collect::<Vec<_>>()).unwrap())
    }

    pub fn logs(&self, since: i32) -> QString {
        let (seq, entries) = crate::logs::since(since.max(0) as u64);
        QString::from(&json!({ "seq": seq, "entries": entries }).to_string())
    }

    pub fn log_file(&self) -> QString {
        QString::from(&crate::logs::path().display().to_string())
    }

    pub fn clear_logs(&self) {
        crate::logs::clear();
    }

    pub fn open_path(&self, path: &QString) {
        let _ = quiet(std::process::Command::new("xdg-open").arg(path.to_string())).spawn();
    }

    pub fn ask_lia(&self) {
        if let Ok(mut child) = quiet(std::process::Command::new("fili-ai").arg("here")).spawn() {
            std::thread::spawn(move || child.wait());
        }
    }

    pub fn lia_available(&self) -> bool {
        files::program_exists("fili-ai-daemon")
    }

    pub fn share_available(&self) -> bool {
        share_bin().is_some()
    }

    pub fn share_protocols(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let json = share_run(&["protocols", "--apps"]);
            let _ = qt.queue(move |mut f| f.as_mut().share_protocols_ready(&QString::from(&json)));
        });
    }

    pub fn share_peers(self: Pin<&mut Self>, proto: &QString, tag: &QString) {
        let (proto, tag) = (proto.to_string(), tag.to_string());
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let json = share_run(&["peers", &proto]);
            let _ = qt.queue(move |mut f| {
                f.as_mut().share_peers_ready(&QString::from(&proto), &QString::from(&tag), &QString::from(&json));
            });
        });
    }

    pub fn share_send(&self, proto: &QString, id: &QString, name: &QString, paths: &QString) {
        let mut args = vec!["send-files".to_string(), proto.to_string(), id.to_string(), name.to_string()];
        args.extend(paths.to_string().lines().filter(|l| !l.is_empty()).map(str::to_string));
        let Some(bin) = share_bin() else { return };
        if let Ok(mut child) = quiet(std::process::Command::new(bin).args(args)).spawn() {
            std::thread::spawn(move || child.wait());
        }
    }

    pub fn report_problem(&self, text: &QString) -> QString {
        let said = text.to_string();
        let message = if said.trim().is_empty() { "Problem reported from the Debug panel".to_string() } else { said };
        QString::from(&crate::logs::incident("manual", &message, true).unwrap_or_default())
    }

    pub fn open_settings(&self) {
        let path = theme::path();
        if !path.exists() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&path, theme::SETTINGS_TEMPLATE);
        }
        let _ = quiet(std::process::Command::new("xdg-open").arg(path)).spawn();
    }

    pub fn copy_text(&self, text: &QString) {
        files::wl_copy(text.to_string().as_bytes(), None);
    }

    pub fn start_files(&self) -> QString {
        if std::env::var_os("FILI_PREVIEW_PRINT_JOB").is_some() {
            return QString::from("[]");
        }
        QString::from(&serde_json::to_string(&crate::files_of(&args())).unwrap())
    }

    pub fn start_clipboard(&self) -> bool {
        args().iter().any(|a| a == "--clipboard" || a == "--shot")
    }

    pub fn kind_of(&self, path: &QString) -> QString {
        QString::from(doc::kind_of(Path::new(&path.to_string())).map_or("", Kind::name))
    }

    pub fn exists(&self, path: &QString) -> bool {
        Path::new(&path.to_string()).is_file()
    }

    pub fn url(&self, path: &QString) -> QString {
        QString::from(&files::file_url(&path.to_string()))
    }

    pub fn siblings(&self, path: &QString) -> QString {
        QString::from(&serde_json::to_string(&files::siblings(Path::new(&path.to_string()))).unwrap())
    }

    pub fn reveal(&self, path: &QString) {
        let path = path.to_string();
        // Casier selects the file in its folder; without Casier the folder opens with the default file manager
        if files::program_exists("fili-file") {
            let _ = quiet(std::process::Command::new("fili-file").args(["ctl", "reveal", &path])).spawn();
        } else if let Some(dir) = Path::new(&path).parent() {
            let _ = quiet(std::process::Command::new("xdg-open").arg(dir)).spawn();
        }
    }

    pub fn open_url(&self, url: &QString) {
        let url = url.to_string();
        // Only what a browser or a mail client handles: never a local program through a crafted link
        if ["http://", "https://", "mailto:"].iter().any(|p| url.starts_with(p)) {
            let _ = quiet(std::process::Command::new("xdg-open").arg(url)).spawn();
        }
    }

    pub fn paste_image(&self) -> QString {
        QString::from(&files::paste_image(&app_state_dir().join("clipboard")).unwrap_or_default())
    }

    pub fn copy_image(&self, path: &QString) -> bool {
        files::copy_file_to_clipboard(Path::new(&path.to_string()))
    }

    pub fn temp_file(&self, ext: &QString) -> QString {
        QString::from(&files::temp_file(&app_state_dir().join("tmp"), &ext.to_string()).display().to_string())
    }

    pub fn printers(&self) -> QString {
        QString::from(&crate::printing::printers().to_string())
    }

    pub fn print_prepare(&self, path: &QString, paper: &QString, landscape: bool) -> QString {
        // One path, or several (one per line: the files of one job, printed one after the other)
        let path = path.to_string();
        let files: Vec<std::path::PathBuf> = path.lines().filter(|l| !l.is_empty()).map(std::path::PathBuf::from).collect();
        let dest = files::temp_file(&app_state_dir().join("tmp"), "pdf").display().to_string();
        let answer = match crate::printing::prepare_all(&files, &paper.to_string(), landscape, &dest) {
            Ok(Some(pdf)) => serde_json::json!({ "ok": true, "pdf": pdf, "laid_out": true }),
            Ok(None) => serde_json::json!({ "ok": true, "pdf": path.lines().next().unwrap_or_default(), "laid_out": false }),
            Err(e) => serde_json::json!({ "ok": false, "error": e }),
        };
        QString::from(&answer.to_string())
    }

    pub fn print_send(&self, pdf: &QString, job: &QString) -> QString {
        let job: serde_json::Value = serde_json::from_str(&job.to_string()).unwrap_or_default();
        let answer = match crate::printing::send(&job, &pdf.to_string()) {
            Ok(id) => serde_json::json!({ "ok": true, "job": id }),
            Err(e) => serde_json::json!({ "ok": false, "error": e }),
        };
        QString::from(&answer.to_string())
    }

    pub fn start_print_job(&self) -> QString {
        QString::from(&std::env::var("FILI_PREVIEW_PRINT_JOB").unwrap_or_default())
    }

    pub fn print_save(&self, pdf: &QString, dest: &QString) -> QString {
        let (pdf, dest) = (pdf.to_string(), dest.to_string());
        QString::from(&std::fs::copy(&pdf, &dest).err().map(|e| format!("{dest}: {e}")).unwrap_or_default())
    }

    pub fn desktop_notify(&self, text: &QString) {
        if files::program_exists("notify-send") {
            let _ = std::process::Command::new("notify-send")
                .args(["-a", "Épreuve", "-i", "fili-preview", &text.to_string()])
                .stdin(std::process::Stdio::null())
                .spawn();
        }
    }

    pub fn home_dir(&self) -> QString {
        QString::from(&home())
    }

    pub fn discard_print_file(&self, path: &QString) {
        crate::printing::discard(&path.to_string());
    }

    pub fn publish_context(&self, json: &QString) {
        files::publish_context(&json.to_string());
    }

    pub fn recents(&self) -> QString {
        QString::from(&serde_json::to_string(&files::recents(&app_state_dir())).unwrap())
    }

    pub fn last_page(&self, path: &QString) -> i32 {
        files::last_page(&app_state_dir(), &path.to_string())
    }

    pub fn remember(&self, path: &QString, page: i32) {
        files::remember(&app_state_dir(), &path.to_string(), page);
    }

    pub fn screenshot_path(&self) -> QString {
        QString::from(&files::screenshot_path(theme::setting("markup", "screenshots")).display().to_string())
    }

    pub fn spawn_window(&self, path: &QString) {
        let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("fili-preview"));
        if let Ok(mut child) = quiet(std::process::Command::new(exe).arg("--new-window").arg(path.to_string())).spawn() {
            std::thread::spawn(move || child.wait());
        }
    }

    pub fn image_size(&self, path: &QString) -> QString {
        let (w, h) = crate::imageops::dimensions(Path::new(&path.to_string())).unwrap_or((0, 0));
        QString::from(&format!("[{w},{h}]"))
    }

    pub fn file_info(&self, path: &QString) -> QString {
        let m = std::fs::metadata(path.to_string()).ok();
        let modified = m
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        QString::from(&json!({ "size": m.map_or(0, |m| m.len()), "modified": modified }).to_string())
    }
}

// ---- Characters of pages ----------------------------------------------------------------------------------------------
// Shared by the worker (search) and the interface (selection): the characters of a page of a document at a revision

type CharsKey = (i32, i32, i32);

fn chars_cache() -> &'static Mutex<HashMap<CharsKey, Arc<Vec<Char>>>> {
    static C: OnceLock<Mutex<HashMap<CharsKey, Arc<Vec<Char>>>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cached_chars(key: CharsKey) -> Option<Arc<Vec<Char>>> {
    // A handle on the cached characters, not a copy
    chars_cache().lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&key).cloned()
}

fn store_chars(key: CharsKey, chars: Arc<Vec<Char>>) {
    let mut c = chars_cache().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    // A few thousand pages of text at most: a simple bound, emptied when full
    if c.len() > 4000 {
        c.clear();
    }
    c.insert(key, chars);
}

/// The characters of a page, read on the worker when they are not cached (waits for it)
fn chars_of(doc: i32, page: i32, rev: i32) -> Arc<Vec<Char>> {
    if let Some(c) = cached_chars((doc, page, rev)) {
        return c;
    }
    let chars = Arc::new(engine::call(move |mu| mu.chars(doc as u32, page).unwrap_or_default()));
    // One handle for the cache, one for the caller
    store_chars((doc, page, rev), Arc::clone(&chars));
    chars
}

// ---- Documents --------------------------------------------------------------------------------------------------------

static NEXT_DOC: AtomicU64 = AtomicU64::new(1);

// The properties of one tab, as QML reads them (each flag is its own property)
#[derive(Default)]
#[allow(clippy::struct_excessive_bools)]
pub struct EpDocumentRust {
    doc_id: i32,
    path: QString,
    kind: QString,
    title: QString,
    page_count: i32,
    sizes: QString,
    outline: QString,
    error: QString,
    locked: bool,
    pdf: bool,
    dirty: bool,
    revision: i32,
    text: QString,
    changed_on_disk: bool,
    query: QString,
    hit_count: i32,
    searching: bool,
    search_rev: i32,
    selected_text: QString,
    selection_rev: i32,
    // Places found: page -> list of places, each a list of boxes; and their order (page, index on the page)
    hits: HashMap<i32, Vec<Vec<[f32; 4]>>>,
    hit_order: Vec<(i32, usize)>,
    search_gen: Arc<AtomicU64>,
    // Selection: page -> boxes
    selection: HashMap<i32, Vec<[f32; 4]>>,
    // The watcher of the file stops when this turns false
    watching: Option<Arc<AtomicBool>>,
    opened: bool,
    editable: bool,
    can_undo: bool,
    can_redo: bool,
    reversible: bool,
    // Transaction of fili-tx of the last save, and when Épreuve itself last wrote the file (its own change is not a reload)
    saved_tx: Option<String>,
    own_write: Option<Instant>,
    display: QString,
    annot_rev: i32,
    // Copies of a picture after each operation, and how many of them are applied (Undo goes back one)
    img_steps: Vec<PathBuf>,
    img_at: usize,
    // Counts the reductions asked (Reduce File Size): an older one still running stops
    reduce_gen: Arc<AtomicU64>,
    // The same for Recognise Text
    ocr_gen: Arc<AtomicU64>,
    // The text block being typed again: where it was, what it was, and the place of the undo journal right after it was taken
    // off (anything edited since, and the block goes back the ordinary way)
    reopened: Option<Reopened>,
    // Separator of a table chosen in the menu (None: guessed); kept when the file is read again
    table_sep: Option<char>,
}

struct Reopened {
    page: i32,
    index: i32,
    pos: i32,
    annot: crate::doc::mupdf::Annot,
}

impl Drop for EpDocumentRust {
    fn drop(&mut self) {
        if let Some(w) = self.watching.take() {
            w.store(false, Ordering::Relaxed);
        }
        if self.opened {
            let id = self.doc_id as u32;
            engine::spawn(Priority::Urgent, move |mu| mu.close(id));
        }
    }
}

fn file_title(path: &str) -> String {
    Path::new(path).file_name().map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned())
}

// QML invokables: cxx-qt exposes them as methods of the object, used or not
#[expect(clippy::unused_self)]
impl qobject::EpDocument {
    pub fn open(mut self: Pin<&mut Self>, path: &QString) -> bool {
        let path = path.to_string();
        let kind = doc::kind_of(Path::new(&path));
        {
            let mut me = self.as_mut().rust_mut();
            if me.doc_id == 0 {
                me.doc_id = NEXT_DOC.fetch_add(1, Ordering::Relaxed) as i32;
            }
            me.path = QString::from(&path);
            me.title = QString::from(&file_title(&path));
            me.kind = QString::from(kind.map_or("", Kind::name));
        }
        self.as_mut().watch();
        let ok = self.as_mut().load();
        self.as_mut().changed();
        ok
    }

    // Reads the file (again): pages and their sizes, contents, or the text
    fn load(mut self: Pin<&mut Self>) -> bool {
        let path = self.path.to_string();
        let id = self.doc_id;
        let kind = doc::kind_of(Path::new(&path));
        let result: Result<(), String> = match kind {
            None => Err(i18n::tr("Épreuve cannot show this kind of file").to_string()),
            Some(Kind::Paged) => {
                let p = path.clone();
                let opened = engine::call(move |mu| -> Result<(bool, bool), String> {
                    mu.open(id as u32, &p)?;
                    Ok((mu.needs_password(id as u32)?, mu.is_pdf(id as u32)))
                });
                match opened {
                    Ok((locked, pdf)) => {
                        let mut me = self.as_mut().rust_mut();
                        me.opened = true;
                        me.locked = locked;
                        me.pdf = pdf;
                        me.editable = pdf && !locked;
                        if locked { Ok(()) } else { self.as_mut().read_pages() }
                    }
                    Err(e) => Err(e),
                }
            }
            Some(Kind::Image) => {
                // Qt draws the picture; the document has one page whose size QML reports. A RAW photo is shown by the JPEG
                // preview it carries (read only: its pixels are the camera's)
                let raw = crate::imageops::is_raw(Path::new(&path));
                let mut me = self.as_mut().rust_mut();
                me.page_count = 1;
                me.editable = !raw;
                for f in me.img_steps.drain(..) {
                    let _ = std::fs::remove_file(f);
                }
                me.img_at = 0;
                Ok(())
            }
            Some(Kind::Table) => crate::table::load(Path::new(&path), self.table_sep).map(|t| {
                let mut me = self.as_mut().rust_mut();
                me.text = QString::from(&t);
                me.page_count = 1;
            }),
            Some(k) => crate::text::load(Path::new(&path), k).map(|t| {
                let mut me = self.as_mut().rust_mut();
                me.text = QString::from(&t);
                me.page_count = 1;
            }),
        };
        let ok = result.is_ok();
        {
            let mut me = self.as_mut().rust_mut();
            me.error = QString::from(&result.err().unwrap_or_default());
            me.revision = me.revision.wrapping_add(1);
            me.dirty = false;
            me.changed_on_disk = false;
            me.can_undo = false;
            me.can_redo = false;
            me.display = me.path.clone();
            if kind == Some(Kind::Image)
                && crate::imageops::is_raw(Path::new(&path))
                && let Some(p) = crate::imageops::raw_preview(Path::new(&path), &app_state_dir().join("raw"))
            {
                me.display = QString::from(&p.display().to_string());
            }
            me.annot_rev = me.annot_rev.wrapping_add(1);
        }
        ok
    }

    // After an edit (or its undo): pages read again, the views draw again, the state of Undo / Redo
    fn edited(mut self: Pin<&mut Self>) {
        let id = self.doc_id as u32;
        let (unsaved, undo, redo) = engine::call(move |mu| (mu.unsaved(id), mu.can_undo(id, false), mu.can_undo(id, true)));
        let r = self.as_mut().read_pages();
        {
            let mut me = self.as_mut().rust_mut();
            me.dirty = unsaved || undo;
            me.can_undo = undo;
            me.can_redo = redo;
            me.revision = me.revision.wrapping_add(1);
            if let Err(e) = r {
                me.error = QString::from(&e);
            }
        }
        self.as_mut().clear_selection();
        self.as_mut().changed();
    }

    // Runs a page operation as one step of Undo; true when it was done
    fn page_op(
        mut self: Pin<&mut Self>,
        label: &str,
        op: impl FnOnce(&mut crate::doc::mupdf::Mu, u32) -> Result<(), String> + Send + 'static,
    ) -> Result<(), String> {
        if !self.editable {
            return Err(i18n::tr("Only the pages of a PDF can be changed").to_string());
        }
        let id = self.doc_id as u32;
        let label = label.to_string();
        let r = engine::call(move |mu| mu.edit(id, &label, |mu| op(mu, id)));
        self.as_mut().edited();
        r
    }

    // Page count, sizes and table of contents of an open paged document
    fn read_pages(mut self: Pin<&mut Self>) -> Result<(), String> {
        let id = self.doc_id as u32;
        let (count, sizes, outline) = engine::call(move |mu| -> Result<_, String> {
            // A PDF from its page tree, without loading each page (fast on books of thousands of pages)
            let sizes = mu.page_sizes(id)?;
            Ok((sizes.len() as i32, sizes, mu.outline(id).unwrap_or_default()))
        })?;
        let outline: Vec<_> = outline
            .iter()
            .map(|o| json!({ "level": o.level, "page": o.page, "y": o.y, "title": o.title, "uri": o.uri }))
            .collect();
        let mut me = self.as_mut().rust_mut();
        me.page_count = count;
        me.sizes = QString::from(&serde_json::to_string(&sizes).unwrap());
        me.outline = QString::from(&serde_json::to_string(&outline).unwrap());
        Ok(())
    }

    // Watches the folder of the file: a change of the file (written in place or replaced by a rename) is announced
    fn watch(mut self: Pin<&mut Self>) {
        if let Some(w) = self.as_mut().rust_mut().watching.take() {
            w.store(false, Ordering::Relaxed);
        }
        let path = PathBuf::from(self.path.to_string());
        let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else { return };
        let name = name.to_string_lossy().into_owned();
        let alive = Arc::new(AtomicBool::new(true));
        // The flag is shared with the watching thread, which stops when it turns false
        self.as_mut().rust_mut().watching = Some(Arc::clone(&alive));
        let qt = self.qt_thread();
        watch_dir(dir.to_path_buf(), move |changed| {
            if !alive.load(Ordering::Relaxed) {
                return false;
            }
            if changed == name {
                return qt
                    .queue(|mut d| {
                        if d.own_write.is_none_or(|t| t.elapsed().as_millis() > 1500) {
                            d.as_mut().file_changed();
                        }
                    })
                    .is_ok();
            }
            true
        });
    }

    pub fn set_separator(mut self: Pin<&mut Self>, name: &QString) -> bool {
        if self.kind.to_string() != "table" {
            return false;
        }
        self.as_mut().rust_mut().table_sep = crate::table::separator(&name.to_string());
        let ok = self.as_mut().load();
        self.as_mut().changed();
        ok
    }

    pub fn reload(mut self: Pin<&mut Self>) -> bool {
        if self.dirty {
            self.as_mut().rust_mut().changed_on_disk = true;
            self.as_mut().changed();
            return false;
        }
        if !Path::new(&self.path.to_string()).is_file() {
            // Deleted or moved away: the document stays as it was, the footer says so
            self.as_mut().rust_mut().changed_on_disk = true;
            self.as_mut().changed();
            return false;
        }
        let ok = self.as_mut().load();
        let q = self.query.clone();
        if !q.is_empty() {
            self.as_mut().search(&q);
        }
        self.as_mut().clear_selection();
        self.as_mut().changed();
        ok
    }

    pub fn close(mut self: Pin<&mut Self>) {
        if let Some(w) = self.as_mut().rust_mut().watching.take() {
            w.store(false, Ordering::Relaxed);
        }
        if self.opened {
            let id = self.doc_id as u32;
            engine::spawn(Priority::Urgent, move |mu| mu.close(id));
            self.as_mut().rust_mut().opened = false;
        }
    }

    pub fn unlock(mut self: Pin<&mut Self>, password: &QString) -> bool {
        let id = self.doc_id as u32;
        let pw = password.to_string();
        if !engine::call(move |mu| mu.authenticate(id, &pw).unwrap_or(false)) {
            return false;
        }
        self.as_mut().rust_mut().locked = false;
        let r = self.as_mut().read_pages();
        {
            let mut me = self.as_mut().rust_mut();
            me.error = QString::from(&r.err().unwrap_or_default());
            me.revision = me.revision.wrapping_add(1);
        }
        self.as_mut().changed();
        true
    }

    pub fn metadata(&self) -> QString {
        let path = self.path.to_string();
        let id = self.doc_id as u32;
        let paged = self.kind.to_string() == "paged" && self.opened;
        let info = if paged {
            engine::call(move |mu| {
                let keys = [
                    "format",
                    "encryption",
                    "info:Title",
                    "info:Author",
                    "info:Subject",
                    "info:Keywords",
                    "info:Creator",
                    "info:Producer",
                    "info:CreationDate",
                    "info:ModDate",
                ];
                keys.iter().filter_map(|k| mu.metadata(id, k).map(|v| (k.to_string(), v))).collect::<Vec<_>>()
            })
        } else {
            Vec::new()
        };
        QString::from(&crate::inspect::metadata_json(Path::new(&path), &self.kind.to_string(), self.page_count, &info))
    }

    pub fn links_on(&self, page: i32) -> QString {
        if self.kind.to_string() != "paged" || !self.opened || self.locked {
            return QString::from("[]");
        }
        let id = self.doc_id as u32;
        let links = engine::call(move |mu| mu.links(id, page).unwrap_or_default());
        let v: Vec<_> = links.iter().map(|l| json!({ "r": l.rect, "page": l.page, "y": l.y, "uri": l.uri })).collect();
        QString::from(&serde_json::to_string(&v).unwrap())
    }

    pub fn search(mut self: Pin<&mut Self>, query: &QString) {
        let q = query.to_string();
        let generation = self.search_gen.fetch_add(1, Ordering::Relaxed) + 1;
        {
            let mut me = self.as_mut().rust_mut();
            me.query = QString::from(&q);
            me.hits.clear();
            me.hit_order.clear();
            me.hit_count = 0;
            me.searching = !q.trim().is_empty() && me.kind.to_string() == "paged" && me.opened && !me.locked;
            me.search_rev = me.search_rev.wrapping_add(1);
        }
        self.as_mut().search_changed();
        if !self.searching {
            return;
        }
        let (id, rev, count) = (self.doc_id, self.revision, self.page_count);
        let gen_now = Arc::clone(&self.search_gen);
        // Shared by the page jobs instead of a copy of the text for each page
        let q: Arc<str> = q.into();
        // One job per page, after the pages on screen: each one adds its places as soon as they are found
        for page in 0..count {
            let qt = self.qt_thread();
            // Shared handles for the job of this page: the query and the generation it checks
            let q = Arc::clone(&q);
            let gen_now = Arc::clone(&gen_now);
            engine::spawn(Priority::Later, move |mu| {
                if gen_now.load(Ordering::Relaxed) != generation {
                    return;
                }
                let chars = if let Some(c) = cached_chars((id, page, rev)) {
                    c
                } else {
                    let c = Arc::new(mu.chars(id as u32, page).unwrap_or_default());
                    // One handle for the cache, one for this job
                    store_chars((id, page, rev), Arc::clone(&c));
                    c
                };
                let places: Vec<Vec<[f32; 4]>> =
                    doc::find(&chars, &q).into_iter().map(|(a, b)| doc::boxes(&chars, a, b)).collect();
                let last = page == count - 1;
                if places.is_empty() && !last {
                    return;
                }
                let _ = qt.queue(move |mut d| {
                    if d.search_gen.load(Ordering::Relaxed) != generation {
                        return;
                    }
                    let mut me = d.as_mut().rust_mut();
                    for i in 0..places.len() {
                        me.hit_order.push((page, i));
                    }
                    me.hit_order.sort_unstable();
                    me.hit_count = me.hit_order.len() as i32;
                    if !places.is_empty() {
                        me.hits.insert(page, places);
                    }
                    if last {
                        me.searching = false;
                    }
                    me.search_rev = me.search_rev.wrapping_add(1);
                    d.as_mut().search_changed();
                });
            });
        }
    }

    pub fn hits_on(&self, page: i32) -> QString {
        QString::from(&serde_json::to_string(self.hits.get(&page).map_or(&Vec::new(), |v| v)).unwrap())
    }

    pub fn hit(&self, index: i32) -> QString {
        let Some(&(page, i)) = self.hit_order.get(index.max(0) as usize) else { return QString::from("null") };
        let r = self.hits.get(&page).and_then(|v| v.get(i)).and_then(|b| b.first()).copied().unwrap_or([0.0; 4]);
        QString::from(&json!({ "page": page, "r": r }).to_string())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn select(mut self: Pin<&mut Self>, page_a: i32, xa: f64, ya: f64, page_b: i32, xb: f64, yb: f64, mode: i32) {
        if self.kind.to_string() != "paged" || !self.opened || self.locked {
            return;
        }
        let (id, rev) = (self.doc_id, self.revision);
        // In reading order: the start is the earlier point
        let ((pa, xa, ya), (pb, xb, yb)) = if (page_b, yb) < (page_a, ya) && page_b <= page_a {
            ((page_b, xb, yb), (page_a, xa, ya))
        } else {
            ((page_a, xa, ya), (page_b, xb, yb))
        };
        let mut boxes = HashMap::new();
        let mut text = String::new();
        for page in pa..=pb {
            let chars = chars_of(id, page, rev);
            let mut from = if page == pa { doc::index_at(&chars, xa as f32, ya as f32) } else { 0 };
            let mut to = if page == pb { doc::index_at(&chars, xb as f32, yb as f32) } else { chars.len() };
            if pa == pb && from > to {
                std::mem::swap(&mut from, &mut to);
            }
            if mode == 1 || mode == 2 {
                let span = |i| if mode == 1 { doc::word_at(&chars, i) } else { doc::line_at(&chars, i) };
                if page == pa {
                    from = span(from).0;
                }
                if page == pb && to > 0 {
                    to = span(to.saturating_sub(usize::from(mode == 1 && to > from))).1.max(to);
                }
            }
            let b = doc::boxes(&chars, from, to);
            if !b.is_empty() {
                boxes.insert(page, b);
            }
            text.push_str(&doc::text(&chars, from, to));
        }
        let mut me = self.as_mut().rust_mut();
        me.selection = boxes;
        me.selected_text = QString::from(text.trim_end());
        me.selection_rev = me.selection_rev.wrapping_add(1);
        self.as_mut().selection_changed();
    }

    pub fn select_block(mut self: Pin<&mut Self>, page: i32, x0: f64, y0: f64, x1: f64, y1: f64) {
        if self.kind.to_string() != "paged" || !self.opened || self.locked {
            return;
        }
        let chars = chars_of(self.doc_id, page, self.revision);
        let (boxes, text) = doc::block(&chars, [x0 as f32, y0 as f32, x1 as f32, y1 as f32]);
        let mut me = self.as_mut().rust_mut();
        me.selection = if boxes.is_empty() { HashMap::new() } else { HashMap::from([(page, boxes)]) };
        me.selected_text = QString::from(&text);
        me.selection_rev = me.selection_rev.wrapping_add(1);
        self.as_mut().selection_changed();
    }

    pub fn select_page(mut self: Pin<&mut Self>, page: i32) {
        if self.kind.to_string() != "paged" || !self.opened || self.locked {
            return;
        }
        let chars = chars_of(self.doc_id, page, self.revision);
        let mut me = self.as_mut().rust_mut();
        me.selection = HashMap::from([(page, doc::boxes(&chars, 0, chars.len()))]);
        me.selected_text = QString::from(doc::text(&chars, 0, chars.len()).trim_end());
        me.selection_rev = me.selection_rev.wrapping_add(1);
        self.as_mut().selection_changed();
    }

    pub fn clear_selection(mut self: Pin<&mut Self>) {
        if self.selection.is_empty() && self.selected_text.is_empty() {
            return;
        }
        let mut me = self.as_mut().rust_mut();
        me.selection.clear();
        me.selected_text = QString::default();
        me.selection_rev = me.selection_rev.wrapping_add(1);
        self.as_mut().selection_changed();
    }

    pub fn selection_on(&self, page: i32) -> QString {
        QString::from(&serde_json::to_string(self.selection.get(&page).map_or(&Vec::new(), |v| v)).unwrap())
    }

    pub fn export_pdf(&self, dest: &QString) -> QString {
        let dest = dest.to_string();
        let (id, pdf, opened, locked) = (self.doc_id as u32, self.pdf, self.opened, self.locked);
        let path = PathBuf::from(self.path.to_string());
        let r = match self.kind.to_string().as_str() {
            "paged" if locked => Err(i18n::tr("Unlock the document first: it is protected by a password").to_string()),
            "paged" if opened && pdf => engine::call(move |mu| mu.save_pdf(id, &dest, false, false)),
            "paged" if opened => engine::call(move |mu| mu.write_pdf(id, &dest)),
            "paged" => Err(i18n::tr("This document cannot be written as a PDF").to_string()),
            // A picture becomes a one-page PDF (a format MuPDF does not read is decoded first)
            "image" => crate::printing::picture_pdf(&path, &dest),
            _ => self.write_text_pdf(&dest),
        };
        QString::from(&r.err().unwrap_or_default())
    }

    // Text, Markdown, code, table, font: what the window shows (the separator chosen for a table included), laid out on A4
    // pages by MuPDF
    fn write_text_pdf(&self, dest: &str) -> Result<(), String> {
        let path = PathBuf::from(self.path.to_string());
        let kind = Kind::from_name(&self.kind.to_string())
            .ok_or_else(|| i18n::tr("This document cannot be written as a PDF").to_string())?;
        let content = self.text.to_string();
        let html = crate::printable::html(kind, &content, &path)?;
        crate::printing::html_pdf(&html, &path, crate::printable::page(kind, &content), dest)
    }

    pub fn export_clean(&self, dest: &QString) -> QString {
        let dest = dest.to_string();
        let (id, pdf, opened) = (self.doc_id as u32, self.pdf, self.opened);
        let r = match self.kind.to_string().as_str() {
            "paged" if opened && pdf => engine::call(move |mu| mu.save_pdf(id, &dest, false, true)),
            "image" => crate::imageops::strip_metadata(Path::new(&self.display.to_string()), Path::new(&dest)),
            _ => Err(i18n::tr("Only a PDF or a picture can be exported without metadata").to_string()),
        };
        QString::from(&r.err().unwrap_or_default())
    }

    pub fn reduce(mut self: Pin<&mut Self>, megabytes: f64) -> i32 {
        let run = self.reduce_gen.fetch_add(1, Ordering::Relaxed) + 1;
        // Shared with the worker, which stops when a newer run bumps it
        let generation = Arc::clone(&self.reduce_gen);
        let target = (megabytes.max(0.01) * 1e6) as u64;
        let (id, pdf, opened) = (self.doc_id as u32, self.pdf, self.opened);
        let image = self.kind.to_string() == "image";
        let source = PathBuf::from(if image { self.display.to_string() } else { self.path.to_string() });
        let original = std::fs::metadata(&source).map_or(0, |m| m.len());
        // One folder per run, the older ones removed
        let base = reduce_dir();
        if let Ok(read) = std::fs::read_dir(&base) {
            for e in read.flatten() {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
        let dir = base.join(run.to_string());
        let qt = self.as_mut().qt_thread();
        let answer = move |o: Result<crate::reduce::Outcome, String>| {
            let json = match o {
                Ok(o) => json!({ "ok": true, "path": o.path.display().to_string(), "size": o.size,
                    "size_text": crate::reduce::megabytes(o.size), "original": original,
                    "original_text": crate::reduce::megabytes(original), "reached": o.reached, "detail": o.detail,
                    "ext": o.ext, "already": false }),
                Err(e) => json!({ "ok": false, "error": e }),
            };
            let _ = qt.queue(move |mut d| d.as_mut().reduced(run as i32, &QString::from(&json.to_string())));
        };
        if let Err(e) = std::fs::create_dir_all(&dir) {
            answer(Err(e.to_string()));
            return run as i32;
        }
        if !(image || (opened && pdf)) {
            answer(Err(i18n::tr("Only a PDF or a picture can be reduced").to_string()));
            return run as i32;
        }
        if original > 0 && original <= target && !self.dirty {
            let qt = self.as_mut().qt_thread();
            let json = json!({ "ok": true, "already": true, "original": original,
                "original_text": crate::reduce::megabytes(original), "reached": true });
            let _ = qt.queue(move |mut d| d.as_mut().reduced(run as i32, &QString::from(&json.to_string())));
            return run as i32;
        }
        let go_on = move || generation.load(Ordering::Relaxed) == run;
        if image {
            std::thread::spawn(move || answer(crate::reduce::picture(&source, target, &dir, &go_on)));
        } else {
            // The PDF as it is now (edits included) written by the worker, then reduced by a context of its own
            let plain = dir.join("source.pdf");
            let p = plain.display().to_string();
            engine::spawn(Priority::Urgent, move |mu| {
                let r = mu.save_plain(id, &p);
                std::thread::spawn(move || {
                    let r = r.and_then(|()| crate::reduce::pdf(&plain, target, &dir, &go_on));
                    let _ = std::fs::remove_file(&plain);
                    answer(r);
                });
            });
        }
        run as i32
    }

    pub fn recognise(mut self: Pin<&mut Self>, languages: &QString) -> i32 {
        let run = self.ocr_gen.fetch_add(1, Ordering::Relaxed) + 1;
        let langs = languages.to_string();
        if langs.is_empty() {
            return run as i32;
        }
        // Shared with the worker, which stops when a newer run bumps it
        let generation = Arc::clone(&self.ocr_gen);
        let (id, pdf, opened) = (self.doc_id as u32, self.pdf, self.opened);
        let image = self.kind.to_string() == "image";
        let source = PathBuf::from(if image { self.display.to_string() } else { self.path.to_string() });
        let base = work_dir();
        if let Ok(read) = std::fs::read_dir(&base) {
            for e in read.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("ocr-")) {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
        let dir = base.join(format!("ocr-{run}"));
        let qt = self.as_mut().qt_thread();
        let answer = move |o: Result<crate::ocr::Outcome, String>| {
            let json = match o {
                Ok(o) => {
                    let size = std::fs::metadata(&o.path).map_or(0, |m| m.len());
                    json!({ "ok": true, "path": o.path.display().to_string(), "read": o.read, "kept": o.kept,
                        "size_text": crate::reduce::megabytes(size) })
                }
                Err(e) => json!({ "ok": false, "error": e }),
            };
            let _ = qt.queue(move |mut d| d.as_mut().recognised(run as i32, &QString::from(&json.to_string())));
        };
        if !(image || (opened && pdf)) {
            answer(Err(i18n::tr("Only a PDF or a picture can be recognised").to_string()));
            return run as i32;
        }
        let qt2 = self.as_mut().qt_thread();
        let progress = move |page: usize, count: usize| {
            let _ = qt2.queue(move |mut d| d.as_mut().recognising(run as i32, page as i32, count as i32));
        };
        let go_on = move || generation.load(Ordering::Relaxed) == run;
        let work = move |src: PathBuf| {
            std::thread::spawn(move || {
                let r = crate::ocr::recognise(&src, &langs, &dir, &progress, &go_on);
                // The unencrypted copy of a PDF made for the run
                if src.starts_with(work_dir()) {
                    let _ = std::fs::remove_file(&src);
                }
                answer(r);
            });
        };
        if image {
            work(source);
        } else {
            // The PDF as it is now (edits included), written by the worker, then read by a context of its own
            let plain = work_dir().join(format!("ocr-source-{run}.pdf"));
            let p = plain.display().to_string();
            let _ = std::fs::create_dir_all(work_dir());
            engine::spawn(Priority::Urgent, move |mu| {
                if let Err(e) = mu.save_plain(id, &p) {
                    log::warn!("recognise: {e}");
                }
                work(plain);
            });
        }
        run as i32
    }

    pub fn read_words(mut self: Pin<&mut Self>, languages: &QString) -> i32 {
        let run = self.ocr_gen.fetch_add(1, Ordering::Relaxed) + 1;
        let (src, langs) = (PathBuf::from(self.display.to_string()), languages.to_string());
        let qt = self.as_mut().qt_thread();
        std::thread::spawn(move || {
            let json = match crate::ocr::words(&src, &langs, &app_state_dir().join("ocr-words")) {
                Ok(words) => {
                    json!({ "ok": true, "words": words.iter().map(|w| json!({ "t": w.text, "r": w.rect, "l": w.line })).collect::<Vec<_>>() })
                }
                Err(e) => json!({ "ok": false, "error": e }),
            };
            let _ = qt.queue(move |mut d| d.as_mut().words_read(run as i32, &QString::from(&json.to_string())));
        });
        run as i32
    }

    pub fn keep_reduced(&self, path: &QString, dest: &QString) -> QString {
        let (src, dest) = (PathBuf::from(path.to_string()), PathBuf::from(dest.to_string()));
        let r = if !src.starts_with(reduce_dir()) && !src.starts_with(work_dir()) {
            Err("not a reduced copy".to_string())
        } else {
            std::fs::copy(&src, &dest).map(|_| crate::save::made(&dest)).map_err(|e| e.to_string())
        };
        QString::from(&r.err().unwrap_or_default())
    }

    pub fn rotate_pages(self: Pin<&mut Self>, pages: &QString, delta: i32) -> bool {
        let pages = page_list(pages);
        self.page_op("Rotate", move |mu, id| pages.iter().try_for_each(|p| mu.rotate_page(id, *p, delta))).is_ok()
    }

    pub fn delete_pages(self: Pin<&mut Self>, pages: &QString) -> bool {
        let mut pages = page_list(pages);
        if pages.is_empty() || pages.len() as i32 >= self.page_count {
            // A PDF keeps at least one page
            return false;
        }
        pages.sort_unstable_by(|a, b| b.cmp(a));
        pages.dedup();
        self.page_op("Delete pages", move |mu, id| pages.iter().try_for_each(|p| mu.delete_page(id, *p))).is_ok()
    }

    pub fn move_page(self: Pin<&mut Self>, from: i32, to: i32) -> bool {
        let n = self.page_count;
        if from < 0 || from >= n || to < 0 || to > n || to == from || to == from + 1 {
            return false;
        }
        let order = moved_order(n, from, to);
        self.page_op("Move page", move |mu, id| mu.rearrange(id, &order)).is_ok()
    }

    pub fn insert_file(self: Pin<&mut Self>, path: &QString, at: i32) -> QString {
        let path = path.to_string();
        let tmp = u32::MAX - self.doc_id as u32;
        let r = self.page_op("Insert pages", move |mu, id| {
            mu.open(tmp, &path)?;
            let r = (|| {
                let n = mu.count(tmp)?;
                for i in 0..n {
                    mu.copy_page(id, if at < 0 { -1 } else { at + i }, tmp, i)?;
                }
                Ok(())
            })();
            mu.close(tmp);
            r
        });
        QString::from(&r.err().unwrap_or_default())
    }

    pub fn insert_from(self: Pin<&mut Self>, other: i32, page: i32, at: i32) -> QString {
        let r = self.page_op("Insert page", move |mu, id| mu.copy_page(id, at, other as u32, page));
        QString::from(&r.err().unwrap_or_default())
    }

    pub fn extract_pages(&self, pages: &QString, dest: &QString) -> QString {
        let pages = page_list(pages);
        let dest = dest.to_string();
        let (id, tmp) = (self.doc_id as u32, u32::MAX - 1 - self.doc_id as u32);
        if !self.opened || pages.is_empty() {
            return QString::from(i18n::tr("No page to extract"));
        }
        let target = dest.clone();
        let r = engine::call(move |mu| {
            mu.new_pdf(tmp)?;
            let r = pages
                .iter()
                .try_for_each(|p| mu.copy_page(tmp, -1, id, *p))
                .and_then(|()| mu.save_pdf(tmp, &target, true, false));
            mu.close(tmp);
            r
        });
        if r.is_ok() {
            crate::save::made(Path::new(&dest));
        }
        QString::from(&r.err().unwrap_or_default())
    }

    pub fn undo(mut self: Pin<&mut Self>) {
        if self.kind.to_string() == "image" {
            if self.img_at > 0 {
                let at = self.img_at - 1;
                self.as_mut().image_step(at);
            }
            return;
        }
        let id = self.doc_id as u32;
        if self.can_undo && engine::call(move |mu| mu.undo(id, false)).is_ok() {
            self.as_mut().edited();
        }
    }

    pub fn redo(mut self: Pin<&mut Self>) {
        if self.kind.to_string() == "image" {
            if self.img_at < self.img_steps.len() {
                let at = self.img_at + 1;
                self.as_mut().image_step(at);
            }
            return;
        }
        let id = self.doc_id as u32;
        if self.can_redo && engine::call(move |mu| mu.undo(id, true)).is_ok() {
            self.as_mut().edited();
        }
    }

    pub fn save(mut self: Pin<&mut Self>) -> QString {
        if !self.dirty {
            return QString::default();
        }
        let original = PathBuf::from(self.path.to_string());
        let tmp = crate::save::sibling_temp(&original);
        let id = self.doc_id as u32;
        let target = tmp.display().to_string();
        let written = engine::call(move |mu| mu.save_pdf(id, &target, false, false));
        let r = written.and_then(|()| {
            self.as_mut().rust_mut().own_write = Some(Instant::now());
            crate::save::swap_in(&original, &tmp, &app_state_dir().join("originals"))
        });
        let _ = std::fs::remove_file(&tmp);
        match r {
            Ok(tx) => {
                {
                    let mut me = self.as_mut().rust_mut();
                    me.reversible = tx.is_some();
                    me.saved_tx = tx;
                }
                // The saved file is read again: what is shown is what is on disk
                let ok = self.as_mut().load();
                self.as_mut().changed();
                QString::from(if ok { "" } else { i18n::tr("Saved, but the file could not be read again") })
            }
            Err(e) => QString::from(&e),
        }
    }

    pub fn save_as(mut self: Pin<&mut Self>, dest: &QString) -> QString {
        let dest = PathBuf::from(dest.to_string());
        if dest == Path::new(&self.path.to_string()) {
            return self.save();
        }
        let id = self.doc_id as u32;
        let exists = dest.exists();
        let target = if exists { crate::save::sibling_temp(&dest) } else { dest.clone() };
        let t = target.display().to_string();
        let r = engine::call(move |mu| mu.save_pdf(id, &t, false, false)).and_then(|()| {
            if exists {
                crate::save::swap_in(&dest, &target, &app_state_dir().join("originals")).map(|_| ())
            } else {
                crate::save::made(&dest);
                Ok(())
            }
        });
        if let Err(e) = r {
            let _ = std::fs::remove_file(&target).ok().filter(|()| exists);
            return QString::from(&e);
        }
        // The tab now shows the new file
        self.as_mut().close();
        let p = QString::from(&dest.display().to_string());
        self.as_mut().open(&p);
        QString::default()
    }

    pub fn revert(mut self: Pin<&mut Self>) -> QString {
        if self.dirty {
            self.as_mut().rust_mut().dirty = false;
            self.as_mut().load();
            self.as_mut().changed();
            return QString::default();
        }
        let Some(tx) = self.saved_tx.clone() else { return QString::from(i18n::tr("Nothing to revert")) };
        if let Err(e) = crate::save::undo_save(&tx) {
            return QString::from(&e);
        }
        {
            let mut me = self.as_mut().rust_mut();
            me.saved_tx = None;
            me.reversible = false;
            me.own_write = Some(Instant::now());
        }
        self.as_mut().load();
        self.as_mut().changed();
        QString::default()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn annotate(
        mut self: Pin<&mut Self>,
        page: i32,
        kind: i32,
        points: &QString,
        color: &QString,
        width: f64,
        text: &QString,
        size: f64,
        font: &QString,
        align: i32,
    ) -> bool {
        // null separates two strokes of ink: NaN for the shim
        let pts: Vec<f32> = serde_json::from_str::<Vec<Option<f64>>>(&points.to_string())
            .unwrap_or_default()
            .into_iter()
            .map(|v| v.map_or(f32::NAN, |v| v as f32))
            .collect();
        if pts.len() < 2 {
            return false;
        }
        let rgb = rgb_of(&color.to_string());
        let (text, font) = (text.to_string(), font.to_string());
        let font = if ["Helv", "TiRo", "Cour"].contains(&font.as_str()) { font } else { "Helv".to_string() };
        let opacity = if kind == 0 { 0.5 } else { 1.0 };
        let r = self.as_mut().page_op("Markup", move |mu, id| {
            mu.add_annot(id, page, kind, &pts, rgb, opacity, width as f32, &text, size as f32, &font, align).map(|_| ())
        });
        self.as_mut().rust_mut().annot_rev += 1;
        self.as_mut().changed();
        r.is_ok()
    }

    pub fn annotate_selection(mut self: Pin<&mut Self>, kind: i32, color: &QString) -> i32 {
        let marks: Vec<(i32, Vec<f32>)> =
            self.selection.iter().map(|(p, boxes)| (*p, boxes.iter().flat_map(|b| b.iter().copied()).collect())).collect();
        if marks.is_empty() {
            return 0;
        }
        let n = marks.len() as i32;
        let rgb = rgb_of(&color.to_string());
        let opacity = if kind == 0 { 0.5 } else { 1.0 };
        let r = self.as_mut().page_op("Markup", move |mu, id| {
            marks
                .iter()
                .try_for_each(|(page, pts)| mu.add_annot(id, *page, kind, pts, rgb, opacity, 1.0, "", 0.0, "", 0).map(|_| ()))
        });
        self.as_mut().rust_mut().annot_rev += 1;
        self.as_mut().changed();
        if r.is_ok() { n } else { 0 }
    }

    pub fn annotations(&self) -> QString {
        if !self.opened || !self.pdf || self.locked {
            return QString::from("[]");
        }
        let (id, n) = (self.doc_id as u32, self.page_count);
        let list = engine::call(move |mu| {
            let mut out = Vec::new();
            for page in 0..n {
                for (index, a) in mu.annots(id, page).unwrap_or_default().into_iter().enumerate() {
                    // Links and pop-up windows of notes are not annotations of the user
                    if a.kind == 1 || a.kind == 16 {
                        continue;
                    }
                    out.push(json!({ "page": page, "index": index, "type": a.kind, "r": a.rect, "contents": a.contents }));
                }
            }
            out
        });
        QString::from(&serde_json::to_string(&list).unwrap())
    }

    pub fn annots_on(&self, page: i32) -> QString {
        if !self.opened || !self.pdf || self.locked {
            return QString::from("[]");
        }
        let id = self.doc_id as u32;
        let list = engine::call(move |mu| mu.annots(id, page).unwrap_or_default());
        let hex = |c: [f32; 3]| {
            format!(
                "#{:02x}{:02x}{:02x}",
                (c[0] * 255.0).round() as u8,
                (c[1] * 255.0).round() as u8,
                (c[2] * 255.0).round() as u8
            )
        };
        let v: Vec<_> = list
            .iter()
            .enumerate()
            .map(|(i, a)| {
                json!({ "index": i, "type": a.kind, "r": a.rect, "contents": a.contents, "font": a.font, "size": a.size, "color": hex(a.rgb), "align": a.align })
            })
            .collect();
        QString::from(&serde_json::to_string(&v).unwrap())
    }

    pub fn reopen_text(mut self: Pin<&mut Self>, page: i32, index: i32) -> bool {
        if !self.editable {
            return false;
        }
        let id = self.doc_id as u32;
        let r = engine::call(move |mu| -> Result<_, String> {
            let annot = mu.annots(id, page)?.get(index as usize).cloned().ok_or_else(|| "no such annotation".to_string())?;
            mu.edit(id, "Edit text", |mu| mu.delete_annot(id, page, index))?;
            Ok((annot, mu.journal_pos(id)))
        });
        self.as_mut().edited();
        self.as_mut().rust_mut().annot_rev += 1;
        self.as_mut().changed();
        match r {
            Ok((annot, pos)) => {
                self.as_mut().rust_mut().reopened = Some(Reopened { page, index, pos, annot });
                true
            }
            Err(e) => {
                log::warn!("text block {index} of page {page}: {e}");
                false
            }
        }
    }

    pub fn forget_reopen(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().reopened = None;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn place_text(
        mut self: Pin<&mut Self>,
        page: i32,
        points: &QString,
        color: &QString,
        text: &QString,
        size: f64,
        font: &QString,
        align: i32,
    ) -> bool {
        let reopened = self.as_mut().rust_mut().reopened.take();
        let id = self.doc_id as u32;
        let still = reopened.filter(|r| r.page == page && engine::call(move |mu| mu.journal_pos(id)) == r.pos);
        let Some(r) = still else {
            return text.to_string().trim().is_empty() || self.annotate(page, 7, points, color, 0.0, text, size, font, align);
        };
        // The block taken off when it was opened comes back by Undo, then the change is one step: the old block out, the new in
        let pts: Vec<f32> =
            serde_json::from_str::<Vec<f64>>(&points.to_string()).unwrap_or_default().into_iter().map(|v| v as f32).collect();
        let rgb = rgb_of(&color.to_string());
        let (text, font) = (text.to_string(), font.to_string());
        let font = if ["Helv", "TiRo", "Cour"].contains(&font.as_str()) { font } else { "Helv".to_string() };
        let a = &r.annot;
        let near = |x: f32, y: f32| (x - y).abs() < 0.5;
        let unchanged = text == a.contents
            && font == a.font
            && near(size as f32, a.size)
            && rgb.iter().zip(a.rgb).all(|(x, y)| (x - y).abs() < 0.01)
            && align == a.align
            && pts.len() >= 2
            && near(pts[0], a.rect[0])
            && near(pts[1], a.rect[1]);
        let index = r.index;
        let result = engine::call(move |mu| -> Result<(), String> {
            mu.undo(id, false)?;
            if unchanged {
                return Ok(());
            }
            mu.edit(id, "Edit text", |mu| {
                mu.delete_annot(id, page, index)?;
                if !text.trim().is_empty() && pts.len() >= 4 {
                    mu.add_annot(id, page, 7, &pts, rgb, 1.0, 0.0, &text, size as f32, &font, align)?;
                }
                Ok(())
            })
        });
        self.as_mut().edited();
        self.as_mut().rust_mut().annot_rev += 1;
        self.as_mut().changed();
        if let Err(e) = &result {
            log::warn!("text block {index} of page {page}: {e}");
        }
        result.is_ok()
    }

    pub fn delete_annotation(mut self: Pin<&mut Self>, page: i32, index: i32) -> bool {
        let r = self.as_mut().page_op("Delete annotation", move |mu, id| mu.delete_annot(id, page, index));
        self.as_mut().rust_mut().annot_rev += 1;
        self.as_mut().changed();
        r.is_ok()
    }

    /// Redacts each (page, boxes) at once (see `Mu::redact`); the answer for the window
    fn redact_pages(mut self: Pin<&mut Self>, jobs: Vec<(i32, Vec<[f32; 4]>)>) -> QString {
        if !self.editable {
            return QString::from(&json!({ "ok": false, "error": i18n::tr("Only a PDF can be redacted") }).to_string());
        }
        let id = self.doc_id as u32;
        let r = engine::call(move |mu| -> Result<(usize, usize), String> {
            let (mut done, mut pictures) = (0, 0);
            for (page, rects) in &jobs {
                match mu.redact(id, *page, rects)? {
                    Some(true) => {
                        done += 1;
                        pictures += 1;
                    }
                    Some(false) => done += 1,
                    None => {}
                }
            }
            Ok((done, pictures))
        });
        self.as_mut().edited();
        self.as_mut().rust_mut().annot_rev += 1;
        self.as_mut().changed();
        QString::from(
            &match r {
                Ok((done, pictures)) => json!({ "ok": done > 0, "pages": done, "pictures": pictures, "error": "" }),
                Err(e) => json!({ "ok": false, "pages": 0, "pictures": 0, "error": e }),
            }
            .to_string(),
        )
    }

    pub fn redact(self: Pin<&mut Self>, page: i32, points: &QString) -> QString {
        let v: Vec<f32> =
            serde_json::from_str::<Vec<f64>>(&points.to_string()).unwrap_or_default().into_iter().map(|x| x as f32).collect();
        // Two corners each, in any order
        let rects: Vec<[f32; 4]> = v
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| [c[0].min(c[2]), c[1].min(c[3]), c[0].max(c[2]), c[1].max(c[3])])
            .filter(|r| r[2] - r[0] > 1.0 && r[3] - r[1] > 1.0)
            .collect();
        if rects.is_empty() {
            return QString::from(&json!({ "ok": false, "pages": 0, "pictures": 0, "error": "" }).to_string());
        }
        self.redact_pages(vec![(page, rects)])
    }

    pub fn redact_selection(mut self: Pin<&mut Self>) -> QString {
        let jobs: Vec<(i32, Vec<[f32; 4]>)> = self.selection.iter().map(|(p, boxes)| (*p, boxes.clone())).collect();
        let r = self.as_mut().redact_pages(jobs);
        self.as_mut().clear_selection();
        r
    }

    pub fn apply_redactions(mut self: Pin<&mut Self>) -> i32 {
        let n = self.page_count;
        let pages: Vec<i32> = (0..n)
            .filter(|p| {
                let (id, p) = (self.doc_id as u32, *p);
                engine::call(move |mu| mu.annots(id, p).unwrap_or_default().iter().any(|a| a.kind == 12))
            })
            .collect();
        if pages.is_empty() {
            return 0;
        }
        let r: serde_json::Value =
            serde_json::from_str(&self.as_mut().redact_pages(pages.into_iter().map(|p| (p, Vec::new())).collect()).to_string())
                .unwrap_or_default();
        r["pages"].as_i64().unwrap_or(0) as i32
    }

    pub fn fields_on(&self, page: i32) -> QString {
        if !self.opened || !self.pdf || self.locked {
            return QString::from("[]");
        }
        let id = self.doc_id as u32;
        let list = engine::call(move |mu| mu.widgets(id, page).unwrap_or_default());
        let v: Vec<_> = list
            .iter()
            .enumerate()
            .map(|(i, w)| json!({ "index": i, "kind": w.kind, "r": w.rect, "name": w.name, "value": w.value, "options": w.options }))
            .collect();
        QString::from(&serde_json::to_string(&v).unwrap())
    }

    pub fn set_field(self: Pin<&mut Self>, page: i32, index: i32, value: &QString, toggle: bool) -> bool {
        let value = value.to_string();
        self.page_op("Fill in", move |mu, id| mu.set_widget(id, page, index, if toggle { None } else { Some(&value) })).is_ok()
    }

    // Shows the copy of a picture after `at` operations (0: the original)
    fn image_step(mut self: Pin<&mut Self>, at: usize) {
        let mut me = self.as_mut().rust_mut();
        me.img_at = at;
        me.display = if at == 0 { me.path.clone() } else { QString::from(&me.img_steps[at - 1].display().to_string()) };
        me.dirty = at > 0;
        me.can_undo = at > 0;
        me.can_redo = at < me.img_steps.len();
        me.revision = me.revision.wrapping_add(1);
        self.as_mut().changed();
    }

    pub fn image_op(mut self: Pin<&mut Self>, op: &QString) -> QString {
        let Some(op) = crate::imageops::Op::parse(&op.to_string()) else { return QString::from("unknown operation") };
        let src = PathBuf::from(self.display.to_string());
        let result = crate::imageops::load(&src).and_then(|img| crate::imageops::apply(img, &op)).and_then(|img| {
            let dest = files::temp_file(&app_state_dir().join("work"), "png");
            crate::imageops::save(&img, &dest).map(|()| dest)
        });
        match result {
            Ok(dest) => {
                let at = self.img_at;
                {
                    let mut me = self.as_mut().rust_mut();
                    // A new operation drops the ones undone
                    for f in me.img_steps.drain(at..) {
                        let _ = std::fs::remove_file(f);
                    }
                    me.img_steps.push(dest);
                }
                self.as_mut().image_step(at + 1);
                QString::default()
            }
            Err(e) => QString::from(&e),
        }
    }

    pub fn save_image(mut self: Pin<&mut Self>, composed: &QString, dest: &QString) -> QString {
        let composed = composed.to_string();
        let source = if composed.is_empty() { PathBuf::from(self.display.to_string()) } else { PathBuf::from(&composed) };
        let original = PathBuf::from(self.path.to_string());
        let dest = dest.to_string();
        let over = dest.is_empty() || Path::new(&dest) == original;
        let target = if over { original.clone() } else { PathBuf::from(&dest) };
        let exists = target.exists();
        let write_to = if exists { crate::save::sibling_temp(&target) } else { target.clone() };
        let pdf = target.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
        let written = if pdf {
            let (s, w) = (source.display().to_string(), write_to.display().to_string());
            let tmp = u32::MAX - 2 - self.doc_id as u32;
            engine::call(move |mu| {
                mu.open(tmp, &s)?;
                let r = mu.write_pdf(tmp, &w);
                mu.close(tmp);
                r
            })
        } else {
            crate::imageops::load(&source).and_then(|img| crate::imageops::save(&img, &write_to))
        };
        let r = written.and_then(|()| {
            if over {
                self.as_mut().rust_mut().own_write = Some(Instant::now());
            }
            if exists {
                crate::save::swap_in(&target, &write_to, &app_state_dir().join("originals"))
            } else {
                crate::save::made(&target);
                Ok(None)
            }
        });
        if exists {
            let _ = std::fs::remove_file(&write_to);
        }
        match r {
            Ok(tx) => {
                if over {
                    {
                        let mut me = self.as_mut().rust_mut();
                        me.reversible = tx.is_some();
                        me.saved_tx = tx;
                    }
                    self.as_mut().load();
                    self.as_mut().changed();
                }
                QString::default()
            }
            Err(e) => QString::from(&e),
        }
    }

    pub fn page_text(&self, from: i32, to: i32) -> QString {
        match self.kind.to_string().as_str() {
            "paged" if self.opened && !self.locked => {
                let mut out = String::new();
                for page in from.max(0)..=to.min(self.page_count - 1) {
                    let chars = chars_of(self.doc_id, page, self.revision);
                    out.push_str(&doc::text(&chars, 0, chars.len()));
                    out.push('\n');
                }
                QString::from(&out)
            }
            "text" | "markdown" | "code" | "table" => {
                QString::from(&std::fs::read_to_string(self.path.to_string()).unwrap_or_default())
            }
            _ => QString::default(),
        }
    }
}

/// "#rrggbb" as three components 0..1 (sand when it cannot be read)
#[allow(clippy::many_single_char_names)] // colour components
fn rgb_of(c: &str) -> [f32; 3] {
    let h = c.trim_start_matches('#');
    let n = |i: usize| h.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok()).map(|v| f32::from(v) / 255.0);
    match (n(0), n(2), n(4)) {
        (Some(r), Some(g), Some(b)) if h.len() == 6 => [r, g, b],
        _ => [0.82, 0.75, 0.57],
    }
}

/// Page numbers from a JSON list ("[0, 3]"), the invalid ones left out
fn page_list(json: &QString) -> Vec<i32> {
    serde_json::from_str::<Vec<i64>>(&json.to_string())
        .unwrap_or_default()
        .into_iter()
        .filter(|p| *p >= 0)
        .map(|p| p as i32)
        .collect()
}

/// The order of the pages after moving page `from` before the page now at `to` (`n`: after the last)
fn moved_order(n: i32, from: i32, to: i32) -> Vec<i32> {
    let mut order: Vec<i32> = (0..n).collect();
    let page = order.remove(from as usize);
    let at = if to > from { to - 1 } else { to };
    order.insert(at as usize, page);
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_a_page() {
        assert_eq!(moved_order(4, 0, 4), vec![1, 2, 3, 0]);
        assert_eq!(moved_order(4, 3, 0), vec![3, 0, 1, 2]);
        assert_eq!(moved_order(4, 1, 3), vec![0, 2, 1, 3]);
    }
}

// ---- Pages ------------------------------------------------------------------------------------------------------------

/// Pixels of a page: the whole page at `scale` (clip None), or a part of it (clip in pixels of the whole page)
pub struct Frame {
    w: i32,
    h: i32,
    data: Vec<u8>,
    clip: Option<(i32, i32, i32, i32)>,
    scale: f32,
}

// Rendered pages, by (document, page, revision, scale in thousandths, clip): what scrolling back shows at once
type FrameKey = (i32, i32, i32, i32, Option<(i32, i32, i32, i32)>);

struct FrameCache {
    frames: HashMap<FrameKey, (Arc<Frame>, u64)>,
    bytes: usize,
    tick: u64,
}

const CACHE_BYTES: usize = 96 << 20;

fn frame_cache() -> &'static Mutex<FrameCache> {
    static C: OnceLock<Mutex<FrameCache>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(FrameCache { frames: HashMap::new(), bytes: 0, tick: 0 }))
}

fn cached_frame(key: &FrameKey) -> Option<Arc<Frame>> {
    let mut c = frame_cache().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    c.tick += 1;
    let tick = c.tick;
    c.frames.get_mut(key).map(|(f, t)| {
        *t = tick;
        // A handle on the cached pixels, not a copy
        Arc::clone(f)
    })
}

fn store_frame(key: FrameKey, frame: Arc<Frame>) {
    let mut c = frame_cache().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    c.tick += 1;
    let tick = c.tick;
    c.bytes += frame.data.len();
    if let Some((old, _)) = c.frames.insert(key, (frame, tick)) {
        c.bytes -= old.data.len();
    }
    // The least recently drawn go first
    while c.bytes > CACHE_BYTES && c.frames.len() > 1 {
        let Some(oldest) = c.frames.iter().min_by_key(|(_, (_, t))| *t).map(|(k, _)| *k) else { break };
        if let Some((f, _)) = c.frames.remove(&oldest) {
            c.bytes -= f.data.len();
        }
    }
}

// A whole page up to this many pixels; beyond (a big zoom), a smaller whole page under a sharp tile of what is visible
const FULL_PIXELS: f64 = 4.0e6;
const BACKDROP_PIXELS: f64 = 1.0e6;
const TILE: i32 = 256;

#[derive(Clone, Copy, PartialEq, Default)]
struct Want {
    doc: i32,
    page: i32,
    zoom: f64,
    dpr: f64,
    revision: i32,
    view: (f64, f64, f64, f64),
    thumbnail: bool,
}

#[derive(Default)]
pub struct PageViewRust {
    render_ms: f64,
    want: Want,
    // Size of the item when `want` was scheduled: a new size asks again
    sized: (f64, f64),
    base: Option<Arc<Frame>>,
    tile: Option<Arc<Frame>>,
    token: Arc<AtomicU64>,
}

// The QImage only borrows the pixels of the frame for the time of one paint
extern "C" fn keep_pixels(_: *mut c_void) {}

fn scale_key(s: f64) -> i32 {
    (s * 1000.0).round() as i32
}

impl cxx_qt::Initialize for qobject::PageView {
    fn initialize(self: Pin<&mut Self>) {}
}

impl qobject::PageView {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        mut self: Pin<&mut Self>,
        doc: i32,
        page: i32,
        zoom: f64,
        dpr: f64,
        revision: i32,
        vx: f64,
        vy: f64,
        vw: f64,
        vh: f64,
        thumbnail: bool,
    ) {
        let want = Want { doc, page, zoom, dpr: if dpr > 0.0 { dpr } else { 1.0 }, revision, view: (vx, vy, vw, vh), thumbnail };
        let size = self.size();
        let sized = (size.width(), size.height());
        // Exact comparisons on purpose: the same numbers from QML mean nothing changed
        #[allow(clippy::float_cmp)]
        let unchanged = want == self.want && sized == self.sized;
        if unchanged || doc <= 0 || page < 0 || zoom <= 0.0 {
            return;
        }
        #[allow(clippy::float_cmp)]
        let moved_only = want.doc == self.want.doc
            && want.page == self.want.page
            && want.revision == self.want.revision
            && want.zoom == self.want.zoom
            && want.dpr == self.want.dpr;
        if !moved_only && (want.doc != self.want.doc || want.page != self.want.page || want.revision != self.want.revision) {
            // Another page: nothing of the old one may show (a changed zoom keeps the old frame, stretched, until the sharp one)
            let mut me = self.as_mut().rust_mut();
            me.base = None;
            me.tile = None;
        }
        self.as_mut().rust_mut().want = want;
        self.as_mut().rust_mut().sized = sized;
        self.as_mut().schedule();
    }

    pub fn forget(mut self: Pin<&mut Self>) {
        self.token.fetch_add(1, Ordering::Relaxed);
        let mut me = self.as_mut().rust_mut();
        me.want = Want::default();
        me.sized = (0.0, 0.0);
        me.base = None;
        me.tile = None;
    }

    fn schedule(mut self: Pin<&mut Self>) {
        let want = self.want;
        let size = self.size();
        let (iw, ih) = (size.width(), size.height());
        if iw <= 0.0 || ih <= 0.0 {
            return;
        }
        // Device pixels per point, and the size of the whole page at that scale
        let s = want.zoom * want.dpr;
        let (pw, ph) = (iw * want.dpr, ih * want.dpr);
        let full = pw * ph;
        let token = self.token.fetch_add(1, Ordering::Relaxed) + 1;
        let priority = if want.thumbnail { Priority::Later } else { Priority::Urgent };
        if full <= FULL_PIXELS {
            self.as_mut().rust_mut().tile = None;
            self.as_mut().request(s, None, priority, token, true);
            return;
        }
        // A big zoom: a backdrop of the whole page, smaller, then a sharp tile around what is visible
        let backdrop = s * (BACKDROP_PIXELS / full).sqrt();
        self.as_mut().request(backdrop, None, priority, token, true);
        let (vx, vy, vw, vh) = want.view;
        let (vx, vy, vw, vh) = if vw > 0.0 && vh > 0.0 { (vx, vy, vw, vh) } else { (0.0, 0.0, iw.min(1600.0), ih.min(1600.0)) };
        // Half a view of margin around it, on a grid of tiles so that a small scroll keeps the same tile
        let x0 = (((vx - vw / 2.0).max(0.0) * want.dpr) as i32 / TILE) * TILE;
        let y0 = (((vy - vh / 2.0).max(0.0) * want.dpr) as i32 / TILE) * TILE;
        let x1 = ((((vx + vw * 1.5) * want.dpr).min(pw) as i32 + TILE - 1) / TILE) * TILE;
        let y1 = ((((vy + vh * 1.5) * want.dpr).min(ph) as i32 + TILE - 1) / TILE) * TILE;
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let clip = (x0, y0, x1 - x0, y1 - y0);
        if self.tile.as_ref().is_some_and(|t| t.clip == Some(clip) && scale_key(f64::from(t.scale)) == scale_key(s)) {
            return;
        }
        self.as_mut().request(s, Some(clip), priority, token, false);
    }

    fn request(
        mut self: Pin<&mut Self>,
        scale: f64,
        clip: Option<(i32, i32, i32, i32)>,
        priority: Priority,
        token: u64,
        base: bool,
    ) {
        let w = self.want;
        let key: FrameKey = (w.doc, w.page, w.revision, scale_key(scale), clip);
        if let Some(f) = cached_frame(&key) {
            let mut me = self.as_mut().rust_mut();
            if base {
                me.base = Some(f);
            } else {
                me.tile = Some(f);
            }
            self.as_mut().update();
            return;
        }
        let qt = self.qt_thread();
        // Shared with the render job, skipped when a newer request bumps it
        let current = Arc::clone(&self.token);
        engine::spawn(priority, move |mu| {
            // A request that a newer one replaced (scrolled past, zoomed again) is skipped
            if current.load(Ordering::Relaxed) != token {
                return;
            }
            let started = Instant::now();
            let Ok(px) = mu.render(w.doc as u32, w.page, scale as f32, clip) else { return };
            let ms = started.elapsed().as_secs_f64() * 1000.0;
            let frame = Arc::new(Frame { w: px.w, h: px.h, data: px.data, clip, scale: scale as f32 });
            // One handle for the cache, one for the item
            store_frame(key, Arc::clone(&frame));
            let _ = qt.queue(move |mut v| {
                if v.want.doc != w.doc || v.want.page != w.page || v.want.revision != w.revision {
                    return;
                }
                {
                    let mut me = v.as_mut().rust_mut();
                    me.render_ms = ms;
                    if base { me.base = Some(frame) } else { me.tile = Some(frame) }
                }
                v.as_mut().rendered();
                v.as_mut().update();
            });
        });
    }

    /// # Safety
    /// Qt calls it with a painter that is active for the whole call.
    pub unsafe fn paint(self: Pin<&mut Self>, painter: *mut qobject::QPainter) {
        let Some(painter) = (unsafe { painter.as_mut() }) else { return };
        let mut painter = unsafe { Pin::new_unchecked(painter) };
        let size = self.size();
        let (iw, ih) = (size.width().round() as i32, size.height().round() as i32);
        painter.as_mut().set_render_hint(QPainterRenderHint::SmoothPixmapTransform, true);
        let dpr = self.want.dpr;
        for frame in [self.base.as_ref(), self.tile.as_ref()].into_iter().flatten() {
            if frame.w <= 0 || frame.h <= 0 || frame.data.len() < (frame.w * frame.h * 4) as usize {
                continue;
            }
            let target = match frame.clip {
                None => QRect::new(0, 0, iw, ih),
                Some((x, y, _, _)) => {
                    // The tile was drawn at the current scale: its pixels map back to item pixels by the pixel ratio
                    let k = (self.want.zoom * dpr) / f64::from(frame.scale);
                    let f = |v: f64| (v / dpr / k).round() as i32;
                    QRect::new(f(f64::from(x)), f(f64::from(y)), f(f64::from(frame.w)), f(f64::from(frame.h)))
                }
            };
            // SAFETY: the pixels outlive `image`, dropped at the end of this iteration, and are tightly packed RGBA8
            let image = unsafe {
                QImage::from_raw_parts(
                    frame.data.as_ptr(),
                    frame.w,
                    frame.h,
                    QImageFormat::Format_RGBA8888_Premultiplied,
                    keep_pixels,
                    std::ptr::null_mut(),
                )
            };
            painter.as_mut().draw_image(&target, &image);
        }
    }
}
