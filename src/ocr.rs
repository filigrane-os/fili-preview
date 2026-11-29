// Recognise Text: a scanned PDF or a picture becomes a PDF whose text can be searched, selected and copied. Each page without
// text is rendered at 300 dpi and read by tesseract (an optional package: nothing runs unless asked), which writes the page with
// its text as an invisible layer; a page that already has text is kept as it is. The pages are put together into one PDF. Runs
// on a thread with a MuPDF context of its own, page by page, and can be stopped.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::doc::mupdf::Mu;

/// The tesseract program (Void calls it tesseract-ocr)
pub fn program() -> Option<&'static str> {
    ["tesseract", "tesseract-ocr"].into_iter().find(|p| crate::files::program_exists(p))
}

/// Languages tesseract has data for (osd, the script detection, is not one)
pub fn languages() -> Vec<String> {
    let Some(p) = program() else { return Vec::new() };
    let Ok(out) = Command::new(p).arg("--list-langs").stdin(Stdio::null()).output() else { return Vec::new() };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .skip(1)
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && l != "osd" && !l.contains(' '))
        .collect()
}

/// The languages to read with by default: the user's (from LANG) then English, among those available
pub fn default_languages(available: &[String], lang_env: &str) -> String {
    let code = match lang_env.get(..2).unwrap_or("") {
        "fr" => "fra",
        "de" => "deu",
        "es" => "spa",
        "it" => "ita",
        "pt" => "por",
        "nl" => "nld",
        "pl" => "pol",
        "sv" => "swe",
        "da" => "dan",
        "fi" => "fin",
        "cs" => "ces",
        "ru" => "rus",
        "uk" => "ukr",
        "ja" => "jpn",
        "zh" => "chi_sim",
        _ => "eng",
    };
    let mut v: Vec<&str> = Vec::new();
    for c in [code, "eng"] {
        if available.iter().any(|a| a == c) && !v.contains(&c) {
            v.push(c);
        }
    }
    if v.is_empty() {
        if let Some(a) = available.first() {
            v.push(a);
        }
    }
    v.join("+")
}

/// Pages with at least this many characters already have a text layer: kept as they are
const HAS_TEXT: usize = 20;

/// What a recognition gave: the PDF written, how many pages were read by tesseract and how many already had text
#[derive(Debug)]
pub struct Outcome {
    pub path: PathBuf,
    pub read: usize,
    pub kept: usize,
}

/// Recognises the text of `src` (a PDF without encryption, or a picture) with tesseract in `langs` ("fra+eng"), into
/// `dir`/recognised.pdf. `progress(page, count)` before each page; `go_on()` between pages (false stops).
pub fn recognise(
    src: &Path,
    langs: &str,
    dir: &Path,
    progress: &dyn Fn(usize, usize),
    go_on: &dyn Fn() -> bool,
) -> Result<Outcome, String> {
    let tess =
        program().ok_or_else(|| crate::i18n::tr("Recognising text needs tesseract (package tesseract-ocr)").to_string())?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut mu = Mu::new()?;
    let s = |p: &Path| p.display().to_string();
    mu.open(1, &s(src))?;
    let count = mu.count(1)?.max(0) as usize;
    mu.new_pdf(2)?;
    let (mut read, mut kept) = (0, 0);
    for page in 0..count {
        if !go_on() {
            return Err("stopped".into());
        }
        progress(page, count);
        let chars = mu.chars(1, page as i32).unwrap_or_default();
        if chars.iter().filter(|c| !c.c.is_whitespace()).count() >= HAS_TEXT {
            // Already text: the page as it is (grafted from a PDF, redrawn from anything else)
            mu.copy_page(2, -1, 1, page as i32)?;
            kept += 1;
            continue;
        }
        // 300 dots per inch, as a JPEG (tesseract keeps it as it is inside the page it writes)
        let px = mu.render(1, page as i32, 300.0 / 72.0, None)?;
        let rgba = image::RgbaImage::from_raw(px.w as u32, px.h as u32, px.data).ok_or("bad rendering")?;
        let jpg = dir.join(format!("page-{page}.jpg"));
        image::DynamicImage::ImageRgba8(rgba)
            .to_rgb8()
            .write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(
                std::io::BufWriter::new(std::fs::File::create(&jpg).map_err(|e| e.to_string())?),
                85,
            ))
            .map_err(|e| e.to_string())?;
        let base = dir.join(format!("page-{page}"));
        let out = Command::new(tess)
            .arg(&jpg)
            .arg(&base)
            .args(["-l", langs, "--dpi", "300", "pdf"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&jpg);
        let page_pdf = base.with_extension("pdf");
        if !out.status.success() || !page_pdf.exists() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!("tesseract: {}", err.lines().last().unwrap_or("failed")));
        }
        mu.open(3, &s(&page_pdf))?;
        mu.copy_page(2, -1, 3, 0)?;
        mu.close(3);
        let _ = std::fs::remove_file(&page_pdf);
        read += 1;
    }
    let path = dir.join("recognised.pdf");
    mu.save_pdf(2, &s(&path), true, false)?;
    Ok(Outcome { path, read, kept })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_languages_follow_the_locale() {
        let av: Vec<String> = ["eng", "fra"].iter().map(|s| s.to_string()).collect();
        assert_eq!(default_languages(&av, "fr_FR.UTF-8"), "fra+eng");
        assert_eq!(default_languages(&av, "en_GB.UTF-8"), "eng");
        assert_eq!(default_languages(&av, "de_DE.UTF-8"), "eng");
        assert_eq!(default_languages(&["deu".to_string()], "C"), "deu");
        assert_eq!(default_languages(&[], "C"), "");
    }

    /// A picture of printed words becomes a PDF whose text says them (needs tesseract with English: skipped without)
    #[test]
    fn a_picture_of_text_is_read() {
        if program().is_none() || !languages().iter().any(|l| l == "eng") {
            return;
        }
        let dir = std::env::temp_dir().join(format!("epreuve-ocr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // A PDF of big text, rendered to a picture: a scan without text layer
        let mut mu = Mu::new().unwrap();
        let html = dir.join("t.xhtml");
        std::fs::write(&html, "<html><body><p style='font-size:40pt'>Hello scanned world</p></body></html>").unwrap();
        mu.open(1, &html.display().to_string()).unwrap();
        let px = mu.render(1, 0, 2.0, None).unwrap();
        let png = dir.join("scan.png");
        image::RgbaImage::from_raw(px.w as u32, px.h as u32, px.data).unwrap().save(&png).unwrap();
        drop(mu);
        let o = recognise(&png, "eng", &dir.join("work"), &|_, _| {}, &|| true).unwrap();
        assert_eq!((o.read, o.kept), (1, 0));
        let mut mu = Mu::new().unwrap();
        mu.open(1, &o.path.display().to_string()).unwrap();
        let chars = mu.chars(1, 0).unwrap();
        let text: String = chars.iter().map(|c| c.c).collect();
        assert!(text.contains("Hello") && text.contains("world"), "{text}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
