// Compare two versions of a document: the words replaced, removed and added over the whole text (a word diff of the page
// texts), and the line diff GitHub shows (changed lines with their context, the changed words marked). Pure functions: the
// window reads the page texts (MuPDF worker) and calls them on a thread.

/// One change of the text: the words of the old version (empty: added) replaced by those of the new one (empty: removed), with
/// the pages (0-based) where they are in each (for a removal, the page of the new version is where the words would have been)
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub old: String,
    pub new: String,
    pub page_old: i32,
    pub page_new: i32,
}

/// At most this many changes are listed (two unrelated documents would give thousands)
pub const MAX_CHANGES: usize = 2000;

/// The words of a document with the page each one is on
fn words(pages: &[String]) -> (Vec<&str>, Vec<i32>) {
    let (mut w, mut p) = (Vec::new(), Vec::new());
    for (i, text) in pages.iter().enumerate() {
        let page = i32::try_from(i).unwrap_or(i32::MAX);
        for word in text.split_whitespace() {
            w.push(word);
            p.push(page);
        }
    }
    (w, p)
}

/// The text changes between the pages of the old version and those of the new one, in reading order
pub fn text_changes(old: &[String], new: &[String]) -> Vec<Change> {
    let (wo, po) = words(old);
    let (wn, pn) = words(new);
    let page = |pages: &[i32], i: usize| pages.get(i).or(pages.last()).copied().unwrap_or(0);
    let mut out = Vec::new();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    for op in similar::capture_diff_slices_deadline(similar::Algorithm::Myers, &wo, &wn, Some(deadline)) {
        if out.len() >= MAX_CHANGES {
            break;
        }
        let (old_index, old_len, new_index, new_len) = match op {
            similar::DiffOp::Equal { .. } => continue,
            similar::DiffOp::Delete { old_index, old_len, new_index } => (old_index, old_len, new_index, 0),
            similar::DiffOp::Insert { old_index, new_index, new_len } => (old_index, 0, new_index, new_len),
            similar::DiffOp::Replace { old_index, old_len, new_index, new_len } => (old_index, old_len, new_index, new_len),
        };
        out.push(Change {
            old: wo[old_index..old_index + old_len].join(" "),
            new: wn[new_index..new_index + new_len].join(" "),
            page_old: page(&po, old_index),
            page_new: page(&pn, new_index),
        });
    }
    out
}

/// One row of the line diff, as GitHub shows it: a page heading, a line both versions share (context), a line of the old
/// version (removed) or of the new one (added). `parts` is the line cut where words changed, `true` on the changed words.
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Page { old: i32, new: i32 },
    Line { sign: char, old_no: usize, new_no: usize, page_old: i32, page_new: i32, parts: Vec<(String, bool)> },
}

/// Lines of context around a change, and at most this many rows
const CONTEXT: usize = 3;
pub const MAX_ROWS: usize = 6000;

/// The non-empty lines of the pages, with the page of each
fn lines(pages: &[String]) -> (Vec<String>, Vec<i32>) {
    let (mut l, mut p) = (Vec::new(), Vec::new());
    for (i, text) in pages.iter().enumerate() {
        let page = i32::try_from(i).unwrap_or(i32::MAX);
        for line in text.lines() {
            let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
            if !line.is_empty() {
                l.push(line);
                p.push(page);
            }
        }
    }
    (l, p)
}

/// A run of words, `true` when it changed
type Part = (String, bool);

/// The words of `old` and `new` that differ: each line cut into parts, `true` on the changed words
fn word_parts(old: &str, new: &str) -> (Vec<Part>, Vec<Part>) {
    let diff = similar::TextDiff::from_words(old, new);
    let (mut a, mut b): (Vec<Part>, Vec<Part>) = (Vec::new(), Vec::new());
    let push = |v: &mut Vec<(String, bool)>, s: &str, changed: bool| match v.last_mut() {
        Some(last) if last.1 == changed => last.0.push_str(s),
        _ => v.push((s.to_string(), changed)),
    };
    for c in diff.iter_all_changes() {
        match c.tag() {
            similar::ChangeTag::Equal => {
                push(&mut a, c.value(), false);
                push(&mut b, c.value(), false);
            }
            similar::ChangeTag::Delete => push(&mut a, c.value(), true),
            similar::ChangeTag::Insert => push(&mut b, c.value(), true),
        }
    }
    (a, b)
}

/// The line diff of two versions, GitHub's way: groups of changed lines with three lines of context, each group under the
/// page it is on; a line changed in place gives its old and new versions with the changed words marked
pub fn line_diff(old: &[String], new: &[String]) -> Vec<Row> {
    let (lo, po) = lines(old);
    let (ln, pn) = lines(new);
    let (ro, rn): (Vec<&str>, Vec<&str>) = (lo.iter().map(String::as_str).collect(), ln.iter().map(String::as_str).collect());
    let diff = similar::TextDiff::configure()
        .algorithm(similar::Algorithm::Patience)
        .timeout(std::time::Duration::from_secs(5))
        .diff_slices(&ro, &rn);
    let page = |pages: &[i32], i: usize| pages.get(i).or(pages.last()).copied().unwrap_or(0);
    let mut rows = Vec::new();
    let whole = |s: &str| vec![(s.to_string(), false)];
    for group in diff.grouped_ops(CONTEXT) {
        let Some(first) = group.first() else { continue };
        let (oi, ni) = (first.old_range().start, first.new_range().start);
        let first_page = if matches!(first.tag(), similar::DiffTag::Insert) { page(&pn, ni) } else { page(&po, oi) };
        let mut heading = (first_page, first_page);
        rows.push(Row::Page { old: heading.0, new: heading.1 });
        let start = rows.len();
        for op in &group {
            let (or, nr) = (op.old_range(), op.new_range());
            let line = |sign: char, o: usize, n: usize, parts: Vec<(String, bool)>| Row::Line {
                sign,
                old_no: o + 1,
                new_no: n + 1,
                page_old: page(&po, o),
                page_new: page(&pn, n),
                parts,
            };
            match op.tag() {
                similar::DiffTag::Equal => {
                    for (o, n) in or.zip(nr) {
                        rows.push(line(' ', o, n, whole(&lo[o])));
                    }
                }
                similar::DiffTag::Delete => {
                    for o in or {
                        rows.push(line('-', o, nr.start, whole(&lo[o])));
                    }
                }
                similar::DiffTag::Insert => {
                    for n in nr {
                        rows.push(line('+', or.start, n, whole(&ln[n])));
                    }
                }
                similar::DiffTag::Replace => {
                    // Line against line where both have one, the changed words marked; the rest removed or added whole
                    // Each old line right above the new one that replaces it (the change reads at a glance)
                    let pairs = or.len().min(nr.len());
                    for k in 0..or.len().max(nr.len()) {
                        let (o, n) = (or.start + k.min(or.len().saturating_sub(1)), nr.start + k.min(nr.len().saturating_sub(1)));
                        if k < pairs {
                            let (a, b) = word_parts(&lo[o], &ln[n]);
                            rows.push(line('-', o, n, a));
                            rows.push(line('+', o, n, b));
                        } else if k < or.len() {
                            rows.push(line('-', o, nr.end, whole(&lo[o])));
                        } else {
                            rows.push(line('+', or.end, n, whole(&ln[n])));
                        }
                    }
                }
            }
        }
        // A heading again wherever the lines go on to another page
        let lines = rows.split_off(start);
        for r in lines {
            if let Row::Line { sign, page_old, page_new, .. } = &r {
                // The page of the line itself: of the new version for an added line, of the old one otherwise
                let p = if *sign == '+' { *page_new } else { *page_old };
                let at = (p, p);
                if at != heading {
                    heading = at;
                    rows.push(Row::Page { old: at.0, new: at.1 });
                }
            }
            rows.push(r);
        }
        if rows.len() >= MAX_ROWS {
            rows.truncate(MAX_ROWS);
            break;
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages(v: &[&str]) -> Vec<String> {
        v.iter().map(std::string::ToString::to_string).collect()
    }

    #[test]
    fn words_removed_and_added_with_their_pages() {
        let old = pages(&["The rent is 900 euros per month.", "Signed in Paris."]);
        let new = pages(&["The rent is 950 euros per month.", "Signed in Lyon on Monday."]);
        let c = text_changes(&old, &new);
        let short: Vec<_> = c.iter().map(|c| (c.old.as_str(), c.new.as_str(), c.page_old, c.page_new)).collect();
        assert_eq!(short, vec![("900", "950", 0, 0), ("Paris.", "Lyon on Monday.", 1, 1)]);
    }

    #[test]
    fn a_line_diff_with_context_and_changed_words() {
        let old = pages(&["Lease\nThe rent is 900 euros.\nPaid monthly.\nSigned.", "Annex\nNo pets."]);
        let new = pages(&["Lease\nThe rent is 950 euros.\nPaid monthly.\nSigned.", "Annex\nNo pets.\nNo smoking."]);
        let rows = line_diff(&old, &new);
        let signs: String = rows
            .iter()
            .map(|r| match r {
                Row::Page { .. } => 'P',
                Row::Line { sign, .. } => *sign,
            })
            .collect();
        // One group: the page, context, the changed line (old, new), context, a heading for page 2, its lines; the added line
        // is within 3 lines of the change
        assert_eq!(signs, "P -+  P  +");
        let Row::Line { parts, .. } = &rows[2] else { panic!() };
        assert_eq!(parts, &vec![("The rent is ".to_string(), false), ("900".to_string(), true), (" euros.".to_string(), false)]);
        let Row::Line { parts, page_new, new_no, .. } = &rows[9] else { panic!() };
        assert_eq!((parts[0].0.as_str(), *page_new, *new_no), ("No smoking.", 1, 7));
    }

    #[test]
    fn the_same_text_has_no_rows() {
        assert!(line_diff(&pages(&["a\nb"]), &pages(&["a\nb"])).is_empty());
    }

    #[test]
    fn same_text_no_change_even_reflowed_over_pages() {
        let c = text_changes(&pages(&["one two three", "four"]), &pages(&["one two", "three four"]));
        assert!(c.is_empty(), "{c:?}");
    }

    #[test]
    fn a_page_added_at_the_end() {
        let c = text_changes(&pages(&["a b"]), &pages(&["a b", "annex c"]));
        assert_eq!(c, vec![Change { old: String::new(), new: "annex c".into(), page_old: 0, page_new: 1 }]);
    }
}
