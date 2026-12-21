// Pictures on the Rust side: their size and orientation (EXIF), and the operations of the Markup bar on their pixels (crop, turn,
// flip, resize, blur or pixelate a region) with the export to PNG, JPEG, WebP or PDF. The formats only Qt reads (AVIF, HEIC,
// JPEG XL) are shown by Qt and exported through a PNG the window grabs.
// Pixel arithmetic: sizes and coordinates move between u32 (image), i32 (Qt) and f64 (scales), all bounded by the picture
#![allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap, clippy::cast_sign_loss, clippy::cast_precision_loss)]
use std::path::Path;

/// EXIF orientation (1 to 8): 5 to 8 are turned a quarter, so width and height swap
pub fn orientation(path: &Path) -> u32 {
    let Ok(file) = std::fs::File::open(path) else { return 1 };
    let Ok(data) = exif::Reader::new().read_from_container(&mut std::io::BufReader::new(file)) else { return 1 };
    data.get_field(exif::Tag::Orientation, exif::In::PRIMARY).and_then(|f| f.value.get_uint(0)).unwrap_or(1)
}

/// Size in pixels as shown (after the EXIF orientation), from the header only
pub fn dimensions(path: &Path) -> Option<(u32, u32)> {
    let (w, h) = image::image_dimensions(path).ok()?;
    Some(if (5..=8).contains(&orientation(path)) { (h, w) } else { (w, h) })
}

/// The format to write from a file name (png, jpg, webp...), PNG when unknown
pub fn format_of(path: &Path) -> image::ImageFormat {
    image::ImageFormat::from_path(path).unwrap_or(image::ImageFormat::Png)
}

/// Decodes a picture turned by its EXIF orientation (what the window shows)
pub fn load(path: &Path) -> Result<image::DynamicImage, String> {
    let img = image::ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())?;
    Ok(match orientation(path) {
        2 => img.fliph(),
        3 => img.rotate180(),
        4 => img.flipv(),
        5 => img.rotate90().fliph(),
        6 => img.rotate90(),
        7 => img.rotate270().fliph(),
        8 => img.rotate270(),
        _ => img,
    })
}

/// Decodes a picture only the image plugins of Qt read (AVIF, HEIC, JPEG XL with kimageformats), at most `QT_MAX` pixels on
/// its long side (enough for a printed page)
pub fn load_with_qt(path: &Path) -> Result<image::DynamicImage, String> {
    use cxx_qt_lib::{AspectRatioMode, QImage, TransformationMode};
    const QT_MAX: i32 = 3000;
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let mut img = QImage::from_data(&data, None).filter(|i| !i.is_null()).ok_or_else(|| "no image plugin".to_string())?;
    if img.width().max(img.height()) > QT_MAX {
        img = img.scaled(QT_MAX, QT_MAX, AspectRatioMode::KeepAspectRatio, TransformationMode::SmoothTransformation);
    }
    let (w, h) = (img.width().max(0) as u32, img.height().max(0) as u32);
    let out = image::RgbaImage::from_fn(w, h, |x, y| {
        let c = img.pixel_color(x as i32, y as i32);
        image::Rgba([c.red(), c.green(), c.blue(), c.alpha()].map(|v| v.clamp(0, 255) as u8))
    });
    Ok(image::DynamicImage::ImageRgba8(out))
}

/// Writes a picture to `dest` in the format of its name; a JPEG at quality 92 (what a camera writes), without its alpha
pub fn save(img: &image::DynamicImage, dest: &Path) -> Result<(), String> {
    let format = format_of(dest);
    let out = std::fs::File::create(dest).map_err(|e| e.to_string())?;
    let mut w = std::io::BufWriter::new(out);
    match format {
        image::ImageFormat::Jpeg => {
            let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut w, 92);
            img.to_rgb8().write_with_encoder(enc).map_err(|e| e.to_string())
        }
        f => img.write_to(&mut w, f).map_err(|e| e.to_string()),
    }
}

/// A copy of the picture without its metadata: the pixels re-encoded (the orientation applied), nothing else
pub fn strip_metadata(src: &Path, dest: &Path) -> Result<(), String> {
    let img = load(src)?;
    save(&img, dest)
}

/// One operation of the Markup bar on the pixels of a picture (coordinates in pixels of the picture as shown)
#[derive(Debug, PartialEq)]
pub enum Op {
    Crop(u32, u32, u32, u32),
    Rotate(i32),
    FlipH,
    FlipV,
    Resize(u32, u32),
    Blur(u32, u32, u32, u32),
    Pixelate(u32, u32, u32, u32),
}

impl Op {
    /// From the JSON of the window: {"op": "crop", "r": [x, y, w, h]}, {"op": "rotate", "deg": 90}, {"op": "resize", "w": 800, "h": 600}
    #[allow(clippy::many_single_char_names)] // the JSON's own keys: r, w, h, deg
    pub fn parse(json: &str) -> Option<Op> {
        let v: serde_json::Value = serde_json::from_str(json).ok()?;
        let r = || -> Option<(u32, u32, u32, u32)> {
            let a = v["r"].as_array()?;
            let n = |i: usize| a.get(i).and_then(serde_json::Value::as_f64).map(|x| x.max(0.0).round() as u32);
            Some((n(0)?, n(1)?, n(2)?, n(3)?))
        };
        Some(match v["op"].as_str()? {
            "crop" => {
                let (x, y, w, h) = r()?;
                Op::Crop(x, y, w, h)
            }
            "blur" => {
                let (x, y, w, h) = r()?;
                Op::Blur(x, y, w, h)
            }
            "pixelate" => {
                let (x, y, w, h) = r()?;
                Op::Pixelate(x, y, w, h)
            }
            "rotate" => Op::Rotate(v["deg"].as_i64()? as i32),
            "flip-h" => Op::FlipH,
            "flip-v" => Op::FlipV,
            "resize" => Op::Resize(v["w"].as_u64()? as u32, v["h"].as_u64()? as u32),
            _ => return None,
        })
    }
}

/// The rectangle clipped to the picture; None when nothing of it is inside
fn clip(img: &image::DynamicImage, x: u32, y: u32, w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
    let (iw, ih) = (img.width(), img.height());
    if x >= iw || y >= ih {
        return None;
    }
    let (w, h) = (w.min(iw - x), h.min(ih - y));
    (w > 0 && h > 0).then_some((x, y, w, h))
}

pub fn apply(img: image::DynamicImage, op: &Op) -> Result<image::DynamicImage, String> {
    let none = || crate::i18n::tr("The area is outside the picture").to_string();
    Ok(match *op {
        Op::Crop(x, y, w, h) => {
            let (x, y, w, h) = clip(&img, x, y, w, h).ok_or_else(none)?;
            img.crop_imm(x, y, w, h)
        }
        Op::Rotate(d) => match d.rem_euclid(360) {
            90 => img.rotate90(),
            180 => img.rotate180(),
            270 => img.rotate270(),
            _ => img,
        },
        Op::FlipH => img.fliph(),
        Op::FlipV => img.flipv(),
        Op::Resize(w, h) if w > 0 && h > 0 && w <= 30000 && h <= 30000 => {
            img.resize_exact(w, h, image::imageops::FilterType::Lanczos3)
        }
        Op::Resize(..) => return Err(crate::i18n::tr("That size is not possible").to_string()),
        Op::Blur(x, y, w, h) | Op::Pixelate(x, y, w, h) => {
            let (x, y, w, h) = clip(&img, x, y, w, h).ok_or_else(none)?;
            let mut out = img.to_rgba8();
            let part = image::imageops::crop_imm(&out, x, y, w, h).to_image();
            let changed = if matches!(op, Op::Blur(..)) {
                // Strong enough that text and faces cannot be read back
                let sigma = (w.min(h) as f32 / 12.0).clamp(6.0, 40.0);
                image::imageops::blur(&part, sigma)
            } else {
                let cell = (w.max(h) / 24).clamp(8, 64);
                let small =
                    image::imageops::resize(&part, (w / cell).max(1), (h / cell).max(1), image::imageops::FilterType::Triangle);
                image::imageops::resize(&small, w, h, image::imageops::FilterType::Nearest)
            };
            image::imageops::replace(&mut out, &changed, i64::from(x), i64::from(y));
            image::DynamicImage::ImageRgba8(out)
        }
    })
}

// ---- RAW photos ---------------------------------------------------------------------------------------------------
// A camera's RAW file carries JPEG previews (a small one, often one of the full size): the biggest is shown, without libraw.

const RAW: &[&str] = &[
    "dng", "cr2", "cr3", "crw", "nef", "nrw", "arw", "srf", "sr2", "orf", "rw2", "raf", "pef", "srw", "x3f", "3fr", "erf", "kdc",
    "mrw",
];

pub fn is_raw(path: &Path) -> bool {
    path.extension().is_some_and(|e| RAW.contains(&e.to_string_lossy().to_lowercase().as_str()))
}

/// The JPEG starting at `start` (its SOI): width, height and where it ends (after its EOI). The segments are walked by their
/// lengths (an EXIF thumbnail inside APP1 is skipped whole), the entropy-coded data scanned for a marker that is not stuffing or
/// a restart.
#[allow(clippy::many_single_char_names)] // the JPEG layout terms: data, index, width, height, marker
fn jpeg_at(d: &[u8], start: usize) -> Option<(u32, u32, usize)> {
    let mut i = start + 2;
    let mut size = None;
    loop {
        // Fill bytes before a marker
        while d.get(i) == Some(&0xff) && d.get(i + 1) == Some(&0xff) {
            i += 1;
        }
        if d.get(i) != Some(&0xff) {
            return None;
        }
        let m = *d.get(i + 1)?;
        if m == 0xd9 {
            let (w, h) = size?;
            return Some((w, h, i + 2));
        }
        let len = u16::from_be_bytes([*d.get(i + 2)?, *d.get(i + 3)?]) as usize;
        if len < 2 {
            return None;
        }
        // Start of frame (not DHT C4, JPG C8, DAC CC): its height and width
        if (0xc0..=0xcf).contains(&m) && ![0xc4, 0xc8, 0xcc].contains(&m) {
            let h = u32::from(u16::from_be_bytes([*d.get(i + 5)?, *d.get(i + 6)?]));
            let w = u32::from(u16::from_be_bytes([*d.get(i + 7)?, *d.get(i + 8)?]));
            size = Some((w, h));
        }
        i += 2 + len;
        if m == 0xda {
            // Entropy-coded data up to the next real marker
            loop {
                let b = *d.get(i)?;
                if b == 0xff {
                    let n = *d.get(i + 1)?;
                    if n != 0 && !(0xd0..=0xd7).contains(&n) {
                        break;
                    }
                    i += 1;
                }
                i += 1;
            }
        }
    }
}

/// The biggest JPEG inside `data`: its bytes and its size
pub fn biggest_jpeg(data: &[u8]) -> Option<(&[u8], u32, u32)> {
    let mut best: Option<(usize, usize, u32, u32)> = None;
    let mut i = 0;
    while i + 3 < data.len() {
        if data[i] == 0xff
            && data[i + 1] == 0xd8
            && data[i + 2] == 0xff
            && let Some((w, h, end)) = jpeg_at(data, i)
        {
            if best.is_none_or(|b| (u64::from(w) * u64::from(h)) > (u64::from(b.2) * u64::from(b.3))) {
                best = Some((i, end, w, h));
            }
            i = end;
            continue;
        }
        i += 1;
    }
    best.map(|(a, b, w, h)| (&data[a..b], w, h))
}

/// The preview of a RAW photo as a JPEG file in `cache` (written once per file and version), None when it carries none
pub fn raw_preview(path: &Path, cache: &Path) -> Option<std::path::PathBuf> {
    use std::hash::{Hash, Hasher};
    let meta = std::fs::metadata(path).ok()?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (path, meta.len(), meta.modified().ok()).hash(&mut h);
    let out = cache.join(format!("{:016x}.jpg", h.finish()));
    if out.exists() {
        return Some(out);
    }
    let data = std::fs::read(path).ok()?;
    let (jpeg, w, _) = biggest_jpeg(&data)?;
    // A preview of less than 320 pixels is a thumbnail, not worth a viewer
    if w < 320 {
        return None;
    }
    std::fs::create_dir_all(cache).ok()?;
    std::fs::write(&out, jpeg).ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A JPEG of `w` x `h` with an EXIF thumbnail (a smaller JPEG) inside its APP1
    fn jpeg_with_thumbnail(w: u32, h: u32) -> Vec<u8> {
        let encode = |w: u32, h: u32| {
            let mut v = Vec::new();
            image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(w, h, image::Rgb([200, 120, 40])))
                .write_to(&mut std::io::Cursor::new(&mut v), image::ImageFormat::Jpeg)
                .unwrap();
            v
        };
        let (big, small) = (encode(w, h), encode(64, 48));
        let mut app1 = vec![0xff, 0xe1];
        app1.extend_from_slice(&((small.len() + 2) as u16).to_be_bytes());
        app1.extend_from_slice(&small);
        [&big[..2], &app1[..], &big[2..]].concat()
    }

    #[test]
    fn the_biggest_jpeg_of_a_raw_file() {
        // A fake RAW: a header, a small preview, the big one (holding its own thumbnail), then sensor data
        let small = jpeg_with_thumbnail(160, 120);
        let big = jpeg_with_thumbnail(1200, 800);
        let raw = [&b"II*\0 fake raw header"[..], &small, &[0u8; 100], &big, &[0xffu8, 0xd8, 0x12, 0x34, 0x56][..]].concat();
        let (jpeg, w, h) = biggest_jpeg(&raw).unwrap();
        assert_eq!((w, h), (1200, 800));
        assert_eq!(jpeg, &big[..], "the whole preview, its thumbnail inside, nothing after");
        let dir = std::env::temp_dir().join(format!("epreuve-raw-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("photo.NEF");
        std::fs::write(&p, &raw).unwrap();
        assert!(is_raw(&p));
        let out = raw_preview(&p, &dir.join("cache")).unwrap();
        assert_eq!(image::image_dimensions(&out).unwrap(), (1200, 800));
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn picture() -> image::DynamicImage {
        let mut img = image::RgbaImage::new(40, 20);
        for (x, _, p) in img.enumerate_pixels_mut() {
            *p = image::Rgba([if x % 2 == 0 { 255 } else { 0 }, 0, 0, 255]);
        }
        image::DynamicImage::ImageRgba8(img)
    }

    #[test]
    fn operations_parse_and_apply() {
        assert_eq!(Op::parse(r#"{"op":"crop","r":[1,2,10,5]}"#), Some(Op::Crop(1, 2, 10, 5)));
        assert_eq!(Op::parse(r#"{"op":"rotate","deg":-90}"#), Some(Op::Rotate(-90)));
        assert_eq!(Op::parse(r#"{"op":"melt"}"#), None);
        let c = apply(picture(), &Op::Crop(30, 10, 50, 50)).unwrap();
        assert_eq!((c.width(), c.height()), (10, 10));
        let r = apply(picture(), &Op::Rotate(-90)).unwrap();
        assert_eq!((r.width(), r.height()), (20, 40));
        assert!(apply(picture(), &Op::Crop(50, 0, 5, 5)).is_err());
        assert!(apply(picture(), &Op::Resize(0, 3)).is_err());
    }

    #[test]
    fn a_pixelated_area_is_flat() {
        let p = apply(picture(), &Op::Pixelate(0, 0, 16, 16)).unwrap().to_rgba8();
        // The stripes are gone inside the area, still there outside
        assert_eq!(p.get_pixel(0, 0), p.get_pixel(1, 0));
        assert_ne!(p.get_pixel(30, 0), p.get_pixel(31, 0));
    }
}
