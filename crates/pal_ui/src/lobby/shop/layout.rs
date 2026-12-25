//! Where everything on the shop page lies: headings and tiles from top to bottom, in units from the top left
//! corner of the goods. Only places, nothing is drawn here.
use crate::draw::{r, R};
use pal_core::lobby::StoreView;
use pal_core::{Ware, WareRow};

const COLUMNS: usize = 4;
const GAP: f32 = 14.0;
/// One place of the grid. A tall tile takes two of them, one above the other, a wide one two side by side.
const TILE_HEIGHT: f32 = 194.0;
const LARGE_HEIGHT: f32 = 216.0;
const HEADING_HEIGHT: f32 = 44.0;
const AFTER_GROUP: f32 = 18.0;
/// Said once and without a clock: nobody is to hurry, everything stays for sale.
const TOMORROW: &str = "New selection tomorrow";

pub(crate) enum Placed<'a> {
    /// Name of a group and a note beside it.
    Heading(R, &'static str, String),
    Large(R, &'a WareRow),
    Tile(R, &'a WareRow),
}

impl<'a> Placed<'a> {
    pub fn area(&self) -> R {
        match self {
            Placed::Heading(area, ..) | Placed::Large(area, _) | Placed::Tile(area, _) => *area,
        }
    }

    pub fn row(&self) -> Option<&'a WareRow> {
        match self {
            Placed::Heading(..) => None,
            Placed::Large(_, row) | Placed::Tile(_, row) => Some(row),
        }
    }
}

pub(crate) struct Layout<'a> {
    pub placed: Vec<Placed<'a>>,
    pub width: f32,
    pub height: f32,
}

impl<'a> Layout<'a> {
    /// The whole page `width` units wide. Every thing lies on it once: what stands in front is not repeated.
    pub fn of(store: &'a StoreView, width: f32) -> Layout<'a> {
        let mut page = Layout { placed: vec![], width, height: 0.0 };
        let large: Vec<&WareRow> = store.featured.iter().filter_map(|id| store.row(id)).collect();
        let daily = store.daily.iter().filter(|id| !store.featured.contains(id));
        let daily: Vec<&WareRow> = daily.filter_map(|id| store.row(id)).collect();
        if !large.is_empty() {
            page.heading("This week", String::new());
        }
        for row in large {
            page.placed.push(Placed::Large(r(0.0, page.height, width, LARGE_HEIGHT), row));
            page.height += LARGE_HEIGHT + AFTER_GROUP;
        }
        if !daily.is_empty() {
            let note = if store.change_in.is_some() { TOMORROW } else { "" };
            page.heading("Today", note.into());
            page.tiles(&daily);
        }
        page.groups(store);
        page
    }

    /// Everything that does not stand in front, by the sets it belongs to.
    fn groups(&mut self, store: &'a StoreView) {
        let front = |row: &WareRow| store.featured.contains(&row.id) || store.daily.contains(&row.id);
        let rest: Vec<&WareRow> = store.rows.iter().filter(|row| !front(row)).collect();
        let mut sets: Vec<Option<&'static str>> = vec![];
        for row in &rest {
            if !sets.contains(&row.set) {
                sets.push(row.set);
            }
        }
        for set in sets {
            let members: Vec<&WareRow> = rest.iter().copied().filter(|row| row.set == set).collect();
            let sold = members.iter().any(|row| row.price > 0);
            let note = if sold { "For sale every day" } else { "Earned by playing" };
            self.heading(set.unwrap_or("On the quay"), note.into());
            self.tiles(&members);
        }
    }

    fn heading(&mut self, name: &'static str, note: String) {
        self.placed.push(Placed::Heading(r(0.0, self.height, self.width, HEADING_HEIGHT), name, note));
        self.height += HEADING_HEIGHT;
    }

    /// The large things first, each in the first place where it fits; small ones fill what they leave.
    fn tiles(&mut self, rows: &[&'a WareRow]) {
        let width = (self.width - GAP * (COLUMNS as f32 - 1.0)) / COLUMNS as f32;
        let mut rows = rows.to_vec();
        rows.sort_by_key(|row| match places(row.ware) {
            (_, 2) => 0,
            (2, _) => 1,
            _ => 2,
        });
        // lines of the grid from the top; true is taken
        let mut taken: Vec<[bool; COLUMNS]> = vec![];
        for row in rows {
            let (wide, high) = places(row.ware);
            let (line, column) = first_fit(&mut taken, wide, high);
            let (x, y) = (column as f32 * (width + GAP), self.height + line as f32 * (TILE_HEIGHT + GAP));
            let span = |places: usize, one: f32| places as f32 * (one + GAP) - GAP;
            self.placed.push(Placed::Tile(r(x, y, span(wide, width), span(high, TILE_HEIGHT)), row));
        }
        self.height += taken.len() as f32 * (TILE_HEIGHT + GAP) + AFTER_GROUP - GAP;
    }
}

/// Places of the grid a thing takes, wide and high: a person is tall, a wing is wide.
fn places(ware: Ware) -> (usize, usize) {
    match ware {
        Ware::Outfit(_) | Ware::OutfitColours(_) => (1, 2),
        Ware::Glider(_) => (2, 1),
        Ware::Pickaxe(_) | Ware::Back(_) | Ware::Paint(_) | Ware::Gesture(_) => (1, 1),
    }
}

/// Takes the first free field of this size, by lines from the top left; adds lines as needed.
fn first_fit(taken: &mut Vec<[bool; COLUMNS]>, wide: usize, high: usize) -> (usize, usize) {
    let wide = wide.min(COLUMNS);
    for line in 0.. {
        while taken.len() < line + high {
            taken.push([false; COLUMNS]);
        }
        for column in 0..=COLUMNS - wide {
            let field = &mut taken[line..line + high];
            if field.iter().any(|places| places[column..column + wide].contains(&true)) {
                continue;
            }
            for places in field {
                places[column..column + wide].fill(true);
            }
            return (line, column);
        }
    }
    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::{Rarity, Ware, WareState};

    fn row(id: &'static str, set: &'static str) -> WareRow {
        let (name, line, state) = (id.to_string(), String::new(), WareState::Buy);
        let (ware, rarity) = (Ware::Paint(id), Rarity::Rare);
        WareRow { id, ware, name, line, set: Some(set), price: 200, state, rarity, colours: None }
    }

    /// One person, one wing and four small things fill two lines without a hole.
    #[test]
    fn a_day_of_six_is_a_full_block() {
        let kinds = [Ware::Pickaxe(3), Ware::Glider(2), Ware::Back(1), Ware::Outfit(7), Ware::Pickaxe(4), Ware::Paint("f")];
        let ids = ["a", "b", "c", "d", "e", "f"];
        let rows: Vec<_> = ids.iter().zip(kinds).map(|(id, ware)| WareRow { ware, ..row(id, "x") }).collect();
        let store = StoreView { rows, daily: ids.to_vec(), ..Default::default() };
        let layout = Layout::of(&store, 728.0);
        let tiles = layout.placed.iter().filter(|placed| placed.row().is_some()).map(Placed::area);
        let covered: f32 = tiles.map(|area| (area.w + GAP) * (area.h + GAP)).sum();
        assert!((covered - (728.0 + GAP) * 2.0 * (TILE_HEIGHT + GAP)).abs() < 1.0, "{covered}");
        assert!((layout.height - HEADING_HEIGHT - 2.0 * (TILE_HEIGHT + GAP) - AFTER_GROUP + GAP).abs() < 0.1);
    }

    /// What stands in front is not repeated below, and nothing is left out or covered.
    #[test]
    fn everything_lies_on_the_page_once() {
        let rows = vec![row("a", "x"), row("b", "x"), row("c", "y"), row("d", "x"), row("e", "y")];
        let (featured, daily) = (vec!["b"], vec!["a", "b", "d", "gone"]);
        let store = StoreView { rows, featured, daily, ..Default::default() };
        let layout = Layout::of(&store, 728.0);
        let rows = layout.placed.iter().filter_map(Placed::row);
        let mut ids: Vec<_> = rows.map(|row| row.id).collect();
        assert_eq!(ids[..3], ["b", "a", "d"]);
        ids.sort_unstable();
        assert_eq!(ids, ["a", "b", "c", "d", "e"]);
        for (index, placed) in layout.placed.iter().enumerate() {
            let area = placed.area();
            assert!(area.x >= 0.0 && area.r() <= 728.01 && area.b() <= layout.height);
            for other in &layout.placed[index + 1..] {
                let other = other.area();
                let apart = other.x >= area.r() || other.r() <= area.x;
                assert!(apart || other.y >= area.b() || other.b() <= area.y);
            }
        }
    }
}
