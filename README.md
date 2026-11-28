# Épreuve (fili-preview)

The document and image viewer of [Filigrane](https://github.com/filigrane-os/filigrane): PDF, EPUB, comics (CBZ), XPS, FB2,
pictures (PNG, JPEG, animated GIF and WebP, TIFF, AVIF, HEIC, JPEG XL, SVG…), plain text, Markdown (rendered) and source code
(highlighted). An *épreuve* is a printer's proof: the copy you check and mark up before the final print.

- Pages drawn by [MuPDF](https://mupdf.com) on a worker thread, a Qt Quick window (Rust, cxx-qt) with the anatomy of every
  Filigrane application (kit [`fili-ui`](https://github.com/filigrane-os/fili-ui)): header, sidebar (page thumbnails, contents,
  bookmarks; for a picture, the other pictures of its folder), one tab per file, footer, Inspector.
- Continuous, two-page or single-page reading; fit width, fit page, actual size, Ctrl+wheel and pinch zoom around the pointer;
  big zooms draw only the visible tile sharp.
- Search with every place found highlighted (case and accents ignored), text selection and copy, links, outline, bookmarks,
  slideshow (F5), printing (CUPS), export as PDF.
- **Live reload**: a file rewritten on disk (a LaTeX build, a scan, a script) reloads in place, page and zoom kept.
- **Inspector** (Ctrl+I): what a file says about whoever made it (GPS position of a photo, author, camera serial number,
  software), and *Export without Metadata*.
- One window: `fili-preview FILE` hands the file to the window already open. `fili-preview --clipboard` opens the picture on
  the clipboard.
- Commands for the bar menu, scripts and the assistant: `fili-preview ctl [--pid PID] open FILE | page N | zoom VALUE |
  search TEXT | text [FROM [TO]] | state | actions | action NAME | grab FILE`.
- Settings (optional): `~/.config/filigrane/fili-preview.toml` (Settings… writes a commented one).

## Build

Needs Rust, Qt 6 (qt6-base-devel, qt6-declarative-devel, qt6-svg-devel) and MuPDF's static library (`mupdf-devel` on Void;
`MUPDF_DIR=/prefix` for another copy).

```sh
make            # release build
make dev        # fast build for development, then `make run ARGS=file.pdf` (QML read from the source folders)
make check      # formatting, unit tests, the checks of the bar menu, translations and ctl catalog
sudo make install PREFIX=/usr
```

Lives in `filigrane-os/fili-preview`; the Filigrane distribution pins a tag (`apps/fili-preview/upstream`). Everything it brings
to the desktop (launcher, icon, `shell/`: fallback menu of the bar, ctl catalog, brief of Lia) is installed by `make install`.

## Licence

AGPL-3.0-or-later (`LICENSE`), because it links MuPDF (AGPL-3.0, Artifex Software): see `licenses/MuPDF-NOTICE.txt`. Fonts
Jost and JetBrains Mono (OFL), icons Lucide (ISC): `licenses/`.
