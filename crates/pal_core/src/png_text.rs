//! A PNG with one text chunk: the capture stamp of the game. It stands apart from asset.rs because every baked pack is named after a hash of that file,
//! and a change there makes all packs look out of date.
use crate::asset::Image;
impl Image {
    /// With one text chunk (keyword, text) in the file: the capture stamp of the game, which tools/stamp.py reads.
    pub fn save_png_with(&self, path: impl AsRef<std::path::Path>, text: Option<(&str, &str)>) -> std::io::Result<()> {
        if let Some(d) = path.as_ref().parent() { std::fs::create_dir_all(d)?; }
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), self.w, self.h); e.set_color(png::ColorType::Rgba); e.set_depth(png::BitDepth::Eight);
        if let Some((k, v)) = text { e.add_text_chunk(k.into(), v.into())? }
        e.write_header()?.write_image_data(bytemuck::cast_slice(&self.px))?; Ok(())
    }
}
