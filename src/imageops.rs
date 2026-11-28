// Pictures on the Rust side: their size and orientation (EXIF), and the operations of the Markup bar on their pixels (crop, turn,
// flip, resize, blur or pixelate a region) with the export to PNG, JPEG, WebP or PDF. The formats only Qt reads (AVIF, HEIC,
// JPEG XL) are shown by Qt and exported through a PNG the window grabs.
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
    pub fn parse(json: &str) -> Option<Op> {
        let v: serde_json::Value = serde_json::from_str(json).ok()?;
        let r = || -> Option<(u32, u32, u32, u32)> {
            let a = v["r"].as_array()?;
            let n = |i: usize| a.get(i).and_then(|x| x.as_f64()).map(|x| x.max(0.0).round() as u32);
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
            image::imageops::replace(&mut out, &changed, x as i64, y as i64);
            image::DynamicImage::ImageRgba8(out)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
