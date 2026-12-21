// What has no pages of its own (text, Markdown, code, table, font specimen) written as an HTML document that MuPDF lays out
// on A4 pages, for Print and Export as PDF. Always dark on white, whatever the theme of the window.
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use crate::doc::Kind;
use crate::i18n::tr;

/// A4 in points, and the size of the body text
pub const PAGE: (f32, f32, f32) = (595.0, 842.0, 10.0);

// Beyond this many columns a table is set on a landscape page
const LANDSCAPE_COLUMNS: usize = 6;

const CSS: &str = "@page { margin: 48pt 42pt; } body { color: #000; line-height: 1.35; overflow-wrap: break-word; } \
pre, code { font-family: monospace; } pre { white-space: pre-wrap; overflow-wrap: break-word; font-size: 0.9em; } \
table { border-collapse: collapse; } th, td { border: 0.5pt solid #999; padding: 2pt 4pt; text-align: left; vertical-align: top; } \
img { max-width: 100%; } blockquote { color: #444; }";

// The placeholders of src/text.rs (comment, string, number, keyword, function, type, variable) in colours that read on paper
const COLOURS: [(&str, &str); 7] = [
    ("%c%", "#6a737d"),
    ("%s%", "#22663a"),
    ("%n%", "#8a4b00"),
    ("%k%", "#1d4e89"),
    ("%f%", "#5b3a99"),
    ("%t%", "#a0252b"),
    ("%v%", "#444444"),
];

/// The size of the page for a document: A4, turned for a wide table
pub fn page(kind: Kind, content: &str) -> (f32, f32, f32) {
    let wide = kind == Kind::Table
        && serde_json::from_str::<Value>(content)
            .is_ok_and(|v| v["columns"].as_array().is_some_and(|c| c.len() > LANDSCAPE_COLUMNS));
    if wide { (PAGE.1, PAGE.0, PAGE.2 - 1.0) } else { PAGE }
}

/// `content` is what the window shows (the `text` of the document: see `text::load`); `path` the file it comes from
pub fn html(kind: Kind, content: &str, path: &Path) -> Result<String, String> {
    let body = match kind {
        Kind::Text => format!("<pre>{}</pre>", escape(content)),
        Kind::Code => COLOURS
            .iter()
            .fold(content.to_string(), |s, (mark, colour)| s.replace(&format!("color:{mark}"), &format!("color:{colour}"))),
        Kind::Markdown => markdown(content),
        Kind::Table => table(content)?,
        Kind::Font => return font(content, path),
        Kind::Paged | Kind::Image => return Err(tr("This document cannot be written as a PDF").to_string()),
    };
    Ok(wrap("", &body))
}

fn wrap(style: &str, body: &str) -> String {
    format!("<!DOCTYPE html><html><head><meta charset=\"utf-8\"/><style>{CSS}{style}</style></head><body>{body}</body></html>")
}

fn escape(s: &str) -> String {
    // Control characters (a log with colour codes) are not text and MuPDF's parser stops on some of them
    s.chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn markdown(source: &str) -> String {
    use pulldown_cmark::{Options, Parser};
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_FOOTNOTES;
    let mut out = String::new();
    pulldown_cmark::html::push_html(&mut out, Parser::new_ext(source, options));
    // MuPDF draws no form controls: task boxes become characters
    out.replace("<input disabled=\"\" type=\"checkbox\" checked=\"\"/>", "[x]")
        .replace("<input disabled=\"\" type=\"checkbox\"/>", "[ ]")
}

fn table(content: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(content).map_err(|e| e.to_string())?;
    let cells = |row: &Value, tag: &str| -> String {
        let cell = |c: &Value| format!("<{tag}>{}</{tag}>", escape(c.as_str().unwrap_or_default()));
        row.as_array().map(|r| r.iter().map(cell).collect()).unwrap_or_default()
    };
    let mut out = format!("<table><tr>{}</tr>", cells(&v["columns"], "th"));
    let rows = v["rows"].as_array().map(Vec::as_slice).unwrap_or_default();
    for row in rows {
        let _ = write!(out, "<tr>{}</tr>", cells(row, "td"));
    }
    out.push_str("</table>");
    let total = v["total"].as_u64().unwrap_or(0);
    if total > rows.len() as u64 {
        let note =
            tr("The first %1 rows of %2 are shown").replace("%1", &rows.len().to_string()).replace("%2", &total.to_string());
        let _ = write!(out, "<p>{}</p>", escape(&note));
    }
    Ok(out)
}

fn font(content: &str, path: &Path) -> Result<String, String> {
    let v: Value = serde_json::from_str(content).map_err(|e| e.to_string())?;
    let get = |k: &str| escape(v[k].as_str().unwrap_or_default());
    // The file is read from its own folder (the base of the document); the name is quoted for CSS
    let name = path.file_name().map(|n| n.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"")).unwrap_or_default();
    let style = format!("@font-face {{ font-family: specimen; src: url(\"{name}\"); }} .s {{ font-family: specimen; }}");
    let sentence = escape(tr("The quick brown fox jumps over the lazy dog"));
    let mut body = format!("<h1 class=\"s\">{}</h1><p>{}</p>", get("family"), get("style"));
    for size in [10, 12, 16, 24, 36, 48] {
        let _ = write!(body, "<p class=\"s\" style=\"font-size:{size}pt\">{sentence}</p>");
    }
    body.push_str(
        "<p class=\"s\" style=\"font-size:18pt\">ABCDEFGHIJKLMNOPQRSTUVWXYZ<br/>abcdefghijklmnopqrstuvwxyz<br/>\
         ÀÂÆÇÉÈÊËÎÏÔŒÙÛÜŸ àâæçéèêëîïôœùûüÿ<br/>0123456789 € $ £ % .,:;!? «»“” ()[]{} @#&amp;*+=&lt;&gt;</p>",
    );
    for key in ["full", "version", "designer", "copyright", "licence", "licence_url"] {
        if !get(key).is_empty() {
            let _ = write!(body, "<p>{}</p>", get(key));
        }
    }
    Ok(wrap(&style, &body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_escaped_and_code_gets_colours() {
        let t = html(Kind::Text, "a <b> & \u{1b}[0m", Path::new("a.txt")).unwrap();
        assert!(t.contains("<pre>a &lt;b&gt; &amp; [0m</pre>"), "{t}");
        let c = html(Kind::Code, "<pre><span style=\"color:%k%\">fn</span> 100%k%</pre>", Path::new("a.rs")).unwrap();
        assert!(c.contains("color:#1d4e89") && c.contains("100%k%"), "{c}");
    }

    #[test]
    fn markdown_and_tables() {
        let m = html(Kind::Markdown, "# T\n\n- [x] done\n\n|a|\n|-|\n|1|\n", Path::new("a.md")).unwrap();
        assert!(m.contains("<h1>T</h1>") && m.contains("[x]") && m.contains("<table>"), "{m}");
        let json = r#"{"columns":["a","b","c","d","e","f","g"],"rows":[["<1>"]],"total":1}"#;
        assert!(html(Kind::Table, json, Path::new("a.csv")).unwrap().contains("<td>&lt;1&gt;</td>"));
        assert!(page(Kind::Table, json).0 > page(Kind::Table, json).1);
    }
}
