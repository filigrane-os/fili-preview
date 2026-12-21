// The Inspector: what a file says about itself (size, dates, pages, the information of a PDF, the EXIF of a photo), and the
// warnings about what it may reveal when it is sent: where a photo was taken, a name, the serial number of a camera, the
// software that made it. *Export without metadata* (src/export.rs) writes a copy without them.
use std::path::Path;

use serde_json::json;

use crate::i18n::{tr, trf};

#[allow(clippy::cast_precision_loss)] // one decimal shown: the lost bits do not reach it
fn size_text(b: u64) -> String {
    if b >= 1 << 30 {
        format!("{} GB", crate::i18n::num(b as f64 / (1u64 << 30) as f64, 1))
    } else if b >= 1 << 20 {
        format!("{} MB", crate::i18n::num(b as f64 / (1u64 << 20) as f64, 1))
    } else if b >= 1024 {
        format!("{} KB", (b + 512) / 1024)
    } else {
        format!("{b} B")
    }
}

/// A PDF date (D:20240131120000+01'00') as 2024-01-31 12:00
fn pdf_date(v: &str) -> String {
    let d = v.trim_start_matches("D:");
    let digits: String = d.chars().take_while(char::is_ascii_digit).collect();
    if digits.len() >= 12 {
        format!("{}-{}-{} {}:{}", &digits[0..4], &digits[4..6], &digits[6..8], &digits[8..10], &digits[10..12])
    } else if digits.len() >= 8 {
        format!("{}-{}-{}", &digits[0..4], &digits[4..6], &digits[6..8])
    } else {
        v.to_string()
    }
}

pub struct Exif {
    pub rows: Vec<(String, String)>,
    pub gps: Option<String>,
    pub person: Option<String>,
    pub serial: Option<String>,
    pub software: Option<String>,
}

/// The EXIF of a photo (JPEG, TIFF, HEIF, PNG, WebP), None when it has none
pub fn exif(path: &Path) -> Option<Exif> {
    let file = std::fs::File::open(path).ok()?;
    let data = exif::Reader::new().read_from_container(&mut std::io::BufReader::new(file)).ok()?;
    let get = |tag: exif::Tag| {
        data.get_field(tag, exif::In::PRIMARY)
            .map(|f| f.display_value().with_unit(&data).to_string().trim_matches('"').trim().to_string())
    };
    let mut rows = Vec::new();
    let camera = [get(exif::Tag::Make), get(exif::Tag::Model)].into_iter().flatten().collect::<Vec<_>>().join(" ");
    if !camera.is_empty() {
        rows.push((tr("Camera").to_string(), camera));
    }
    for (label, tag) in [
        (tr("Lens"), exif::Tag::LensModel),
        (tr("Taken"), exif::Tag::DateTimeOriginal),
        (tr("Exposure"), exif::Tag::ExposureTime),
        (tr("Aperture"), exif::Tag::FNumber),
        ("ISO", exif::Tag::PhotographicSensitivity),
        (tr("Focal length"), exif::Tag::FocalLength),
    ] {
        if let Some(v) = get(tag).filter(|v| !v.is_empty()) {
            rows.push((label.to_string(), v));
        }
    }
    let lat = get(exif::Tag::GPSLatitude);
    let lon = get(exif::Tag::GPSLongitude);
    let gps = match (lat, lon) {
        (Some(a), Some(b)) => {
            let place = format!(
                "{a} {} · {b} {}",
                get(exif::Tag::GPSLatitudeRef).unwrap_or_default(),
                get(exif::Tag::GPSLongitudeRef).unwrap_or_default()
            );
            rows.push((tr("Place").to_string(), place.clone()));
            Some(place)
        }
        _ => None,
    };
    let person = get(exif::Tag::Artist).or_else(|| get(exif::Tag::Copyright)).filter(|v| !v.is_empty());
    if let Some(p) = &person {
        rows.push((tr("Author").to_string(), p.clone()));
    }
    let serial = get(exif::Tag::BodySerialNumber).or_else(|| get(exif::Tag::LensSerialNumber)).filter(|v| !v.is_empty());
    if let Some(s) = &serial {
        rows.push((tr("Serial number").to_string(), s.clone()));
    }
    let software = get(exif::Tag::Software).filter(|v| !v.is_empty());
    if let Some(s) = &software {
        rows.push((tr("Software").to_string(), s.clone()));
    }
    Some(Exif { rows, gps, person, serial, software })
}

/// The Inspector's content as JSON: {file: [[label, value]], document: [[label, value]], warnings: [text], strippable: bool}
pub fn metadata_json(path: &Path, kind: &str, pages: i32, info: &[(String, String)]) -> String {
    let mut file = Vec::new();
    let mut document = Vec::new();
    let mut warnings = Vec::new();
    if let Ok(m) = std::fs::metadata(path) {
        file.push((tr("Size").to_string(), size_text(m.len())));
        if let Some(t) = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()) {
            file.push((tr("Modified").to_string(), format!("@{}", t.as_secs())));
        }
    }
    file.push((tr("Where").to_string(), path.parent().map(|p| p.display().to_string()).unwrap_or_default()));
    let mut strippable = false;
    match kind {
        "paged" => {
            if pages > 0 {
                document.push((tr("Pages").to_string(), pages.to_string()));
            }
            for (key, value) in info {
                let label = match key.as_str() {
                    "format" => tr("Format"),
                    "encryption" => tr("Encryption"),
                    "info:Title" => tr("Title"),
                    "info:Author" => tr("Author"),
                    "info:Subject" => tr("Subject"),
                    "info:Keywords" => tr("Keywords"),
                    "info:Creator" => tr("Made with"),
                    "info:Producer" => tr("Producer"),
                    "info:CreationDate" => tr("Created"),
                    "info:ModDate" => tr("Changed"),
                    _ => continue,
                };
                let shown = if key.ends_with("Date") { pdf_date(value) } else { value.clone() };
                if key == "encryption" && value == "None" {
                    continue;
                }
                document.push((label.to_string(), shown));
            }
            let has = |k: &str| info.iter().any(|(key, v)| key == k && !v.trim().is_empty());
            if has("info:Author") {
                warnings.push(tr("It holds the name of its author").to_string());
            }
            if has("info:Creator") || has("info:Producer") {
                warnings.push(tr("It names the software that made it").to_string());
            }
            strippable = info.iter().any(|(k, v)| k.starts_with("info:") && !v.trim().is_empty());
        }
        "image" => {
            if let Some(e) = exif(path) {
                document.extend(e.rows.iter().cloned());
                if e.gps.is_some() {
                    warnings.push(tr("It holds the place where it was taken (GPS)").to_string());
                }
                if let Some(p) = &e.person {
                    warnings.push(trf("It holds a name: %1", &[p]));
                }
                if e.serial.is_some() {
                    warnings.push(tr("It holds the serial number of the camera").to_string());
                }
                if e.software.is_some() {
                    warnings.push(tr("It names the software that made it").to_string());
                }
                strippable = !e.rows.is_empty();
            }
        }
        _ => {
            if let Ok(t) = std::fs::read_to_string(path) {
                document.push((tr("Lines").to_string(), t.lines().count().to_string()));
                document.push((tr("Words").to_string(), t.split_whitespace().count().to_string()));
            }
        }
    }
    json!({ "file": file, "document": document, "warnings": warnings, "strippable": strippable }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_dates_read_as_dates() {
        assert_eq!(pdf_date("D:20240131120501+01'00'"), "2024-01-31 12:05");
        assert_eq!(pdf_date("D:20240131"), "2024-01-31");
        assert_eq!(pdf_date("yesterday"), "yesterday");
    }

    #[test]
    fn a_pdf_with_an_author_is_flagged() {
        let info = vec![("info:Author".to_string(), "Jane".to_string()), ("format".to_string(), "PDF 1.7".to_string())];
        let v: serde_json::Value =
            serde_json::from_str(&metadata_json(Path::new("/nonexistent.pdf"), "paged", 3, &info)).unwrap();
        assert_eq!(v["warnings"].as_array().unwrap().len(), 1);
        assert_eq!(v["strippable"], true);
        assert!(v["document"].as_array().unwrap().iter().any(|r| r[1] == "Jane"));
    }
}
