// Documents of Épreuve: what kind of file it is, and the text logic shared by every paged document (search, selection) over the
// characters MuPDF finds on a page (src/doc/mupdf.rs). Pure functions, tested below; the worker is src/doc/engine.rs.
pub mod engine;
// The MuPDF shim: raw FFI, wrapped here in the safe `Mu` (each block says why it holds)
#[allow(unsafe_code)]
pub mod mupdf;

use mupdf::Char;
use std::path::Path;

/// How a file is shown
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Pages drawn by `MuPDF`: PDF, EPUB, comics (CBZ), XPS, FB2, MOBI
    Paged,
    /// A picture drawn by Qt (its image plugins: WebP, TIFF, AVIF, HEIC, JPEG XL, SVG...)
    Image,
    /// Plain text
    Text,
    /// Markdown, shown rendered
    Markdown,
    /// Source code, highlighted
    Code,
    /// CSV / TSV, shown as a table
    Table,
    /// A font file, shown as a specimen
    Font,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Paged => "paged",
            Kind::Image => "image",
            Kind::Text => "text",
            Kind::Markdown => "markdown",
            Kind::Code => "code",
            Kind::Table => "table",
            Kind::Font => "font",
        }
    }

    /// The kind of a `name` (what `name()` gives back)
    pub fn from_name(name: &str) -> Option<Kind> {
        [Kind::Paged, Kind::Image, Kind::Text, Kind::Markdown, Kind::Code, Kind::Table, Kind::Font]
            .into_iter()
            .find(|k| k.name() == name)
    }
}

const PAGED: &[&str] = &["pdf", "epub", "cbz", "xps", "oxps", "fb2", "mobi"];
const IMAGES: &[&str] = &[
    "png", "jpg", "jpeg", "jpe", "jfif", "gif", "webp", "avif", "heic", "heif", "jxl", "svg", "svgz", "tif", "tiff", "bmp",
    "ico", "pnm", "pbm", "pgm", "ppm", "qoi", "tga", "psd", "exr", "hdr", "dng", "cr2", "nef", "arw",
];
const MARKDOWN: &[&str] = &["md", "markdown", "mdown", "mkd"];
const TEXT: &[&str] = &["txt", "text", "log", "nfo", "rst", "org", "adoc"];
const TABLES: &[&str] = &["csv", "tsv", "tab"];
const FONTS: &[&str] = &["ttf", "otf", "ttc", "otc"];

/// The kind of a file from its extension alone (listing a folder: nothing is read)
pub fn kind_of_name(path: &Path) -> Option<Kind> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if PAGED.contains(&ext.as_str()) {
        Some(Kind::Paged)
    } else if IMAGES.contains(&ext.as_str()) {
        Some(Kind::Image)
    } else if TABLES.contains(&ext.as_str()) {
        Some(Kind::Table)
    } else if FONTS.contains(&ext.as_str()) {
        Some(Kind::Font)
    } else if MARKDOWN.contains(&ext.as_str()) {
        Some(Kind::Markdown)
    } else if TEXT.contains(&ext.as_str()) {
        Some(Kind::Text)
    } else {
        None
    }
}

/// The kind of a file from its extension, then from its first bytes; `None` for what Épreuve does not show (video, office...)
pub fn kind_of(path: &Path) -> Option<Kind> {
    if let Some(k) = kind_of_name(path) {
        return Some(k);
    }
    let head = read_head(path, 4096);
    if head.starts_with(b"%PDF") {
        return Some(Kind::Paged);
    }
    if head.starts_with(b"\x89PNG") || head.starts_with(b"\xff\xd8\xff") || head.starts_with(b"GIF8") {
        return Some(Kind::Image);
    }
    if head.len() >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WEBP" {
        return Some(Kind::Image);
    }
    if !head.is_empty() && !head.contains(&0) && std::str::from_utf8(utf8_prefix(&head)).is_ok() {
        return Some(if syntax_name(path).is_some() { Kind::Code } else { Kind::Text });
    }
    None
}

fn read_head(path: &Path, n: usize) -> Vec<u8> {
    use std::io::Read;
    let mut buf = vec![0; n];
    let Ok(mut f) = std::fs::File::open(path) else { return Vec::new() };
    let got = f.read(&mut buf).unwrap_or(0);
    buf.truncate(got);
    buf
}

// The bytes up to the last complete UTF-8 character (a character may be cut at the end of the sample)
fn utf8_prefix(b: &[u8]) -> &[u8] {
    match std::str::from_utf8(b) {
        Err(e) if e.error_len().is_none() => &b[..e.valid_up_to()],
        _ => b,
    }
}

/// Name of the language of a source file, from its extension or its name; None for plain text
pub fn syntax_name(path: &Path) -> Option<&'static str> {
    let name = path.file_name()?.to_string_lossy().to_lowercase();
    if name == "makefile" || name == "gnumakefile" {
        return Some("Makefile");
    }
    if name == "dockerfile" {
        return Some("Dockerfile");
    }
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    Some(match ext.as_str() {
        "rs" => "Rust",
        "c" | "h" => "C",
        "cc" | "cpp" | "cxx" | "hpp" | "hh" => "C++",
        "py" | "pyw" => "Python",
        // QML's syntax is JavaScript's, close enough for colours
        "js" | "mjs" | "cjs" | "qml" => "JavaScript",
        "ts" | "tsx" => "TypeScript",
        "go" => "Go",
        "java" => "Java",
        "kt" | "kts" => "Kotlin",
        "rb" => "Ruby",
        "php" => "PHP",
        "sh" | "bash" | "zsh" => "Bourne Again Shell (bash)",
        "lua" => "Lua",
        "html" | "htm" | "xhtml" => "HTML",
        "css" => "CSS",
        "json" => "JSON",
        "xml" | "plist" | "kdl" => "XML",
        "yaml" | "yml" => "YAML",
        "toml" | "ini" | "conf" | "cfg" | "desktop" => "TOML",
        "sql" => "SQL",
        "diff" | "patch" => "Diff",
        "tex" => "LaTeX",
        "cs" => "C#",
        "swift" => "Swift",
        "hs" => "Haskell",
        "ml" => "OCaml",
        "scala" => "Scala",
        "pl" | "pm" => "Perl",
        "r" => "R",
        "d" => "D",
        "erl" => "Erlang",
        "clj" => "Clojure",
        "lisp" | "el" => "Lisp",
        "groovy" | "gradle" => "Groovy",
        "bat" | "cmd" => "Batch File",
        _ => return None,
    })
}

// ---- Text of a page ---------------------------------------------------------------------------------------------------

fn fold(c: char) -> char {
    // Case and the usual accents fold away: "ecole" finds "École"
    let lower = c.to_lowercase().next().unwrap_or(c);
    match lower {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        '\u{2019}' | '\u{2018}' => '\'',
        '\n' | '\t' => ' ',
        _ => lower,
    }
}

/// The boxes of the characters `from..to` of a page, one box per line (the union of its characters)
pub fn boxes(chars: &[Char], from: usize, to: usize) -> Vec<[f32; 4]> {
    let mut out: Vec<[f32; 4]> = Vec::new();
    let mut line = i32::MIN;
    for ch in &chars[from.min(chars.len())..to.min(chars.len())] {
        let r = ch.rect;
        // The end-of-line markers have no width: they extend nothing
        if r[2] - r[0] <= 0.0 && (ch.c == ' ' || ch.c == '\n') {
            continue;
        }
        if ch.line == line
            && let Some(last) = out.last_mut()
        {
            last[0] = last[0].min(r[0]);
            last[1] = last[1].min(r[1]);
            last[2] = last[2].max(r[2]);
            last[3] = last[3].max(r[3]);
        } else {
            out.push(r);
            line = ch.line;
        }
    }
    out
}

/// Every place `query` occurs on a page (case and accents ignored, the end of a line reads as a space), as character ranges
pub fn find(chars: &[Char], query: &str) -> Vec<(usize, usize)> {
    let q: Vec<char> = query.chars().map(fold).collect();
    if q.is_empty() || q.iter().all(|c| *c == ' ') {
        return Vec::new();
    }
    let hay: Vec<char> = chars.iter().map(|c| fold(c.c)).collect();
    let mut hits = Vec::new();
    let mut i = 0;
    while i + q.len() <= hay.len() {
        if hay[i..i + q.len()] == q[..] {
            hits.push((i, i + q.len()));
            i += q.len();
        } else {
            i += 1;
        }
    }
    hits
}

/// Block selection (Ctrl + drag): the characters whose middle is inside the rectangle `[x0, y0, x1, y1]`, line by line.
/// One box per line (the union of its characters) and the text, one line of text per line of the page, with the blanks
/// at both ends of each line left out (a column of a table, the messages of a log without their times).
pub fn block(chars: &[Char], r: [f32; 4]) -> (Vec<[f32; 4]>, String) {
    let (left, right) = (r[0].min(r[2]), r[0].max(r[2]));
    let (top, bottom) = (r[1].min(r[3]), r[1].max(r[3]));
    let inside = |c: &Char| {
        let (x, y) = (f32::midpoint(c.rect[0], c.rect[2]), f32::midpoint(c.rect[1], c.rect[3]));
        // An end-of-line marker has no width: it is never part of a block
        c.rect[2] - c.rect[0] > 0.0 && (left..=right).contains(&x) && (top..=bottom).contains(&y)
    };
    let mut boxes: Vec<[f32; 4]> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    let mut line = None;
    for c in chars.iter().filter(|c| inside(c)) {
        if line != Some(c.line) {
            line = Some(c.line);
            boxes.push(c.rect);
            lines.push(String::new());
        }
        let (b, t) = (boxes.last_mut().unwrap(), lines.last_mut().unwrap());
        b[0] = b[0].min(c.rect[0]);
        b[1] = b[1].min(c.rect[1]);
        b[2] = b[2].max(c.rect[2]);
        b[3] = b[3].max(c.rect[3]);
        t.push(if c.c == '\n' || c.c == '\t' { ' ' } else { c.c });
    }
    // A line of blanks only (spaces between two columns) is neither shown nor copied
    let (boxes, lines): (Vec<_>, Vec<_>) =
        boxes.into_iter().zip(lines).filter(|(_, t)| !t.trim().is_empty()).map(|(b, t)| (b, t.trim().to_string())).unzip();
    (boxes, lines.join("\n"))
}

/// The text of the characters `from..to`
pub fn text(chars: &[Char], from: usize, to: usize) -> String {
    chars[from.min(chars.len())..to.min(chars.len())].iter().map(|c| c.c).collect::<String>()
}

/// The text of a page with a line break wherever `MuPDF` starts a new line (Compare reads it line by line)
pub fn text_lines(chars: &[Char]) -> String {
    let mut out = String::with_capacity(chars.len() + 16);
    let mut line = None;
    for c in chars {
        if line.is_some_and(|l| l != c.line) && !out.ends_with('\n') {
            out.push('\n');
        }
        line = Some(c.line);
        out.push(c.c);
    }
    out
}

/// The character position nearest to a point of the page (between two characters: the index of the one after it), for a
/// selection that starts or ends there
pub fn index_at(chars: &[Char], x: f32, y: f32) -> usize {
    if chars.is_empty() {
        return 0;
    }
    // The box of each line (its characters that have a width)
    let mut lines: Vec<(i32, [f32; 4])> = Vec::new();
    for ch in chars.iter().filter(|c| c.rect[2] - c.rect[0] > 0.0) {
        match lines.last_mut() {
            Some((l, b)) if *l == ch.line => {
                b[0] = b[0].min(ch.rect[0]);
                b[1] = b[1].min(ch.rect[1]);
                b[2] = b[2].max(ch.rect[2]);
                b[3] = b[3].max(ch.rect[3]);
            }
            _ => lines.push((ch.line, ch.rect)),
        }
    }
    // The line: first the one that holds the point vertically, then the nearest sideways (columns, tables side by side),
    // then the one whose middle is nearest (the boxes of two close lines overlap)
    let gap = |a: f32, lo: f32, hi: f32| {
        if a < lo {
            lo - a
        } else if a > hi {
            a - hi
        } else {
            0.0
        }
    };
    let score = |b: &[f32; 4]| (gap(y, b[1], b[3]), gap(x, b[0], b[2]), (y - f32::midpoint(b[1], b[3])).abs());
    let Some(line) =
        lines.iter().min_by(|a, b| score(&a.1).partial_cmp(&score(&b.1)).unwrap_or(std::cmp::Ordering::Equal)).map(|(l, _)| *l)
    else {
        return 0;
    };
    let in_line: Vec<usize> = (0..chars.len()).filter(|i| chars[*i].line == line).collect();
    let Some(&first) = in_line.first() else { return 0 };
    let last = *in_line.last().unwrap_or(&first);
    for &i in &in_line {
        let r = chars[i].rect;
        if r[2] - r[0] > 0.0 && x < f32::midpoint(r[0], r[2]) {
            return i;
        }
    }
    // Past the last character of the line: after it (before the end-of-line marker)
    if chars[last].rect[2] - chars[last].rect[0] <= 0.0 { last } else { last + 1 }
}

/// The word around a character position (a double click)
pub fn word_at(chars: &[Char], i: usize) -> (usize, usize) {
    let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '-' || c == '\'';
    if i >= chars.len() || !is_word(chars[i].c) {
        return (i, (i + 1).min(chars.len()));
    }
    let mut a = i;
    while a > 0 && is_word(chars[a - 1].c) && chars[a - 1].line == chars[i].line {
        a -= 1;
    }
    let mut b = i;
    while b < chars.len() && is_word(chars[b].c) && chars[b].line == chars[i].line {
        b += 1;
    }
    (a, b)
}

/// The line around a character position (a triple click)
pub fn line_at(chars: &[Char], i: usize) -> (usize, usize) {
    if i >= chars.len() {
        return (i, i);
    }
    let line = chars[i].line;
    let a = (0..=i).rev().take_while(|j| chars[*j].line == line).last().unwrap_or(i);
    let b = (i..chars.len()).take_while(|j| chars[*j].line == line).last().map_or(i, |j| j + 1);
    (a, b)
}

// Test pages: a few characters and lines
#[cfg(test)]
#[allow(clippy::cast_precision_loss)]
mod tests {
    use super::*;

    // "Hello world" on line 0 then "École" on line 1; each character 10 wide, lines 20 high
    fn page() -> Vec<Char> {
        let mut v = Vec::new();
        let mut add = |s: &str, line: i32, end: char| {
            let y = line as f32 * 20.0;
            let mut x = 0.0;
            for c in s.chars() {
                v.push(Char { c, line, rect: [x, y, x + 10.0, y + 12.0] });
                x += 10.0;
            }
            v.push(Char { c: end, line, rect: [x, y, x, y + 12.0] });
        };
        add("Hello world", 0, ' ');
        add("École", 1, '\n');
        v
    }

    #[test]
    fn kinds_by_extension_and_content() {
        assert_eq!(kind_of(Path::new("/x/a.PDF")), Some(Kind::Paged));
        assert_eq!(kind_of(Path::new("/x/a.cbz")), Some(Kind::Paged));
        assert_eq!(kind_of(Path::new("/x/a.heic")), Some(Kind::Image));
        assert_eq!(kind_of(Path::new("/x/README.md")), Some(Kind::Markdown));
        assert_eq!(kind_of(Path::new("/no/such/file.mp4")), None);
        let dir = std::env::temp_dir().join(format!("epreuve-kind-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.rs"), "fn main() {}\n").unwrap();
        std::fs::write(dir.join("notes"), "plain words\n").unwrap();
        std::fs::write(dir.join("blob"), [0u8, 1, 2, 3]).unwrap();
        std::fs::write(dir.join("scan"), b"%PDF-1.7\n").unwrap();
        assert_eq!(kind_of(&dir.join("main.rs")), Some(Kind::Code));
        assert_eq!(kind_of(&dir.join("notes")), Some(Kind::Text));
        assert_eq!(kind_of(&dir.join("blob")), None);
        assert_eq!(kind_of(&dir.join("scan")), Some(Kind::Paged));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn search_ignores_case_accents_and_line_ends() {
        let p = page();
        assert_eq!(find(&p, "WORLD"), vec![(6, 11)]);
        assert_eq!(find(&p, "ecole"), vec![(12, 17)]);
        // The end of the first line reads as a space
        assert_eq!(find(&p, "world ecole"), vec![(6, 17)]);
        assert!(find(&p, "  ").is_empty());
        assert!(find(&p, "absent").is_empty());
        assert_eq!(text(&p, 6, 11), "world");
    }

    #[test]
    fn a_block_keeps_to_its_rectangle() {
        let p = page();
        // Columns 2..6 of both lines ("llo " and "ole")
        let (b, t) = block(&p, [20.0, 0.0, 60.0, 32.0]);
        assert_eq!(t, "llo\nole");
        assert_eq!(b, vec![[20.0, 0.0, 60.0, 12.0], [20.0, 20.0, 50.0, 32.0]]);
        // Dragged the other way: the same block
        assert_eq!(block(&p, [60.0, 32.0, 20.0, 0.0]).1, "llo\nole");
        // Half of a character is not enough: its middle must be inside
        assert_eq!(block(&p, [26.0, 0.0, 36.0, 12.0]).1, "l");
        // Nothing but blanks: nothing
        assert!(block(&p, [50.0, 0.0, 60.0, 12.0]).0.is_empty());
        assert_eq!(block(&p, [300.0, 0.0, 400.0, 40.0]).1, "");
    }

    #[test]
    fn a_selection_has_one_box_per_line() {
        let p = page();
        let b = boxes(&p, 6, 17);
        assert_eq!(b, vec![[60.0, 0.0, 110.0, 12.0], [0.0, 20.0, 50.0, 32.0]]);
    }

    #[test]
    fn positions_from_points() {
        let p = page();
        // Left half of "w" (x 60..70): before it; right half: after it
        assert_eq!(index_at(&p, 62.0, 5.0), 6);
        assert_eq!(index_at(&p, 68.0, 5.0), 7);
        // Past the end of the first line: after "d"
        assert_eq!(index_at(&p, 300.0, 5.0), 11);
        // Below everything: on the last line
        assert_eq!(index_at(&p, 0.0, 500.0), 12);
        assert_eq!(word_at(&p, 7), (6, 11));
        assert_eq!(line_at(&p, 13), (12, 18));
    }

    // Two columns: "left" from x 0 and "right" from x 200, on the same height
    #[test]
    fn a_point_in_the_right_column_stays_in_it() {
        let mut v = Vec::new();
        for (line, text, x0) in [(0, "left", 0.0), (1, "right", 200.0)] {
            let mut x = x0;
            for c in text.chars() {
                v.push(Char { c, line, rect: [x, 0.0, x + 10.0, 12.0] });
                x += 10.0;
            }
            v.push(Char { c: ' ', line, rect: [x, 0.0, x, 12.0] });
        }
        // "right" starts at index 5
        assert_eq!(index_at(&v, 212.0, 5.0), 6);
        assert_eq!(index_at(&v, 195.0, 5.0), 5);
        assert_eq!(index_at(&v, 12.0, 5.0), 1);
    }

    // The boxes of two close lines overlap (12 high, 10 apart): the point goes to the line whose middle is nearer
    #[test]
    fn overlapping_lines_pick_the_nearer_middle() {
        let mut v = Vec::new();
        for (line, y) in [(0, 0.0), (1, 10.0)] {
            for (i, c) in "ab".chars().enumerate() {
                v.push(Char { c, line, rect: [i as f32 * 10.0, y, i as f32 * 10.0 + 10.0, y + 12.0] });
            }
            v.push(Char { c: ' ', line, rect: [20.0, y, 20.0, y + 12.0] });
        }
        assert_eq!(index_at(&v, 2.0, 11.0), 0);
        assert_eq!(index_at(&v, 2.0, 15.0), 3);
    }
}
