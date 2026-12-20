# Épreuve (fili-preview)

<p align="center"><img src="docs/screenshot.png" alt="Épreuve: a PDF with its page thumbnails" width="820"></p>

The document and image viewer of [Filigrane](https://github.com/filigrane-os/filigrane): PDF, EPUB, comics (CBZ), XPS, FB2,
pictures (PNG, JPEG, animated GIF and WebP, TIFF, AVIF, HEIC, JPEG XL, SVG…), plain text, Markdown (rendered) and source code
(highlighted). An *épreuve* is a printer's proof: the copy you check and mark up before the final print.

- Pages drawn by [MuPDF](https://mupdf.com) on a worker thread, a Qt Quick window (Rust, cxx-qt) with the anatomy of every
  Filigrane application (kit [`fili-ui`](https://github.com/filigrane-os/fili-ui)): header, sidebar (page thumbnails, contents,
  bookmarks; for a picture, the other pictures of its folder), one tab per file, footer, Inspector.
- Continuous, two-page or single-page reading; fit width, fit page, actual size, Ctrl+wheel and pinch zoom around the pointer;
  big zooms draw only the visible tile sharp.
- Search with every place found highlighted (case and accents ignored), text selection and copy, links, outline, bookmarks,
  slideshow (F5), a print panel (printer, copies, pages, paper, two-sided, colour; also for other applications: `fili-preview print FILE`) and export as PDF of every file it shows (text, code and tables laid out on A4).
- **Live reload**: a file rewritten on disk (a LaTeX build, a scan, a script) reloads in place, page and zoom kept.
- **Inspector** (Ctrl+I): what a file says about whoever made it (GPS position of a photo, author, camera serial number,
  software), and *Export without Metadata*.
- **Text of pictures**: the words of a photo or a screenshot selected and copied in place (tesseract, read at the first drag).
- **Recognise Text…**: a scan or a photo of a page becomes a searchable PDF (tesseract, optional: `tesseract-ocr` and
  `tesseract-ocr-fra`, run only when asked).
- **Light Table** (F7): the photos of a folder in a grid, kept or rejected from the keyboard, the rejected ones to the Trash
  in one `fili-tx` transaction; RAW photos shown by the preview they carry.
- **Tables and fonts**: a CSV or TSV file as a sortable table, a font file (TTF, OTF, TTC) as a specimen with its licence.
- **Compare With…** (File menu): two versions of a PDF or a picture: the line diff of their texts as GitHub shows it
  (changed words marked), or both pages side by side.
- **Reduce File Size** (File menu): a copy of a PDF or picture under the size you give (the limit of a mail, of a form), its
  size shown before anything is written. A PDF loses unused objects first, then its pictures go to fewer dots per inch and
  JPEG, its fonts are subset; a picture becomes a lighter JPEG, then smaller. Without a window:
  `fili-preview --reduce MB FILE [DEST]`.
- **Markup**: highlight, underline, strike out, pen, shapes, arrows, text, notes, signature, redaction and form filling, written
  into the PDF (any reader shows them); on a picture arrows, shapes, text, numbered steps, blur, pixelate, crop, turn, flip,
  resize. Page operations: rotate, delete, reorder by dragging thumbnails, insert, extract, merge by dropping a thumbnail on
  another tab. Undo / Redo; saving goes through one `fili-tx` transaction (`fili-tx undo` gives the original back).
- **Screenshots**: `fili-preview --shot` runs niri's screenshot tool and opens the picture with the Markup bar (Ctrl+C copies
  it back marked up, Ctrl+S saves it in the screenshot folder); `--clipboard` opens the picture already on the clipboard.
- **Share** the document (Facteur, Conversations, Bluetooth, LocalSend); **Show in Casier**; **New from Clipboard**.
- **Export**: as PDF, as another picture format, without metadata. A password-protected PDF is unlocked in the window; a
  redaction is applied at once and checked; RAW photos are read only; the separator of a CSV can be chosen; Ctrl+drag selects
  a block of text.
- **Printing for the whole desktop**: `fili-preview print [--title T] [--app ID] [--remove] FILE...` shows the print panel,
  several files being one job; Casier, Facteur and Agenda print through it.
- One window: `fili-preview FILE` hands the file to the window already open.
- Commands for the bar menu, scripts and the assistant: `fili-preview ctl [--pid PID] open FILE | page N | zoom VALUE |
  search TEXT | text [FROM [TO]] | state | actions | action NAME | grab FILE`.
- Settings (optional): `~/.config/filigrane/fili-preview.toml` (Settings… writes a commented one).

## On the Filigrane desktop

- The whole menu of the window, shortcuts included, in the global menu of the fili-bar.
- **`ctl`**: `fili-preview ctl …` drives the open window with named commands, listed in `shell/ctl/` (`fili-api show fili-preview`) and
  checked against the code by the CI. Scripts and the assistant call a command by its name instead of reading screenshots or
  simulating keystrokes: faster, more reliable, and far fewer tokens.
- **Lia** (optional): the button of the header, "Ask Lia…" in the menu or Mod+Ctrl+Y opens a session scoped to this
  application, which already knows its commands.
- Named themes, light, dark and accent followed live; header and status bar can be hidden; window buttons, window actions
  panel and Minimize.
- Debug panel (Ctrl+Shift+L) and log; a real bug becomes an incident (nothing is reported without your agreement).
- About card, French translation, optional settings in `~/.config/filigrane/fili-preview.toml`.

## Build

Needs Rust, Qt 6 (qt6-base-devel, qt6-declarative-devel, qt6-svg-devel) and MuPDF's static library (`mupdf-devel` on Void;
`MUPDF_DIR=/prefix` for another copy). At run time `qt6-imageformats` reads WebP and TIFF; HEIC, AVIF and JPEG XL need the
optional `kf6-kimageformats` (heavier: libraw, OpenEXR, libheif, libjxl).

```sh
make            # release build
make dev        # fast build for development, then `make run ARGS=file.pdf` (QML read from the source folders)
make check      # formatting, unit tests, the checks of the bar menu, translations and ctl catalog
sudo make install PREFIX=/usr
```

Lives in `filigrane-os/fili-preview`; the Filigrane distribution pins a tag (`apps/fili-preview/upstream`). Everything it brings
to the desktop (launcher, icon, `shell/`: fallback menu of the bar, ctl catalog, brief of Lia) is installed by `make install`.

## Weight

Measured on each release (release build, window open and idle, CPU averaged over 10 s).

| Version | Window RAM (RSS), empty | With an A4 PDF at 146 % | CPU idle |
|---|---|---|---|
| 1.0.0 | 81 MB | 152 MB | 0 % |
| 1.1.0 | 86 MB | 170 MB | 0 % |
| 1.1.1 | 108 MB | 184 MB | 0 % |
| 1.4.1 (offscreen) | 86 MB | 122 MB | 0 % |
| 1.5.0 (offscreen) | 86 MB | 122 MB | 0 % |
| 1.6.0 (offscreen) | 91 MB | 111 MB | 0 % |
| 1.10.0 | 170 MB | 256 MB | 0.1-0.2 % |

The *offscreen* rows are measured without a screen, the PDF fitted to the window: compare them with each other only.

## Licence

AGPL-3.0-or-later (`LICENSE`), because it links MuPDF (AGPL-3.0, Artifex Software): see `licenses/MuPDF-NOTICE.txt`. Fonts
Jost and JetBrains Mono (OFL), icons Lucide (ISC): `licenses/`.
