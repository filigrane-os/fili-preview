// Text documents: plain text and Markdown as they are (QML renders Markdown), source code highlighted. The colours are not
// written here: each token gets a placeholder (%k% keyword, %s% string...) that the window replaces with the colours of the
// current theme, so that a change of light or dark mode needs no new parse.
use std::path::Path;

use syntect::parsing::{BasicScopeStackOp, ParseState, Scope, ScopeStack, SyntaxReference, SyntaxSet};

use crate::doc::Kind;

/// Larger files are cut: a viewer shows them, an editor is for the rest
const MAX_BYTES: usize = 4 << 20;

fn syntaxes() -> &'static SyntaxSet {
    static S: std::sync::OnceLock<SyntaxSet> = std::sync::OnceLock::new();
    S.get_or_init(SyntaxSet::load_defaults_newlines)
}

fn read(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let cut = bytes.len() > MAX_BYTES;
    let mut text = String::from_utf8_lossy(&bytes[..bytes.len().min(MAX_BYTES)]).into_owned();
    if cut {
        text.push_str(&format!("\n\n… ({})", crate::i18n::tr("the rest of the file is not shown")));
    }
    Ok(text)
}

pub fn load(path: &Path, kind: Kind) -> Result<String, String> {
    match kind {
        Kind::Table => return crate::table::load(path, None),
        Kind::Font => return crate::table::font(path),
        _ => {}
    }
    let text = read(path)?;
    Ok(match kind {
        Kind::Code => highlight(path, &text),
        _ => text,
    })
}

fn escape(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}

// The kind of a token from its scopes, innermost first: c comment, s string, n number or constant, k keyword, f function,
// t type, v variable or tag, "" plain
fn category(stack: &ScopeStack) -> &'static str {
    for scope in stack.as_slice().iter().rev() {
        let name = scope.build_string();
        let starts = |p: &str| name.starts_with(p);
        if starts("comment") {
            return "c";
        }
        if starts("string") || starts("markup.raw") {
            return "s";
        }
        if starts("constant") {
            return "n";
        }
        if starts("keyword") || starts("storage") {
            return "k";
        }
        if starts("entity.name.function") || starts("support.function") || starts("meta.function-call") {
            return "f";
        }
        if starts("entity.name") || starts("support.type") || starts("support.class") || starts("entity.other") {
            return "t";
        }
        if starts("variable.parameter") || starts("entity.name.tag") || starts("variable.language") {
            return "v";
        }
    }
    ""
}

fn syntax_for<'a>(set: &'a SyntaxSet, path: &Path, text: &str) -> &'a SyntaxReference {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    set.find_syntax_by_extension(&ext)
        .or_else(|| crate::doc::syntax_name(path).and_then(|n| set.find_syntax_by_name(n)))
        .or_else(|| set.find_syntax_by_first_line(text.lines().next().unwrap_or("")))
        .unwrap_or_else(|| set.find_syntax_plain_text())
}

/// Highlighted HTML of a source file: a <pre> of spans whose colours are placeholders (%k%...)
pub fn highlight(path: &Path, text: &str) -> String {
    let set = syntaxes();
    let syntax = syntax_for(set, path, text);
    let mut state = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut out = String::with_capacity(text.len() * 2);
    out.push_str("<pre>");
    for line in text.split_inclusive('\n') {
        let ops = match state.parse_line(line, set) {
            Ok(ops) => ops,
            Err(_) => {
                escape(line, &mut out);
                continue;
            }
        };
        let mut at = 0;
        for (i, op) in ops {
            emit(&line[at..i], &stack, &mut out);
            at = i;
            let _ = stack.apply_with_hook(&op, |_: BasicScopeStackOp, _: &[Scope]| {});
        }
        emit(&line[at..], &stack, &mut out);
    }
    out.push_str("</pre>");
    out
}

fn emit(piece: &str, stack: &ScopeStack, out: &mut String) {
    if piece.is_empty() {
        return;
    }
    let cat = category(stack);
    if cat.is_empty() {
        escape(piece, out);
    } else {
        out.push_str(&format!("<span style=\"color:%{cat}%\">"));
        escape(piece, out);
        out.push_str("</span>");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_gets_placeholders_and_stays_escaped() {
        let html = highlight(Path::new("a.rs"), "// note <b>\nfn main() { let s = \"x\"; }\n");
        assert!(html.starts_with("<pre>") && html.ends_with("</pre>"));
        assert!(html.contains("%c%"), "{html}");
        assert!(html.contains("%k%"), "{html}");
        assert!(html.contains("%s%"), "{html}");
        assert!(html.contains("&lt;b&gt;"));
        assert!(!html.contains("<b>"));
    }

    #[test]
    fn unknown_code_is_plain_text() {
        let html = highlight(Path::new("a.unknownext"), "a < b\n");
        assert_eq!(html, "<pre>a &lt; b\n</pre>");
    }
}
