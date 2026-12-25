//! What the renderer really uses, read from the pictures and tables it has built, not from the settings it was given. For tests: once High asked for our
//! own upscaler while Apple's kept running, because nobody compared the two (24 Dec).
use crate::Renderer;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct InUse {
    /// Apple's upscaler runs; false = our own
    pub apple_upscaler: bool,
    /// width of the picture before upscaling and after it, pixels
    pub inner: u32,
    pub outer: u32,
    /// share of the output's width drawn in the latest frame
    pub scale: f32,
    /// edge of one shadow map, pixels
    pub shadow_edge: u32,
    /// factor on the distances of detail of the first thing that can show it
    pub detail: Option<f32>,
}

impl Renderer {
    /// `None` before the first frame.
    #[doc(hidden)]
    pub fn in_use(&self) -> Option<InUse> {
        let t = self.off.as_ref().or(self.win.as_ref())?;
        let detail = self.meshes.tab.table.iter().find(|m| m.lods > 2 && !m.plant).map(|m| m.near[0] / m.dist[0]);
        let shadow_edge = crate::gpu::tex_width(&self.shadow);
        Some(InUse { apple_upscaler: t.scaler.is_some(), inner: t.aw, outer: t.w, scale: self.scale, shadow_edge, detail })
    }
}
