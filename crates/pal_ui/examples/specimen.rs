//! Type specimen from the exported atlas -> shots/pal_ui/specimen.png (cargo run -p pal_ui --example specimen)
use pal_core::{scene::*, *};
use pal_ui::{draw::*, font::Face, soft::*, *};
fn main() {
    let (ui, tex) = Ui::new(); let _ = ui; let (f, _) = font::build(); let (sheet, _) = icons::build(); let mut dl = UiDrawList::default(); let u = 2.0; let mut im = Image::new(2560, 1664); for p in &mut im.px { *p = [30, 48, 78, 255] }
    { let mut p = Painter::new(&mut dl, &f, &sheet, u); let t = |f: Face, s: f32| T { face: f, ..T::disp(s) };
        for (i, s) in ["PALISADE", "ABCDEFGHIJKLM", "NOPQRSTUVWXYZ", "0123456789 -:.,'", "THE SHOALS  COPPER LANDING"].iter().enumerate() { p.text(t(Face::Sign, if i == 0 { 130.0 } else { 70.0 }), 40.0, 120.0 + i as f32 * 86.0, s); }
        p.text(t(Face::Display, 90.0), 40.0, 570.0, "Last one standing 0123456789"); p.text(t(Face::Label, 26.0), 40.0, 620.0, "Ridgeline Carbine  Breakwater Pump  24 / 168  1:24"); p.text(t(Face::Label, 17.0), 40.0, 650.0, "Ridgeline Carbine  Breakwater Pump  24 / 168  1:24  Rare  Knocked out  Squall moving"); p.text(t(Face::Ui, 13.0), 40.0, 680.0, "The safe circle is set. 306 m to reach it. Drag to pan, scroll to zoom."); p.text(T::ui(20.0), 40.0, 720.0, "Build high. Outlast the Squall. You placed 7th."); }
    composite(&mut im, &dl, &SoftTex { font: Some((tex.font.0, tex.font.1, &tex.font.2)), icons: Some(&tex.icons), items: None, map: None }); let _ = std::fs::create_dir_all("shots/pal_ui"); let _ = im.save_png("shots/pal_ui/specimen.png"); println!("atlas {}x{}", tex.font.0, tex.font.1);
}
