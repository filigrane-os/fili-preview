// The Print panel: the printers CUPS knows (`lpstat`), the options their driver offers (`lpoptions -l`), the PDF that goes
// to the printer, laid out on the chosen paper, and the job (`lp`). No CUPS library: the commands of the `cups` package,
// optional; without them the panel says printing needs CUPS and still saves a PDF.
// PDF object numbers and picture sizes in u16/u32: bounded by the pages of one print job
#![allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap, clippy::cast_sign_loss, clippy::cast_precision_loss)]
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};

use crate::doc::{Kind, engine};
use crate::i18n::tr;

/// Paper sizes in points (portrait), by the names CUPS drivers use; anything else is laid out on A4
const PAPERS: [(&str, f32, f32); 10] = [
    ("A4", 595.0, 842.0),
    ("A3", 842.0, 1191.0),
    ("A5", 420.0, 595.0),
    ("Letter", 612.0, 792.0),
    ("Legal", 612.0, 1008.0),
    ("Executive", 522.0, 756.0),
    ("B5", 499.0, 709.0),
    ("B5jis", 516.0, 729.0),
    ("iso_a4_210x297mm", 595.0, 842.0),
    ("na_letter_8.5x11in", 612.0, 792.0),
];

// The option keys a driver may use for the same thing (PPD names first, then IPP)
const PAPER_KEYS: [&str; 2] = ["PageSize", "media"];
const COLOUR_KEYS: [&str; 4] = ["ColorModel", "ColorMode", "print-color-mode", "ColorModeSelect"];
const DUPLEX_KEYS: [&str; 2] = ["Duplex", "sides"];

/// Size of a page of `paper` in points, turned for landscape
pub fn paper_size(paper: &str, landscape: bool) -> (f32, f32) {
    let (_, w, h) = PAPERS.iter().find(|p| p.0.eq_ignore_ascii_case(paper)).copied().unwrap_or(PAPERS[0]);
    if landscape { (h, w) } else { (w, h) }
}

fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).env("LC_ALL", "C").stdin(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// One option of `lpoptions -l`: "Key/Label: one *two three" -> (key, choices, default)
fn parse_option(line: &str) -> Option<(String, Vec<String>, String)> {
    let (head, values) = line.split_once(':')?;
    let key = head.split('/').next()?.trim().to_string();
    let mut default = String::new();
    let choices = values
        .split_whitespace()
        .map(|v| match v.strip_prefix('*') {
            Some(d) => {
                default = d.to_string();
                d.to_string()
            }
            None => v.to_string(),
        })
        .collect::<Vec<_>>();
    if default.is_empty() {
        default.clone_from(choices.first()?);
    }
    Some((key, choices, default))
}

fn find<'a>(options: &'a [(String, Vec<String>, String)], keys: &[&str]) -> Option<&'a (String, Vec<String>, String)> {
    keys.iter().find_map(|k| options.iter().find(|o| o.0 == *k))
}

fn grey(value: &str) -> bool {
    let v = value.to_ascii_lowercase();
    ["gray", "grey", "mono", "black"].iter().any(|g| v.contains(g))
}

fn paper_label(value: &str) -> String {
    match value {
        "Letter" | "na_letter_8.5x11in" => "US Letter".into(),
        "Legal" | "na_legal_8.5x14in" => "US Legal".into(),
        "iso_a4_210x297mm" => "A4".into(),
        "iso_a5_148x210mm" => "A5".into(),
        "iso_a3_297x420mm" => "A3".into(),
        "B5jis" => "B5 (JIS)".into(),
        v => v.strip_prefix("Env").map_or_else(|| v.to_string(), |e| format!("{} {e}", tr("Envelope"))),
    }
}

/// What a printer's driver offers, from the lines of `lpoptions -p NAME -l`: paper, colour, two-sided (null when it
/// cannot)
pub fn options_of(listing: &str) -> Value {
    let options = listing.lines().filter_map(parse_option).collect::<Vec<_>>();
    let paper = find(&options, &PAPER_KEYS).map(|(key, choices, default)| {
        let list = choices
            .iter()
            .filter(|c| !c.starts_with("Custom"))
            .map(|c| json!({ "value": c, "label": paper_label(c) }))
            .collect::<Vec<_>>();
        json!({ "key": key, "choices": list, "default": default })
    });
    let colour = find(&options, &COLOUR_KEYS).and_then(|(key, choices, default)| {
        let g = choices.iter().find(|c| grey(c))?;
        let c = choices.iter().find(|c| !grey(c))?;
        Some(json!({ "key": key, "colour": c, "grey": g, "default": if grey(default) { "grey" } else { "colour" } }))
    });
    let duplex = find(&options, &DUPLEX_KEYS).and_then(|(key, choices, default)| {
        let pick = |names: &[&str]| choices.iter().find(|c| names.iter().any(|n| c.eq_ignore_ascii_case(n))).cloned();
        let off = pick(&["None", "one-sided"])?;
        let long = pick(&["DuplexNoTumble", "two-sided-long-edge"])?;
        let short = pick(&["DuplexTumble", "two-sided-short-edge"]).unwrap_or_default();
        let current = if *default == long {
            "long"
        } else if *default == short && !short.is_empty() {
            "short"
        } else {
            "off"
        };
        Some(json!({ "key": key, "off": off, "long": long, "short": short, "default": current }))
    });
    json!({ "paper": paper, "colour": colour, "duplex": duplex })
}

/// State of each printer from `lpstat -p`: "idle", "printing", "stopped"
fn states(listing: &str) -> Vec<(String, &'static str)> {
    listing
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("printer ")?;
            let (name, what) = rest.split_once(' ')?;
            let state = if what.contains("disabled") {
                "stopped"
            } else if what.contains("printing") {
                "printing"
            } else {
                "idle"
            };
            Some((name.to_string(), state))
        })
        .collect()
}

/// The printers as JSON: {cups, printers: [{name, default, state, paper, colour, duplex}]}, the default one first
pub fn printers() -> Value {
    if !crate::files::program_exists("lp") {
        return json!({ "cups": false, "printers": [] });
    }
    let names = run("lpstat", &["-e"]).unwrap_or_default();
    let default = run("lpstat", &["-d"]).and_then(|d| d.split_once(':').map(|(_, n)| n.trim().to_string())).unwrap_or_default();
    let states = states(&run("lpstat", &["-p"]).unwrap_or_default());
    let mut list = names
        .lines()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|name| {
            let mut p = options_of(&run("lpoptions", &["-p", name, "-l"]).unwrap_or_default());
            p["name"] = json!(name);
            p["default"] = json!(name == default);
            p["state"] = json!(states.iter().find(|s| s.0 == name).map_or("idle", |s| s.1));
            p
        })
        .collect::<Vec<_>>();
    list.sort_by_key(|p| !p["default"].as_bool().unwrap_or(false));
    json!({ "cups": true, "printers": list })
}

/// "1-3, 5" -> "1-3,5"; None when it is not a list of pages and ranges
pub fn page_ranges(text: &str) -> Option<String> {
    let s: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let ok = !s.is_empty()
        && s.split(',').all(|part| {
            let mut bounds = part.splitn(2, '-');
            let a = bounds.next().unwrap_or("");
            let b = bounds.next();
            let num = |x: &str| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit()) && x.parse::<u32>().is_ok_and(|n| n > 0);
            num(a) && b.is_none_or(|b| num(b) && b.parse::<u32>().unwrap_or(0) >= a.parse::<u32>().unwrap_or(0))
        });
    ok.then_some(s)
}

/// The arguments of `lp` for a job: {printer, copies, pages, title, options: {KEY: VALUE}}
pub fn lp_args(job: &Value, pdf: &str) -> Result<Vec<String>, String> {
    let printer = job["printer"].as_str().filter(|p| !p.is_empty()).ok_or_else(|| tr("Choose a printer").to_string())?;
    let copies = job["copies"].as_i64().unwrap_or(1).clamp(1, 999);
    let mut args = vec!["-d".to_string(), printer.to_string(), "-n".into(), copies.to_string()];
    if copies > 1 {
        args.extend(["-o".into(), "collate=true".into()]);
    }
    if let Some(pages) = job["pages"].as_str().filter(|p| !p.trim().is_empty()) {
        args.extend(["-P".into(), page_ranges(pages).ok_or_else(|| tr("Pages: write them like 1-3, 5").to_string())?]);
    }
    if let Some(title) = job["title"].as_str().filter(|t| !t.is_empty()) {
        args.extend(["-t".into(), title.to_string()]);
    }
    if let Some(options) = job["options"].as_object() {
        let mut keys = options.keys().collect::<Vec<_>>();
        keys.sort();
        for k in keys {
            if let Some(v) = options[k].as_str().filter(|v| !v.is_empty()) {
                if !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') || v.contains(char::is_whitespace) {
                    continue;
                }
                args.extend(["-o".into(), format!("{k}={v}")]);
            }
        }
    }
    args.extend(["--".into(), pdf.to_string()]);
    Ok(args)
}

/// Sends the PDF: Ok(job id, e.g. "Dell-42"), Err with what `lp` said
pub fn send(job: &Value, pdf: &str) -> Result<String, String> {
    if !crate::files::program_exists("lp") {
        return Err(tr("Printing needs CUPS (the lp command)").to_string());
    }
    let out = Command::new("lp")
        .args(lp_args(job, pdf)?)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let said = String::from_utf8_lossy(&out.stdout);
    Ok(said.split_whitespace().skip_while(|w| *w != "is").nth(1).unwrap_or_default().to_string())
}

/// `fili-preview print [--title TITLE] [--app APP_ID] [--remove] FILE...`: the job the Print panel opens with, as JSON
/// {path, title, app, remove} (+ paths when there are several files). --remove: the file was written only to be printed (fili-print), Épreuve removes it once
/// printed or cancelled.
pub fn job_from_args(args: &[String]) -> Result<Value, String> {
    let (mut title, mut app, mut remove, mut paths) = (String::new(), String::new(), false, Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--title" => title = it.next().cloned().ok_or("--title needs a text")?,
            "--app" => app = it.next().cloned().ok_or("--app needs an app id")?,
            "--remove" => remove = true,
            f if f.starts_with("--") => return Err(format!("unknown option {f}")),
            f => paths.push(f.to_string()),
        }
    }
    if paths.is_empty() {
        return Err("usage: fili-preview print [--title TITLE] [--app APP_ID] [--remove] FILE...".into());
    }
    let paths = crate::files_of(&paths);
    if let Some(missing) = paths.iter().find(|p| !Path::new(p).is_file()) {
        return Err(format!("no such file: {missing}"));
    }
    let name = |p: &str| Path::new(p).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if title.is_empty() {
        title = name(&paths[0]);
        if paths.len() > 1 {
            title = format!("{title} +{}", paths.len() - 1);
        }
    }
    // Several files make one job: one panel, one printer choice, the files one after the other on the paper
    let mut job = json!({ "path": paths[0], "title": title, "app": app, "remove": remove });
    if paths.len() > 1 {
        job["paths"] = json!(paths);
    }
    Ok(job)
}

/// A file handed with --remove is removed only from the folders print files are written in (never a user's file by mistake)
pub fn discard(path: &str) {
    let p = Path::new(path);
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from);
    let places = [runtime.map(|r| r.join("filigrane/print")), Some(crate::bridge::app_state_dir().join("tmp"))];
    if places.iter().flatten().any(|d| p.starts_with(d)) && !path.contains("/../") {
        let _ = std::fs::remove_file(p);
    }
}

static NEXT: AtomicU32 = AtomicU32::new(0);

/// A file to print as a PDF laid out on `paper` (`landscape` turned): a PDF stays as it is (Ok(None)); HTML, EPUB and the
/// other reflowable documents are laid out on the page; text, Markdown, code and tables like Épreuve prints them;
/// pictures fill one page. Ok(Some(dest)) once written.
pub fn prepare(path: &Path, paper: &str, landscape: bool, dest: &str) -> Result<Option<String>, String> {
    let kind = crate::doc::kind_of(path).ok_or_else(|| tr("Épreuve cannot show this kind of file").to_string())?;
    let is_pdf = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
    if kind == Kind::Paged && is_pdf {
        return Ok(None);
    }
    let (w, h) = paper_size(paper, landscape);
    match kind {
        Kind::Paged => paged_pdf(path, (w, h, crate::printable::PAGE.2), dest),
        Kind::Image => picture_pdf(path, dest),
        _ => {
            // A web page (what the applications hand over) is laid out as such; any other text first becomes a page
            let is_html = path.extension().is_some_and(|e| ["html", "htm", "xhtml"].iter().any(|x| e.eq_ignore_ascii_case(x)));
            let html = if is_html {
                std::fs::read_to_string(path).map_err(|e| e.to_string())?
            } else {
                let content = crate::text::load(path, kind)?;
                crate::printable::html(kind, &content, path)?
            };
            html_pdf(&html, path, (w, h, crate::printable::PAGE.2), dest)
        }
    }
    .map(|()| Some(dest.to_string()))
}

/// A document of its own pages (EPUB, XPS, CBZ...) laid out on `page` (width, height, body size) and written as a PDF
pub fn paged_pdf(path: &Path, page: (f32, f32, f32), dest: &str) -> Result<(), String> {
    let (file, dest) = (path.display().to_string(), dest.to_string());
    let id = u32::MAX / 2 + NEXT.fetch_add(1, Ordering::Relaxed);
    engine::call(move |mu| {
        mu.open(id, &file)?;
        let r = mu.relayout(id, page.0, page.1, page.2).and_then(|()| mu.write_pdf(id, &dest));
        mu.close(id);
        r
    })
}

/// An HTML page (text, Markdown, code, table, font specimen: see `printable::html`) laid out on `page` and written as a PDF;
/// what it links to (pictures, the font of a specimen) is read from the folder of `source`
pub fn html_pdf(html: &str, source: &Path, page: (f32, f32, f32), dest: &str) -> Result<(), String> {
    let dir = source.parent().filter(|p| !p.as_os_str().is_empty()).map_or_else(|| ".".to_string(), |p| p.display().to_string());
    let (html, dest) = (html.to_string(), dest.to_string());
    let id = u32::MAX / 2 + NEXT.fetch_add(1, Ordering::Relaxed);
    engine::call(move |mu| {
        mu.open_html(id, &html, &dir, page)?;
        let r = mu.write_pdf(id, &dest);
        mu.close(id);
        r
    })
}

/// A picture as a one-page PDF. `MuPDF` reads PNG, JPEG, GIF, TIFF, BMP, SVG...; the others are decoded here (WebP, ICO by the
/// image crate, a RAW photo by the JPEG it carries, AVIF / HEIC / JPEG XL by the image plugins of Qt) and handed over as PNG.
pub fn picture_pdf(path: &Path, dest: &str) -> Result<(), String> {
    let write = |file: String| {
        let dest = dest.to_string();
        let id = u32::MAX / 2 + NEXT.fetch_add(1, Ordering::Relaxed);
        engine::call(move |mu| {
            mu.open(id, &file)?;
            let r = mu.write_pdf(id, &dest);
            mu.close(id);
            r
        })
    };
    let raw = crate::imageops::is_raw(path);
    if !raw && write(path.display().to_string()).is_ok() {
        return Ok(());
    }
    let tmp =
        std::env::temp_dir().join(format!("fili-preview-{}-{}.png", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let decoded = if raw {
        std::fs::read(path)
            .ok()
            .and_then(|data| crate::imageops::biggest_jpeg(&data).and_then(|(jpeg, _, _)| image::load_from_memory(jpeg).ok()))
            .ok_or(())
    } else {
        crate::imageops::load(path).or_else(|_| crate::imageops::load_with_qt(path)).map_err(|_| ())
    };
    let r = decoded
        .map_err(|()| tr("Épreuve cannot read this picture to lay it out on a page").to_string())
        .and_then(|img| crate::imageops::save(&img, &tmp))
        .and_then(|()| write(tmp.display().to_string()));
    let _ = std::fs::remove_file(&tmp);
    r
}

/// Several files as one PDF, one after the other (each laid out like `prepare` does): the first PDF opened, the pages of the
/// others copied after them. A single file goes through `prepare` unchanged.
pub fn prepare_all(paths: &[std::path::PathBuf], paper: &str, landscape: bool, dest: &str) -> Result<Option<String>, String> {
    if let [one] = paths {
        return prepare(one, paper, landscape, dest);
    }
    let mut pieces: Vec<(String, bool)> = Vec::new();
    let made = (|| {
        for (i, p) in paths.iter().enumerate() {
            let piece = format!("{dest}.{i}.pdf");
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            match prepare(p, paper, landscape, &piece).map_err(|e| format!("{name}: {e}"))? {
                Some(pdf) => pieces.push((pdf, true)),
                None => pieces.push((p.display().to_string(), false)),
            }
        }
        // Copies for the MuPDF worker: `pieces` still lists the temporary files removed afterwards
        let (first, rest) = (pieces[0].0.clone(), pieces[1..].iter().map(|(p, _)| p.clone()).collect::<Vec<_>>());
        let id = u32::MAX / 2 + NEXT.fetch_add(1, Ordering::Relaxed);
        let out = dest.to_string();
        engine::call(move |mu| {
            mu.open(id, &first)?;
            let r = (|| {
                for (k, other) in rest.iter().enumerate() {
                    let tmp = id - 1 - k as u32;
                    mu.open(tmp, other)?;
                    let n = mu.count(tmp);
                    let copied = n.and_then(|n| (0..n).try_for_each(|i| mu.copy_page(id, -1, tmp, i)));
                    mu.close(tmp);
                    copied?;
                }
                mu.write_pdf(id, &out)
            })();
            mu.close(id);
            r.map(|()| out)
        })
    })();
    for (p, ours) in &pieces {
        if *ours {
            let _ = std::fs::remove_file(p);
        }
    }
    made.map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DELL: &str = "Quality/Printing Quality: draft *normal\n\
ColorMode/Color Mode: Color *Monochrome\n\
PageSize/Page Size: Custom.WIDTHxHEIGHT Letter *A4 B5jis Env10\n\
Copies/Copies: *1 2 3\n";

    const IPP: &str = "PageSize/Media Size: *iso_a4_210x297mm na_letter_8.5x11in\n\
sides/2-Sided Printing: *one-sided two-sided-long-edge two-sided-short-edge\n\
print-color-mode/Color Mode: monochrome *color\n";

    #[test]
    fn reads_a_ppd_driver() {
        let o = options_of(DELL);
        assert_eq!(o["paper"]["key"], "PageSize");
        assert_eq!(o["paper"]["default"], "A4");
        let labels: Vec<_> =
            o["paper"]["choices"].as_array().unwrap().iter().map(|c| c["label"].as_str().unwrap().to_string()).collect();
        assert_eq!(labels, ["US Letter", "A4", "B5 (JIS)", "Envelope 10"]);
        assert_eq!(o["colour"], json!({ "key": "ColorMode", "colour": "Color", "grey": "Monochrome", "default": "grey" }));
        assert!(o["duplex"].is_null());
    }

    #[test]
    fn reads_a_driverless_printer() {
        let o = options_of(IPP);
        assert_eq!(o["duplex"]["key"], "sides");
        assert_eq!(o["duplex"]["long"], "two-sided-long-edge");
        assert_eq!(o["duplex"]["default"], "off");
        assert_eq!(o["colour"]["default"], "colour");
        assert_eq!(o["colour"]["grey"], "monochrome");
        assert_eq!(paper_size("iso_a4_210x297mm", true), (842.0, 595.0));
        assert_eq!(paper_size("Unknown", false), (595.0, 842.0));
    }

    #[test]
    fn printer_states() {
        let s =
            states("printer A is idle.  enabled since x\nprinter B disabled since y -\nprinter C now printing C-3.  enabled\n");
        assert_eq!(s, [("A".to_string(), "idle"), ("B".to_string(), "stopped"), ("C".to_string(), "printing")]);
    }

    #[test]
    fn pages() {
        assert_eq!(page_ranges(" 1-3, 5 ").as_deref(), Some("1-3,5"));
        for bad in ["", "0", "3-1", "a", "1--2", "1,", "-2"] {
            assert_eq!(page_ranges(bad), None, "{bad}");
        }
    }

    #[test]
    fn job_arguments() {
        let dir = std::env::temp_dir().join(format!("ep-print-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("mail.html");
        std::fs::write(&f, "<p>x</p>").unwrap();
        let a = |v: &[&str]| v.iter().map(std::string::ToString::to_string).collect::<Vec<_>>();
        let j = job_from_args(&a(&["--title", "Hello", "--app", "fili-mail", "--remove", f.to_str().unwrap()])).unwrap();
        assert_eq!(j, json!({ "path": f.to_str().unwrap(), "title": "Hello", "app": "fili-mail", "remove": true }));
        // Several files: one job, the first as `path`, all in `paths`, the title says how many more
        let g = dir.join("b.html");
        std::fs::write(&g, "<p>y</p>").unwrap();
        let many = job_from_args(&a(&["--app", "fili-file", f.to_str().unwrap(), g.to_str().unwrap()])).unwrap();
        assert_eq!(many["path"], f.to_str().unwrap());
        assert_eq!(many["paths"], json!([f.to_str().unwrap(), g.to_str().unwrap()]));
        assert_eq!(many["title"], "mail.html +1");
        assert!(job_from_args(&a(&[f.to_str().unwrap(), "/nope/x.pdf"])).is_err());
        assert!(job_from_args(&a(&["--title", "x"])).is_err());
        assert_eq!(job_from_args(&a(&[f.to_str().unwrap()])).unwrap()["title"], "mail.html");
        assert!(job_from_args(&a(&["--title"])).is_err());
        assert!(job_from_args(&a(&["/nope/x.pdf"])).is_err());
        // Not a print folder: kept
        discard(f.to_str().unwrap());
        assert!(f.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn several_files_make_one_pdf_in_order() {
        let dir = std::env::temp_dir().join(format!("ep-merge-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (dir.join("a.html"), dir.join("b.html"));
        std::fs::write(&a, "<p>first</p>").unwrap();
        std::fs::write(&b, "<p>second</p>").unwrap();
        let pages = |files: &[std::path::PathBuf], name: &str| -> i32 {
            let out = dir.join(name).display().to_string();
            prepare_all(files, "A4", false, &out).unwrap().unwrap();
            engine::call(move |mu| {
                mu.open(7, &out)?;
                let n = mu.count(7);
                mu.close(7);
                n
            })
            .unwrap()
        };
        assert_eq!(pages(std::slice::from_ref(&a), "one.pdf"), 1);
        assert_eq!(pages(&[a, b], "two.pdf"), 2);
        // No piece is left behind
        assert!(std::fs::read_dir(&dir).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().contains(".0.pdf")));
        std::fs::remove_dir_all(dir).unwrap();
    }

    // Every kind of file Épreuve opens is laid out as a PDF of at least one page (Print, Export as PDF)
    #[test]
    fn every_kind_becomes_a_pdf() {
        use image::ImageFormat as F;
        let dir = std::env::temp_dir().join(format!("ep-kinds-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let picture = |format| {
            let mut b = Vec::new();
            image::RgbImage::from_pixel(4, 3, image::Rgb([200, 10, 10]))
                .write_to(&mut std::io::Cursor::new(&mut b), format)
                .unwrap();
            b
        };
        let mut files: Vec<(&str, Vec<u8>)> = vec![
            ("notes.txt", b"Hello\tworld\n<not a tag> & more\n".to_vec()),
            ("app.log", b"\x1b[31mred\x1b[0m line\n".to_vec()),
            ("README", b"no extension, plain text\n".to_vec()),
            ("empty.txt", Vec::new()),
            ("doc.md", b"# Title\n\n- [x] done\n".to_vec()),
            ("main.rs", b"fn main() { println!(\"hi\"); }\n".to_vec()),
            ("data.csv", b"a,b\n1,2\n".to_vec()),
            ("page.html", b"<h1>Page</h1><p>x</p>".to_vec()),
            ("picture.png", picture(F::Png)),
            ("photo.jpg", picture(F::Jpeg)),
            ("anim.gif", picture(F::Gif)),
            ("picture.webp", picture(F::WebP)),
            ("scan.tiff", picture(F::Tiff)),
            ("old.bmp", picture(F::Bmp)),
            ("favicon.ico", picture(F::Ico)),
            (
                "drawing.svg",
                br#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="20" height="10"/></svg>"#
                    .to_vec(),
            ),
            ("font.ttf", std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/Jost-Variable.ttf")).unwrap()),
        ];
        files.push(("comic.cbz", cbz(&picture(F::Png))));
        for (name, bytes) in files {
            let f = dir.join(name);
            std::fs::write(&f, bytes).unwrap();
            let out = dir.join(format!("{name}.pdf")).display().to_string();
            let written = prepare(&f, "A4", false, &out).unwrap_or_else(|e| panic!("{name}: {e}")).expect(name);
            let n = engine::call(move |mu| {
                mu.open(9, &written)?;
                let n = mu.count(9);
                mu.close(9);
                n
            });
            assert!(n.as_ref().is_ok_and(|n| *n >= 1), "{name}: {n:?}");
        }
        // A picture nothing here can read is refused with a reason, not a blank page
        let bad = dir.join("broken.avif");
        std::fs::write(&bad, b"not a picture").unwrap();
        let e = prepare(&bad, "A4", false, &dir.join("bad.pdf").display().to_string()).unwrap_err();
        assert_eq!(e, tr("Épreuve cannot read this picture to lay it out on a page"));
        // A file with no folder of its own (a relative name) is laid out too
        let html = crate::printable::html(Kind::Text, "x", Path::new("relative.txt")).unwrap();
        html_pdf(&html, Path::new("relative.txt"), crate::printable::PAGE, &dir.join("rel.pdf").display().to_string()).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }

    // A comic book: a ZIP of pictures (stored, no compression)
    fn cbz(png: &[u8]) -> Vec<u8> {
        let crc = {
            let mut c = !0u32;
            for &b in png {
                c ^= u32::from(b);
                for _ in 0..8 {
                    c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
                }
            }
            !c
        };
        let (name, len) = (b"1.png", png.len() as u32);
        let mut z = Vec::new();
        let local = |z: &mut Vec<u8>, sig: u32| z.extend_from_slice(&sig.to_le_bytes());
        local(&mut z, 0x0403_4b50);
        for v in [20u16, 0, 0, 0, 0] {
            z.extend_from_slice(&v.to_le_bytes());
        }
        for v in [crc, len, len] {
            z.extend_from_slice(&v.to_le_bytes());
        }
        z.extend_from_slice(&(name.len() as u16).to_le_bytes());
        z.extend_from_slice(&0u16.to_le_bytes());
        z.extend_from_slice(name);
        z.extend_from_slice(png);
        let central = z.len() as u32;
        local(&mut z, 0x0201_4b50);
        for v in [20u16, 20, 0, 0, 0, 0] {
            z.extend_from_slice(&v.to_le_bytes());
        }
        for v in [crc, len, len] {
            z.extend_from_slice(&v.to_le_bytes());
        }
        for v in [name.len() as u16, 0, 0, 0, 0] {
            z.extend_from_slice(&v.to_le_bytes());
        }
        z.extend_from_slice(&0u32.to_le_bytes());
        z.extend_from_slice(&0u32.to_le_bytes());
        z.extend_from_slice(name);
        let size = z.len() as u32 - central;
        local(&mut z, 0x0605_4b50);
        for v in [0u16, 0, 1, 1] {
            z.extend_from_slice(&v.to_le_bytes());
        }
        for v in [size, central] {
            z.extend_from_slice(&v.to_le_bytes());
        }
        z.extend_from_slice(&0u16.to_le_bytes());
        z
    }

    #[test]
    fn kinds_by_name() {
        for k in [Kind::Paged, Kind::Image, Kind::Text, Kind::Markdown, Kind::Code, Kind::Table, Kind::Font] {
            assert_eq!(Kind::from_name(k.name()), Some(k));
        }
        assert_eq!(Kind::from_name(""), None);
    }

    #[test]
    fn lp_arguments() {
        let job = json!({ "printer": "Dell", "copies": 2, "pages": "1-2", "title": "Note",
            "options": { "PageSize": "A4", "ColorMode": "Monochrome", "bad key": "x", "Duplex": "" } });
        assert_eq!(
            lp_args(&job, "/t/a.pdf").unwrap().join(" "),
            "-d Dell -n 2 -o collate=true -P 1-2 -t Note -o ColorMode=Monochrome -o PageSize=A4 -- /t/a.pdf"
        );
        assert!(lp_args(&json!({ "printer": "" }), "a").is_err());
        assert!(lp_args(&json!({ "printer": "D", "pages": "x" }), "a").is_err());
    }
}
