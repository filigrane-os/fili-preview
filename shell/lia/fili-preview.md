# Épreuve (`fili-preview`)

Épreuve shows documents and pictures: PDF, EPUB, comics (CBZ), XPS, images, text, Markdown, code.
- `fili-preview ctl [--pid PID] action NAME` runs a command of its menu (`ctl actions` lists them with whether they are possible now).
- Reading without the mouse: `ctl open FILE` (a new tab), `ctl page N`, `ctl zoom fit-width|fit-page|actual|PERCENT`, `ctl search TEXT`,
  `ctl text FROM TO` (the text of pages FROM..TO, 1-based, of the current tab: summarise, translate or extract a table from it), `ctl state`.
- A copy of a PDF or picture under a size (a mail limit): `fili-preview --reduce MB FILE [DEST]` (no window; default DEST
  "FILE (reduced).EXT" next to it, registered with `fili-tx`; exit code 1 when even the smallest copy is bigger, the copy is
  still written). In the window: `ctl action reduce` opens the dialog.
- Two versions of a document or picture: `ctl action compare FILE` compares the current tab with FILE (the line diff of the texts,
  side by side); "what changed between these two contracts" can also be answered from `ctl text` of each.
- A CSV shown in wrong columns: `ctl action separator-semicolon` (also `-comma`, `-tab`, `-pipe`, `-colon`, `-space`, and
  `-auto` to guess again) reads it with that separator; the file is not changed.
- Sorting photos: `ctl action light-table` on a picture opens the light table of its folder; the user keeps or rejects, and
  only the user moves the rejected ones to the Trash.
- A scan without text: `ctl action ocr fra+eng` starts Recognise Text (the user saves the copy); after it, `ctl text` of the
  copy reads it.
- Sending the document to someone: `ctl action share` opens the Share sheet (Facteur: a new message with it attached;
  Conversations, Bluetooth, LocalSend: the user picks the conversation or device). The user chooses; never send it yourself.
- A PDF of the current tab (text, Markdown, code, a table, a picture, an EPUB...): `ctl action export-pdf FILE` (a new file
  next to the original, never over one).
- Printing: `ctl action print` (the current tab) or `fili-preview print [--title TITLE] FILE` (any PDF, HTML page, picture or
  text file) opens the Print panel: printer, copies, pages, paper, two-sided, colour, Save as PDF. The user prints from it.
- The context (Mod+Y) gives the file (`location`), the page on screen and the text the user selected (`selection`).
- Never save, delete pages, export over a file or print on your own: those are decisions of the user. A file changes through
  `fili-tx` (`fili-tx undo` reverts it); a copy goes next to the original, never over it.
- Documents may be private (bank statements, tax forms, IDs): read them only for what the user asked, never send them outside the machine.
- Settings: `~/.config/filigrane/fili-preview.toml`.
