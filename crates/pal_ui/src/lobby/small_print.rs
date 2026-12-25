//! No text on a page of the lobby is smaller than [`SMALL`]: the Director could not read the small print.
use super::SMALL;
use crate::{font::Face, Ui};
use pal_core::{scene::*, *};

#[path = "../../examples/pages/mod.rs"]
mod pages;

/// Frames until a page stands still.
const SETTLE: usize = 90;
/// Letters are counted, not every quad: this is how the painter marks a letter (`vert` in draw.rs).
const LETTER: u32 = 1;

/// The smallest letter of a page: its size in design units and where it stands.
fn smallest(ui: &Ui, list: &UiDrawList, unit: f32) -> (f32, [f32; 2]) {
    let range = ui.font.face(Face::Ui).range;
    let texts = list.cmds.iter().filter(|cmd| cmd.tex == UiTex::Font);
    texts
        .flat_map(|cmd| &list.verts[cmd.first as usize..(cmd.first + cmd.count) as usize])
        .filter(|vert| vert.mode == LETTER && vert.color[3] > 0)
        .map(|vert| (vert.rect[2] / (range * unit), vert.pos.map(|at| (at / unit).round())))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or((SMALL, [0.0; 2]))
}

#[test]
fn every_letter_can_be_read() {
    let mut small = vec![];
    for sample in pages::samples() {
        for size in [vec2(2560.0, 1664.0), vec2(2880.0, 1800.0), vec2(2560.0, 1440.0)] {
            let mut state = pages::view(&sample, size);
            state.mouse = vec2(-50.0, -50.0);
            let (mut ui, _) = Ui::new();
            let mut list = UiDrawList::default();
            for _ in 0..SETTLE {
                ui.frame(&state, &mut list);
            }
            let (letter, at) = smallest(&ui, &list, Ui::unit(size, state.scale));
            if letter < SMALL - 0.05 {
                small.push(format!("{} at {size}: {letter:.1} units at {at:?}", sample.name));
            }
        }
    }
    assert!(small.is_empty(), "smaller than {SMALL}:\n{}", small.join("\n"));
}
