// Tables and fonts, read for the window. A CSV or TSV file becomes rows of cells (the separator chosen, or guessed from the first lines,
// quoted cells with separators, quotes and line breaks inside); a font file its names, licence and glyph count (ttf-parser).
// Both are handed to QML as JSON in the `text` of the document.
use std::path::Path;

use serde_json::json;

/// At most this many rows are shown (a viewer, not a spreadsheet); the count of all of them is still given
const MAX_ROWS: usize = 20_000;

/// The separators Épreuve knows, by the name the window and `ctl` use. Space is never guessed (too many texts would pass),
/// only chosen: a run of spaces is then one separator, like the columns of a command's output.
pub const SEPARATORS: &[(&str, char)] =
    &[("comma", ','), ("semicolon", ';'), ("tab", '\t'), ("pipe", '|'), ("colon", ':'), ("space", ' ')];

/// The separator of a name ("auto" or an unknown name: none, the file decides)
pub fn separator(name: &str) -> Option<char> {
    SEPARATORS.iter().find(|(n, _)| *n == name).map(|&(_, c)| c)
}

fn separator_name(sep: char) -> &'static str {
    SEPARATORS.iter().find(|&&(_, c)| c == sep).map_or("comma", |&(n, _)| n)
}

// The first line `sep=;` that spreadsheets write to say the separator, and the text after it
fn declared(text: &str) -> Option<(char, &str)> {
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    let mut c = first.trim_end_matches('\r').strip_prefix("sep=")?.chars();
    match (c.next(), c.next()) {
        (Some(sep), None) => Some((sep, rest)),
        _ => None,
    }
}

/// The separator that splits most of the first lines (60 %) into the same number of cells, more than one: the one most lines
/// agree on; on a tie, tab, then semicolon (a file with semicolons often has decimal commas), pipe, comma, colon
pub fn guess_separator(text: &str, ext: &str) -> char {
    if let Some((sep, _)) = declared(text) {
        return sep;
    }
    if ext == "tsv" || ext == "tab" {
        return '\t';
    }
    let sample: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).take(20).collect();
    let mut best = (',', 0usize);
    for sep in ['\t', ';', '|', ',', ':'] {
        let counts: Vec<usize> = sample.iter().map(|l| split_line(l, sep).len()).collect();
        // The most frequent count of cells, and how many lines have it
        let Some(&usual) = counts.iter().max_by_key(|&&c| (counts.iter().filter(|&&x| x == c).count(), c)) else { continue };
        let agree = counts.iter().filter(|&&c| c == usual).count();
        if usual > 1 && agree * 10 >= counts.len() * 6 && agree > best.1 {
            best = (sep, agree);
        }
    }
    best.0
}

// Cells of one line without quotes spanning lines (only used to guess the separator)
fn split_line(line: &str, sep: char) -> Vec<String> {
    parse(line, sep, 1).into_iter().next().unwrap_or_default()
}

/// The rows of a CSV text (at most `max`): cells split at `sep`, a quoted cell may hold separators, doubled quotes and line
/// breaks. With spaces, a run of them is one separator and the spaces at the start of a line are none.
pub fn parse(text: &str, sep: char, max: usize) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    // The cell was just ended by a space: the next spaces belong to the same separator
    let mut spaced = true;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    cell.push('"');
                    chars.next();
                }
                '"' => quoted = false,
                c => cell.push(c),
            }
            continue;
        }
        if sep == ' ' && c == ' ' && spaced && cell.is_empty() {
            continue;
        }
        let after_space = std::mem::replace(&mut spaced, false);
        match c {
            '"' if cell.is_empty() => quoted = true,
            '\r' => {}
            '\n' => {
                // A line that ends with spaces has no empty cell after them
                if !(sep == ' ' && after_space && cell.is_empty() && !row.is_empty()) {
                    row.push(std::mem::take(&mut cell));
                }
                rows.push(std::mem::take(&mut row));
                spaced = true;
                if rows.len() >= max {
                    return rows;
                }
            }
            c if c == sep => {
                row.push(std::mem::take(&mut cell));
                spaced = sep == ' ';
            }
            c => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

/// A CSV / TSV file as JSON: {sep, auto, columns, rows, total}. `sep` forces the separator (None: the file's `sep=` line,
/// else guessed). The first row is the header when it has no number and the second has one (else the columns are A, B, C...)
pub fn load(path: &Path, sep: Option<char>) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes)).into_owned();
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let auto = sep.is_none();
    let sep = sep.unwrap_or_else(|| guess_separator(&text, &ext));
    // The `sep=` line is not a row
    let body = declared(&text).map_or(text.as_str(), |(_, rest)| rest);
    let mut rows = parse(body, sep, MAX_ROWS + 1);
    let total = if rows.len() > MAX_ROWS { body.lines().count() } else { rows.len() };
    rows.truncate(MAX_ROWS + 1);
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let numeric = |c: &str| c.trim().replace([',', ' '], ".").parse::<f64>().is_ok();
    let header = rows.len() > 1
        && rows[0].iter().all(|c| !numeric(c))
        && (rows[1].iter().any(|c| numeric(c)) || rows[0].iter().all(|c| !c.trim().is_empty()));
    let columns: Vec<String> = if header {
        let mut h = rows.remove(0);
        h.resize(width, String::new());
        h
    } else {
        (0..width).map(column_name).collect()
    };
    for r in &mut rows {
        r.resize(width, String::new());
    }
    rows.truncate(MAX_ROWS);
    Ok(json!({ "sep": separator_name(sep), "auto": auto, "columns": columns, "rows": rows, "total": total - usize::from(header) }).to_string())
}

/// A, B ... Z, AA, AB ... like a spreadsheet
fn column_name(mut i: usize) -> String {
    let mut s = String::new();
    loop {
        s.insert(0, char::from(b'A' + u8::try_from(i % 26).unwrap_or(0)));
        if i < 26 {
            return s;
        }
        i = i / 26 - 1;
    }
}

/// A font file as JSON: {family, style, full, version, designer, copyright, licence, glyphs, faces, monospaced}
pub fn font(path: &Path) -> Result<String, String> {
    use ttf_parser::name_id::{
        COPYRIGHT_NOTICE, DESIGNER, FAMILY, FULL_NAME, LICENSE, LICENSE_URL, SUBFAMILY, TYPOGRAPHIC_FAMILY,
        TYPOGRAPHIC_SUBFAMILY, VERSION,
    };
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let faces = ttf_parser::fonts_in_collection(&data).unwrap_or(1);
    let face =
        ttf_parser::Face::parse(&data, 0).map_err(|e| format!("{}: {e}", crate::i18n::tr("Not a font Épreuve can read")))?;
    let name = |id: u16| -> String {
        let names = face.names();
        // English names first (Windows, then Mac), then any
        let mut best: Option<String> = None;
        for n in names.into_iter().filter(|n| n.name_id == id) {
            if let Some(s) = n.to_string() {
                if n.language() == ttf_parser::Language::English_UnitedStates {
                    return s;
                }
                best.get_or_insert(s);
            }
        }
        best.unwrap_or_default()
    };
    let family = Some(name(TYPOGRAPHIC_FAMILY)).filter(|s| !s.is_empty()).unwrap_or_else(|| name(FAMILY));
    let style = Some(name(TYPOGRAPHIC_SUBFAMILY)).filter(|s| !s.is_empty()).unwrap_or_else(|| name(SUBFAMILY));
    Ok(json!({
        "family": family, "style": style, "full": name(FULL_NAME), "version": name(VERSION), "designer": name(DESIGNER),
        "copyright": name(COPYRIGHT_NOTICE), "licence": name(LICENSE), "licence_url": name(LICENSE_URL),
        "glyphs": face.number_of_glyphs(), "faces": faces, "monospaced": face.is_monospaced(),
    })
    .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separators_are_guessed() {
        assert_eq!(guess_separator("a,b,c\n1,2,3\n", "csv"), ',');
        assert_eq!(guess_separator("name;price\napple;1,5\npear;2,0\n", "csv"), ';');
        assert_eq!(guess_separator("a\tb\n1\t2\n", "txt"), '\t');
        assert_eq!(guess_separator("anything", "tsv"), '\t');
        // Decimal commas in every cell: the semicolons are the columns
        assert_eq!(guess_separator("1,5;2,5;3\n4,5;5,5;6\n", "csv"), ';');
        assert_eq!(guess_separator("a|b|c\n1|2|3\n", "txt"), '|');
        assert_eq!(guess_separator("a:b:c\n1:2:3\n", "txt"), ':');
        // Times with colons in a comma file
        assert_eq!(guess_separator("start,end\n10:30,11:00\n12:15,13:45\n", "csv"), ',');
        // The line spreadsheets write to say it
        assert_eq!(guess_separator("sep=|\na,b|c\n", "csv"), '|');
    }

    #[test]
    fn a_run_of_spaces_is_one_separator() {
        let rows = parse("  PID  TTY   CMD \n  1 ?   init\n\"a b\" c\n", ' ', 100);
        assert_eq!(rows, vec![vec!["PID", "TTY", "CMD"], vec!["1", "?", "init"], vec!["a b", "c"]]);
    }

    #[test]
    fn a_chosen_separator_wins_and_the_sep_line_is_not_a_row() {
        let dir = std::env::temp_dir().join(format!("epreuve-sep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.csv");
        std::fs::write(&p, "sep=;\nname;price\npear;2,5\n").unwrap();
        let v: serde_json::Value = serde_json::from_str(&load(&p, None).unwrap()).unwrap();
        assert_eq!((v["sep"].as_str(), v["auto"].as_bool()), (Some("semicolon"), Some(true)));
        assert_eq!(v["columns"], json!(["name", "price"]));
        assert_eq!(v["rows"], json!([["pear", "2,5"]]));
        std::fs::write(&p, "a,b;c\n1,2;3\n").unwrap();
        let v: serde_json::Value = serde_json::from_str(&load(&p, separator("semicolon")).unwrap()).unwrap();
        assert_eq!((v["sep"].as_str(), v["auto"].as_bool()), (Some("semicolon"), Some(false)));
        assert_eq!(v["columns"], json!(["a,b", "c"]));
        assert_eq!(v["rows"], json!([["1,2", "3"]]));
        assert_eq!(separator("auto"), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn quoted_cells_keep_separators_quotes_and_lines() {
        let rows = parse("name,note\n\"Smith, John\",\"said \"\"hi\"\"\nthen left\"\nx,y", ',', 100);
        assert_eq!(rows, vec![vec!["name", "note"], vec!["Smith, John", "said \"hi\"\nthen left"], vec!["x", "y"]]);
    }

    #[test]
    fn a_table_with_a_header_and_short_rows() {
        let dir = std::env::temp_dir().join(format!("epreuve-table-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.csv");
        std::fs::write(&p, "\u{feff}city;people\nParis;2100000\nLyon\n").unwrap();
        let v: serde_json::Value = serde_json::from_str(&load(&p, None).unwrap()).unwrap();
        assert_eq!(v["sep"], "semicolon");
        assert_eq!(v["columns"], json!(["city", "people"]));
        assert_eq!(v["rows"], json!([["Paris", "2100000"], ["Lyon", ""]]));
        assert_eq!(v["total"], 2);
        std::fs::write(&p, "1,2\n3,4\n").unwrap();
        let v: serde_json::Value = serde_json::from_str(&load(&p, None).unwrap()).unwrap();
        assert_eq!(v["columns"], json!(["A", "B"]));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn spreadsheet_column_names() {
        assert_eq!([0, 25, 26, 27, 701, 702].map(column_name), ["A", "Z", "AA", "AB", "ZZ", "AAA"]);
    }

    #[test]
    fn a_font_file_is_described() {
        // A font of the interface, carried by the build
        let Some(p) = ["/usr/share/fonts/TTF/DejaVuSans.ttf", "/usr/share/fonts/dejavu/DejaVuSans.ttf"]
            .iter()
            .map(Path::new)
            .find(|p| p.exists())
        else {
            return;
        };
        let v: serde_json::Value = serde_json::from_str(&font(p).unwrap()).unwrap();
        assert_eq!(v["family"], "DejaVu Sans");
        assert!(v["glyphs"].as_u64().unwrap() > 1000);
    }
}
