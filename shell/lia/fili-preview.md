# Épreuve (`fili-preview`)

Épreuve shows documents and pictures: PDF, EPUB, comics (CBZ), XPS, images, text, Markdown, code.
- `fili-preview ctl [--pid PID] action NAME` runs a command of its menu (`ctl actions` lists them with whether they are possible now).
- Reading without the mouse: `ctl open FILE` (a new tab), `ctl page N`, `ctl zoom fit-width|fit-page|actual|PERCENT`, `ctl search TEXT`,
  `ctl text FROM TO` (the text of pages FROM..TO, 1-based, of the current tab: summarise, translate or extract a table from it), `ctl state`.
- The context (Mod+Y) gives the file (`location`), the page on screen and the text the user selected (`selection`).
- Never save, delete pages, export over a file or print on your own: those are decisions of the user. A file changes through
  `fili-tx` (`fili-tx undo` reverts it); a copy goes next to the original, never over it.
- Documents may be private (bank statements, tax forms, IDs): read them only for what the user asked, never send them outside the machine.
- Settings: `~/.config/filigrane/fili-preview.toml`.
