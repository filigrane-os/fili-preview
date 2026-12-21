// "Reduce File Size": a copy of a PDF or a picture under a size the user gives (the limit of a mail or a form), the size shown
// before anything is saved. A PDF goes down a ladder of steps (lossless clean-up first, then its pictures brought to fewer dots
// per inch and recompressed as JPEG, its fonts subset) until one fits; a picture is recompressed as JPEG at a lower quality,
// then made smaller. Every step is written to a folder of Épreuve's state; the window keeps the one that fits.
// Size estimates: byte counts and qualities as f64 and back, bounded by the file size and 0..100
#![allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap, clippy::cast_sign_loss, clippy::cast_precision_loss)]
use std::path::{Path, PathBuf};

use crate::doc::mupdf::Mu;
use crate::i18n::tr;

/// What a reduction gave: the file written, its size, whether it is under the target, and how (for the dialog)
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub path: PathBuf,
    pub size: u64,
    pub reached: bool,
    pub detail: String,
    /// Extension of the result ("pdf", "jpg", "png"): a picture may change format
    pub ext: String,
}

/// The ladder of a PDF: dots per inch of its pictures (0: lossless clean-up only), JPEG quality, and whether pictures stored
/// losslessly (screenshots, scans in PNG) become JPEG too
const PDF_STEPS: [(i32, i32, bool); 7] =
    [(0, 0, false), (300, 85, false), (200, 80, false), (150, 75, true), (120, 65, true), (96, 50, true), (72, 40, true)];

/// Size in megabytes as the dialog shows it (1 MB = 1,000,000 bytes, like the limits of mail services)
pub fn megabytes(bytes: u64) -> String {
    let mb = bytes as f64 / 1e6;
    if mb >= 10.0 {
        format!("{mb:.0} MB")
    } else if mb >= 0.1 {
        format!("{mb:.1} MB")
    } else {
        format!("{:.0} kB", bytes as f64 / 1e3)
    }
}

fn size_of(p: &Path) -> u64 {
    std::fs::metadata(p).map_or(u64::MAX, |m| m.len())
}

/// Reduces the PDF file `src` (unencrypted) under `target` bytes, the steps written into `dir`; `go_on` is asked between two
/// steps (a newer reduction stops this one). The smallest result when none fits.
pub fn pdf(src: &Path, target: u64, dir: &Path, go_on: &dyn Fn() -> bool) -> Result<Outcome, String> {
    let mut mu = Mu::new()?;
    let mut best: Option<Outcome> = None;
    for (i, &(dpi, quality, lossy_all)) in PDF_STEPS.iter().enumerate() {
        if !go_on() {
            return Err("stopped".into());
        }
        let dest = dir.join(format!("step-{i}.pdf"));
        let s = |p: &Path| p.display().to_string();
        if let Err(e) = mu.reduce_pdf(&s(src), &s(&dest), dpi, quality, lossy_all) {
            log::warn!("reduce step {i} ({dpi} dpi, quality {quality}): {e}");
            if best.is_none() && i + 1 == PDF_STEPS.len() {
                return Err(e);
            }
            continue;
        }
        let size = size_of(&dest);
        let detail = if dpi == 0 {
            tr("lossless: unused objects dropped, everything compressed").to_string()
        } else {
            tr("pictures at %1 dpi, JPEG quality %2, fonts subset")
                .replace("%1", &dpi.to_string())
                .replace("%2", &quality.to_string())
        };
        let o = Outcome { path: dest, size, reached: size <= target, detail, ext: "pdf".into() };
        if best.as_ref().is_none_or(|b| o.size < b.size) {
            if let Some(old) = best.replace(o) {
                let _ = std::fs::remove_file(old.path);
            }
        } else {
            let _ = std::fs::remove_file(&o.path);
        }
        if best.as_ref().is_some_and(|b| b.reached) {
            break;
        }
    }
    best.ok_or_else(|| tr("This PDF could not be reduced").to_string())
}

fn encode(img: &image::DynamicImage, jpeg_quality: Option<u8>) -> Result<Vec<u8>, String> {
    let mut out = std::io::Cursor::new(Vec::new());
    if let Some(q) = jpeg_quality {
        let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, q);
        img.to_rgb8().write_with_encoder(enc).map_err(|e| e.to_string())?;
    } else {
        let enc = image::codecs::png::PngEncoder::new_with_quality(
            &mut out,
            image::codecs::png::CompressionType::Best,
            image::codecs::png::FilterType::Adaptive,
        );
        img.write_with_encoder(enc).map_err(|e| e.to_string())?;
    }
    Ok(out.into_inner())
}

/// Whether a pixel of the picture is not fully opaque (its transparency must survive: PNG, not JPEG)
fn transparent(img: &image::DynamicImage) -> bool {
    img.color().has_alpha() && img.to_rgba8().pixels().any(|p| p.0[3] < 255)
}

/// Reduces the picture `src` under `target` bytes into `dir`: JPEG at a falling quality, then smaller (a picture with
/// transparency stays PNG and only gets smaller)
pub fn picture(src: &Path, target: u64, dir: &Path, go_on: &dyn Fn() -> bool) -> Result<Outcome, String> {
    let original = crate::imageops::load(src)?;
    let alpha = transparent(&original);
    let (ext, qualities): (&str, &[u8]) = if alpha { ("png", &[]) } else { ("jpg", &[85, 75, 65, 55, 45]) };
    let keep = |bytes: Vec<u8>, detail: String| -> Result<Outcome, String> {
        let path = dir.join(format!("reduced.{ext}"));
        std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
        Ok(Outcome { path, size: bytes.len() as u64, reached: bytes.len() as u64 <= target, detail, ext: ext.into() })
    };
    let (w0, h0) = (original.width(), original.height());
    let px = |w: u32, h: u32| format!("{w} × {h} px");
    // Full size first, quality falling
    let mut smallest: Option<(Vec<u8>, String)> = None;
    for &q in qualities {
        if !go_on() {
            return Err("stopped".into());
        }
        let bytes = encode(&original, Some(q))?;
        let detail = tr("JPEG quality %1, %2").replace("%1", &q.to_string()).replace("%2", &px(w0, h0));
        if bytes.len() as u64 <= target {
            return keep(bytes, detail);
        }
        if smallest.as_ref().is_none_or(|(b, _)| bytes.len() < b.len()) {
            smallest = Some((bytes, detail));
        }
    }
    // Then smaller, at quality 75 (or PNG): the side scaled by the square root of the ratio of the sizes, a margin of 10 %
    let quality = if alpha { None } else { Some(75) };
    let mut size = encode(&original, quality)?.len() as f64;
    let mut scale = 1.0f64;
    for _ in 0..8 {
        if !go_on() {
            return Err("stopped".into());
        }
        scale *= ((target as f64 / size).sqrt() * 0.9).min(0.9);
        let (w, h) = (((f64::from(w0) * scale) as u32).max(1), ((f64::from(h0) * scale) as u32).max(1));
        let img = original.resize_exact(w, h, image::imageops::FilterType::CatmullRom);
        let bytes = encode(&img, quality)?;
        let detail = match quality {
            Some(q) => tr("JPEG quality %1, %2").replace("%1", &q.to_string()).replace("%2", &px(w, h)),
            None => tr("PNG, %1").replace("%1", &px(w, h)),
        };
        size = bytes.len() as f64;
        if bytes.len() as u64 <= target || w.min(h) <= 32 {
            return keep(bytes, detail);
        }
    }
    let (bytes, detail) = smallest.ok_or_else(|| tr("This picture could not be reduced").to_string())?;
    keep(bytes, detail)
}

/// `fili-preview --reduce MB FILE [DEST]`: the same reduction without a window (scripts, the assistant); DEST defaults to
/// "NAME (reduced).EXT" next to FILE, registered with fili-tx. Prints the result.
pub fn command(args: &[String]) -> Result<String, String> {
    let usage = || "usage: fili-preview --reduce MB FILE [DEST]".to_string();
    let mb: f64 = args.first().and_then(|a| a.replace(',', ".").parse().ok()).filter(|m: &f64| *m > 0.0).ok_or_else(usage)?;
    let src = PathBuf::from(args.get(1).ok_or_else(usage)?);
    let target = (mb * 1e6) as u64;
    let dir = std::env::temp_dir().join(format!("fili-preview-reduce-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let is_pdf = src.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
    let r = if is_pdf { pdf(&src, target, &dir, &|| true) } else { picture(&src, target, &dir, &|| true) };
    let r = r.and_then(|o| {
        let dest = if let Some(d) = args.get(2) {
            PathBuf::from(d)
        } else {
            let stem = src.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            src.with_file_name(format!("{stem} {}.{}", tr("(reduced)"), o.ext))
        };
        if dest.exists() {
            return Err(format!("{} exists", dest.display()));
        }
        std::fs::copy(&o.path, &dest).map_err(|e| e.to_string())?;
        crate::save::made(&dest);
        let (before, after) = (megabytes(size_of(&src)), megabytes(o.size));
        let line = format!("{} → {}: {after} ({before} before; {})", src.display(), dest.display(), o.detail);
        if o.reached { Ok(line) } else { Err(format!("{line}; {}", tr("not under the size asked: the smallest it can be"))) }
    });
    let _ = std::fs::remove_dir_all(&dir);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("epreuve-reduce-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A noisy photo-like picture: big as a PNG, much smaller as a JPEG
    fn photo(w: u32, h: u32) -> image::DynamicImage {
        let mut seed = 12345u32;
        image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(w, h, |x, y| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let n = (seed >> 24) as u8 / 4;
            image::Rgb([(x * 255 / w) as u8 ^ n, (y * 255 / h) as u8, n.wrapping_mul(3)])
        }))
    }

    #[test]
    fn sizes_in_megabytes() {
        assert_eq!(megabytes(25_000_000), "25 MB");
        assert_eq!(megabytes(1_840_000), "1.8 MB");
        assert_eq!(megabytes(42_000), "42 kB");
    }

    #[test]
    fn a_picture_goes_under_the_target() {
        let d = dir("picture");
        let src = d.join("photo.png");
        photo(1200, 900).save(&src).unwrap();
        let before = size_of(&src);
        let target = before / 20;
        let o = picture(&src, target, &d, &|| true).unwrap();
        assert!(o.reached, "{o:?} for a target of {target}");
        assert!(o.size <= target && o.size == size_of(&o.path));
        assert_eq!(o.ext, "jpg");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_transparent_picture_stays_png() {
        let d = dir("alpha");
        let src = d.join("logo.png");
        let mut img = photo(600, 600).to_rgba8();
        img.get_pixel_mut(0, 0).0[3] = 0;
        img.save(&src).unwrap();
        let target = size_of(&src) / 4;
        let o = picture(&src, target, &d, &|| true).unwrap();
        assert_eq!(o.ext, "png");
        assert!(o.reached, "{o:?}");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_pdf_with_a_big_picture_goes_under_the_target() {
        let d = dir("pdf");
        let png = d.join("photo.png");
        photo(2400, 3300).save(&png).unwrap();
        // A one-page PDF holding the picture losslessly (a scan): many MB
        let src = d.join("scan.pdf");
        let mut mu = Mu::new().unwrap();
        mu.open(1, &png.display().to_string()).unwrap();
        mu.write_pdf(1, &src.display().to_string()).unwrap();
        mu.close(1);
        drop(mu);
        let before = size_of(&src);
        assert!(before > 4_000_000, "{before}");
        let o = pdf(&src, 3_000_000, &d, &|| true).unwrap();
        assert!(o.reached, "{o:?} from {before}");
        // Only the result stays in the folder (the other steps are dropped)
        let steps =
            std::fs::read_dir(&d).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("step-")).count();
        assert_eq!(steps, 1);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_stopped_reduction_says_so() {
        let d = dir("stop");
        let src = d.join("photo.png");
        photo(200, 200).save(&src).unwrap();
        assert_eq!(picture(&src, 10, &d, &|| false), Err("stopped".into()));
        std::fs::remove_dir_all(d).unwrap();
    }
}
