# Changelog

## 1.11.1

- Menus: one taller than the window scrolls, a submenu without room beside its menu takes its place with a row to go back,
  and the arrow keys skip separators and unavailable entries in submenus too (fili-ui kit v0.46.0).

## 1.11.0

- Themes may bring ornaments ([decor] of the theme file, see the noel theme): snow, a frame and figures around the window, in the sidebar, on dialogs and buttons. A window that is already open takes them, and gives them back, when the theme changes. Nothing changes under a theme without them (fili-ui kit v0.43.1).
- Menus open at the pointer when the theme insets the content of the window.

## 1.10.0

- Export as PDF and Print work for every kind of file Épreuve opens: a picture MuPDF does not read (WebP, ICO, a RAW
  photo, AVIF / HEIC / JPEG XL when Qt has their plugin) is decoded first instead of failing.
- A command that cannot run says why (no document, a locked PDF, a format it does not apply to, with what to use
  instead), and the menu of the bar greys out the commands that are impossible now (`disabled` in the context).
- `ctl action export-pdf FILE` writes the current tab as a PDF without the file chooser (never over an existing file).

## 1.9.2

- Fixed: Escape did not close the About card and the other dialogs, because the window has a shortcut on Escape.
- fili-ui kit 0.35.1.

## 1.9.1

- Fixed: the context menu of a document, the zoom menu and the context menu of a page thumbnail never opened.

## 1.9.0

- Share: the share sheet offers the applications that receive files (Facteur, Conversations) next to Bluetooth and
  LocalSend.

## 1.8.0

- Print: several files make one job (fili-preview print FILE...)

## 1.7.0

- A Minimize button in the header (fili-ui 0.24.0): the window is put aside in the taskbar and comes back to its place (`fili-window`).

## 1.6.0

- Print panel (*File > Print…*, Ctrl+P): printer with its state, copies, pages (all or a list like `1-3, 5`), paper,
  orientation, two-sided and colour when the printer offers them, a preview of the real pages, and *Save as PDF…*.
  The last choices are kept per application.
- `fili-preview print [--title TITLE] [--app APP_ID] [--remove] FILE` and `ctl print JSON` open the panel for any PDF,
  HTML page, picture or text file: other applications print through it (HTML is laid out on the chosen paper by MuPDF).

## 1.5.0

- *Print* and *Export as PDF* work for every document: text, Markdown (tables, local pictures), highlighted code, CSV / TSV
  (landscape past six columns) and font specimens, laid out dark on white on A4 pages by MuPDF.
- A marked-up picture is printed and exported as PDF with its marks.

## 1.4.1

- Theme: fili-ui 0.20.0 (the theme's colours by name, secondary and info roles).

## 1.4.0

- Named themes (`fili-theme use`, Settings > Appearance) now apply to Épreuve: the theme is read by the shared reader of the fili-ui kit.
- fili-ui kit v0.18.0.

## 1.3.0

- Block selection: hold Ctrl and drag to select only the text inside a rectangle, line by line (a column of a table, of a
  page set in columns). On a page of a document and in text, Markdown, code and CSV files; Copy, Highlight, Underline,
  Strike Out and Redact work on the block. fili-ui kit v0.12.0 (`FiliBlockSelect`).

## 1.2.0

- fili-ui kit v0.9.1 (night ink look): the current page and the current file of the folder strip are marked in the text colour on the neutral selection, not the accent; lighter dividers.

## 1.1.1

- CSV files with any separator: *View > Separator* (also in the context menu of a table) reads the file again with a comma,
  semicolon, tab, pipe, colon or space (a run of spaces is one separator), or *Automatic*, which says what it found; the file
  is not changed and the choice is kept when the file changes on disk. `ctl action separator-NAME` does the same.
- The guess knows the colon, takes the semicolon over the comma when both fit (decimal commas), and follows the `sep=X`
  first line spreadsheets write, which is no longer shown as a row.
- *Export Picture…* works: the picture is written with its marks in the format of the chosen name (PNG, JPEG, WebP, TIFF,
  PDF); it went to the PDF save and failed.

## 1.1.0

- The text of a picture can be selected in place (like Live Text): the first drag on the picture, or Select All, has tesseract
  read its words once (cached per file); then a drag over the words selects them (a double click: the line), Ctrl+C copies them
  with their line breaks, and the assistant gets them as the selection. A drag elsewhere still pans; nothing is read unless
  asked.
- *Recognise Text…* (File menu): a scanned PDF or a photo of a page becomes a searchable copy. Each page without text is
  rendered at 300 dpi and read by tesseract (optional package `tesseract-ocr` and its languages, run only when asked, on a
  thread, page by page with a progress bar, stopped by closing the dialog); pages that already have text are kept as they are.
  The languages come from the locale (French and English here) and can be changed. `ctl action ocr LANGUAGES` starts it.
- *Light Table* (View menu, F7): the pictures of a folder in a grid, sorted from the keyboard: P keeps, X rejects, U clears,
  Space shows the picture big, Return opens it; filters for kept, rejected and not sorted yet. The marks stay per folder; *Move
  Rejected to Trash…* sends the rejected ones to the Trash in one fili-tx transaction (`fili-tx undo` brings them back).
- RAW photos (DNG, CR2, CR3, NEF, ARW, ORF, RW2, RAF, PEF...) shown by the biggest JPEG preview they carry, without libraw;
  read only.
- CSV and TSV files as a table: the separator guessed (comma, semicolon, tab, bar), quoted cells with separators and line
  breaks, the header row found, numbers to the right; a click on a column title sorts by it, rows are picked with the mouse
  (Ctrl, Shift) and copied as tab-separated text, Find goes from row to row. The first 20,000 rows are shown.
- Font files (TTF, OTF, TTC) as a specimen: the family and style, a sentence of yours at six sizes, the alphabet, figures and
  signs, and what the file says (version, designer, copyright, licence, glyph count; crate `ttf-parser`).
- *Compare With…* (File menu): two versions of a PDF or a picture, the current tab against another tab or a file (the
  older file is the old version). *Changes*: the line diff of the texts, GitHub's way: groups of changed lines under their
  page with three lines of context, each old line (red) right above the new one (green), the words that changed marked
  stronger, line numbers of both versions; a click shows the page side by side. *Side by side*: a page of each at the same
  scale. Diff and rendering off the interface thread (crate `similar`). `ctl action compare FILE` and `ctl compare MODE
  [PAGE]` drive it.
- Redaction at once: a box drawn with the Redact tool, or the selected words (the Redact tool chosen with words selected, or
  Redact in their context menu), are removed from the document right away, one step of Undo; no separate Apply step any more
  (*Apply Redactions* stays for redaction boxes made by another program). Each redaction is checked: the text under the box
  gone, the text around it still there and in place. MuPDF 1.28 misplaces the text of pages drawn with a leading and `T*`
  (ReportLab and other generators) when it rewrites them, which made the whole page look empty: such a page is redacted as a
  picture instead (rendered at 300 dpi, the box burned into its pixels), and the footer says its text can no longer be
  selected.
- Blur, Pixelate and Crop on a picture show the area while it is dragged, on any picture: a dark line under a white dashed
  one, the area lightened (blur, pixelate) or everything outside it darkened (crop). It was a thin white dashed line, unseen on
  light pictures.
- The work folders of windows that stopped (Reduce File Size, Recognise Text, Compare) are removed at the next start.
- *Reduce File Size…* (File menu): a copy of a PDF or picture under a size in MB, computed away from the window and its size
  shown before saving. PDF: lossless clean-up first, then pictures down a ladder of dots per inch and JPEG quality, fonts subset
  (MuPDF's image rewriter); picture: JPEG at a falling quality, then smaller (PNG kept for a picture with transparency).
  `fili-preview --reduce MB FILE [DEST]` does the same without a window. A slider notched at the usual limits (1, 2, 5, 10, 25, 50, 100 MB, those under the file)
  fills the field, letting it go computes.
- Long documents: a thumbnail of the sidebar exists only near the visible part (an empty box of the right height
  elsewhere), and one that leaves the view drops its queued render. A PDF of 1,520 pages used a core for over 15 s on opening
  (every thumbnail rendered, as all were "visible" before the column laid them out) and 520 MB; now under 1 s and 170 MB.
  Page sizes of a PDF are read from its page tree without loading the pages.
- A text selection dragged to the top or bottom edge keeps growing while the view scrolls, the mouse held still (it only
  grew when the mouse moved). `ctl mark {\"tool\": \"select-edge\", ...}` drives it in tests.
- A text block opened again and changed is one step of Undo (it was two: its removal, then the new block); opened and laid
  down unchanged, it leaves no step at all.
- Dialogs are drawn inside the window's frame, so `ctl grab` shows them (tests).

## 1.0.1

- Package: no dependency on `cups-client`, which Void does not have; printing uses `lp` of the optional `cups` package (without
  it Épreuve says that printing needs CUPS).
- Package: libjpeg is the only library of the system MuPDF needs at run time (OpenJPEG and jbig2dec are in its static library):
  the declared dependencies on them, one of them impossible to meet, are gone.

## 1.0.0

The first version of Épreuve, the document and image viewer of Filigrane.

- Reads PDF, EPUB, CBZ, XPS and FB2 (MuPDF, pages rendered on a worker thread, sharp tiles at big zooms), pictures (Qt's image
  plugins, animated GIF and WebP), plain text, Markdown (rendered) and source code (highlighted). One window, one tab per file;
  a second `fili-preview FILE` hands the file to it.
- Reading: thumbnails, contents, bookmarks, continuous / two pages / single page, fit width, fit page, actual size, Ctrl+wheel
  and pinch zoom around the pointer, search with every place highlighted (case and accents ignored), text selection and copy
  (columns and close lines picked right), links, slideshow, printing, export as PDF.
- Live reload of a file rewritten on disk, page and zoom kept; the Inspector with what the file reveals (GPS position, author,
  serial number, software) and Export without Metadata.
- Page operations: rotate, delete, reorder by dragging thumbnails, insert from a file, merge by dropping a thumbnail on another
  tab, extract; Undo / Redo; Save through one fili-tx transaction (fili-tx undo gives the original back), Save As, Revert.
- Markup of a PDF written into the file: highlight, underline, strike out, pen, shapes, arrows, notes, signature, redaction,
  form filling, and text typed in place like Preview (Helvetica, Times, Courier; size; left, centre, right; a block opens
  again with a click). Markup of a picture: arrows, shapes, text in any font, numbered steps, blur, pixelate, crop, turn,
  flip, resize, saved or exported composed at full size.
- Screenshots: `fili-preview --shot` (niri's tool, then the picture to mark up; Ctrl+C copies it back, Ctrl+S saves it in the
  screenshot folder), `--clipboard`.
- The Markup bar follows the width of the window (colours and widths fold, the rest goes to a ⋯ menu).
- The menu of the fili-bar, `fili-preview ctl` (open, page, zoom, search, text, state, actions…), the brief of Lia and the
  context of Mod+Y.
