use std::path::Path;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CaptureRecord {
    pub scene: String,
    pub file: String,
    pub logical_width: u32,
    pub logical_height: u32,
    pub physical_width: u32,
    pub physical_height: u32,
    pub scale_factor: f32,
    pub today: String,
    pub locale: String,
    pub dark: bool,
    pub bytes: usize,
}

pub fn encode_png(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| "screenshot dimensions overflow".to_owned())?;
    if rgba.len() != expected {
        return Err(format!(
            "RGBA buffer length {} does not match {}x{} RGBA ({expected})",
            rgba.len(),
            width,
            height
        ));
    }
    let mut out = Vec::with_capacity(expected / 4);
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|error| format!("PNG header write failed: {error}"))?;
        writer
            .write_image_data(rgba)
            .map_err(|error| format!("PNG data write failed: {error}"))?;
    }
    Ok(out)
}

pub fn write_manifest(
    output_dir: &Path,
    today: &str,
    captures: &[CaptureRecord],
    errors: &[String],
) -> Result<(), String> {
    std::fs::create_dir_all(output_dir)
        .map_err(|error| format!("cannot create {}: {error}", output_dir.display()))?;
    let manifest = serde_json::json!({
        "format": 1,
        "today": today,
        "pixel_unit": "physical pixels from window::screenshot; see scale_factor per capture",
        "captures": captures,
        "errors": errors,
    });
    let mut json = serde_json::to_string_pretty(&manifest)
        .map_err(|error| format!("manifest serialization failed: {error}"))?;
    json.push('\n');
    std::fs::write(output_dir.join("manifest.json"), json)
        .map_err(|error| format!("cannot write manifest.json: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_png_roundtrips_rgba_pixels_and_rejects_bad_buffer() {
        let rgba: Vec<u8> = (0..(3 * 2 * 4))
            .map(|value| (value * 7 % 256) as u8)
            .collect();
        let encoded = encode_png(&rgba, 3, 2).expect("encode PNG");
        assert_eq!(&encoded[..8], b"\x89PNG\r\n\x1a\n");
        let decoder = png::Decoder::new(&encoded[..]);
        let mut reader = decoder.read_info().expect("decode header");
        let mut buffer = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buffer).expect("decode frame");
        assert_eq!((info.width, info.height), (3, 2));
        assert_eq!(info.color_type, png::ColorType::Rgba);
        assert_eq!(&buffer[..info.buffer_size()], &rgba[..]);

        assert!(encode_png(&rgba[..10], 3, 2).is_err());
    }
}
