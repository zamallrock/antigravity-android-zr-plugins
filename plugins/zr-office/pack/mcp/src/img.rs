use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ImageMeta {
    pub bytes: Vec<u8>,
    pub ext: &'static str,
    pub content_type: &'static str,
    pub width_px: u32,
    pub height_px: u32,
}

/// Pure-Rust PNG/JPEG header parser (zero external image crate dependency).
pub fn read_image_meta(path: &Path) -> Result<ImageMeta, String> {
    let bytes = fs::read(path).map_err(|e| format!("No se pudo leer la imagen {:?}: {}", path, e))?;
    if bytes.len() < 24 {
        return Err(format!("Imagen demasiado pequeña o corrupta: {:?}", path));
    }
    // PNG signature: 89 50 4E 47 0D 0A 1A 0A, IHDR width/height at bytes 16..24
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        if w == 0 || h == 0 {
            return Err(format!("Dimensiones PNG inválidas en {:?}", path));
        }
        return Ok(ImageMeta {
            bytes,
            ext: "png",
            content_type: "image/png",
            width_px: w,
            height_px: h,
        });
    }
    // JPEG signature: FF D8
    if bytes.starts_with(&[0xFF, 0xD8]) {
        let (w, h) = parse_jpeg_dimensions(&bytes)
            .ok_or_else(|| format!("No se pudieron leer dimensiones JPEG en {:?}", path))?;
        return Ok(ImageMeta {
            bytes,
            ext: "jpeg",
            content_type: "image/jpeg",
            width_px: w,
            height_px: h,
        });
    }
    Err(format!("Formato de imagen no soportado (use PNG o JPG/JPEG): {:?}", path))
}

fn parse_jpeg_dimensions(data: &[u8]) -> Option<(u32, u32)> {
    let mut i = 2usize;
    while i + 4 < data.len() {
        if data[i] != 0xFF {
            i += 1;
            continue;
        }
        while i < data.len() && data[i] == 0xFF {
            i += 1;
        }
        if i >= data.len() {
            break;
        }
        let marker = data[i];
        i += 1;
        // Standalone markers without length
        if marker == 0xD8 || marker == 0xD9 || (0xD0..=0xD7).contains(&marker) || marker == 0x01 {
            continue;
        }
        if i + 2 > data.len() {
            break;
        }
        let seg_len = u16::from_be_bytes([data[i], data[i + 1]]) as usize;
        if seg_len < 2 || i + seg_len > data.len() {
            break;
        }
        // SOF0..SOF3, SOF5..SOF7, SOF9..SOF11, SOF13..SOF15
        let is_sof = matches!(
            marker,
            0xC0 | 0xC1 | 0xC2 | 0xC3 | 0xC5 | 0xC6 | 0xC7 | 0xC9 | 0xCA | 0xCB | 0xCD | 0xCE | 0xCF
        );
        if is_sof && seg_len >= 7 && i + 7 <= data.len() {
            let h = u16::from_be_bytes([data[i + 3], data[i + 4]]) as u32;
            let w = u16::from_be_bytes([data[i + 5], data[i + 6]]) as u32;
            if w > 0 && h > 0 {
                return Some((w, h));
            }
        }
        i += seg_len;
    }
    None
}

/// Fit an image inside (max_w_emu, max_h_emu) preserving exact aspect ratio.
pub fn fit_emu(w_px: u32, h_px: u32, max_w_emu: i64, max_h_emu: i64) -> (i64, i64) {
    let ratio = (w_px as f64) / (h_px.max(1) as f64);
    let box_ratio = (max_w_emu as f64) / (max_h_emu.max(1) as f64);
    if ratio >= box_ratio {
        let w = max_w_emu;
        let h = ((w as f64) / ratio).round() as i64;
        (w.max(1), h.max(1))
    } else {
        let h = max_h_emu;
        let w = ((h as f64) * ratio).round() as i64;
        (w.max(1), h.max(1))
    }
}
