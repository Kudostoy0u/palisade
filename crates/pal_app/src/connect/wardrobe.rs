//! What a player wears besides the outfit, between the settings file, the meshes and the picture.
//! Back pieces are in `backs`, the colours of an outfit in `colours`.
//! A new pickaxe is one line in [`PICKAXES`] and, if it belongs to an outfit, one in [`OF_OUTFIT`]. What the numbers mean: [`Wear`].
use crate::config::Config;
use super::{
    backs::{self, Backs, BACKS},
    colours,
};
use pal_core::{math::Rng, MeshId, MeshRegistry, Wear};
use pal_sim::Actor;

/// One piece to choose: its name in the settings file and its mesh. Its place in the list is its number: add at the end only.
pub struct Piece {
    pub key: &'static str,
    pub mesh: &'static str,
    /// Which paint of its baked textures: 0 the first set's, 1 the second's.
    pub way: u8,
}

pub const PICKAXES: &[Piece] = &[
    Piece { key: "stock", mesh: "gear/pickaxe", way: 0 },
    Piece { key: "kedge", mesh: "gear/pickaxe_kedge", way: 0 },
    Piece { key: "kedge_crane", mesh: "gear/pickaxe_kedge_crane", way: 1 },
    Piece { key: "striker", mesh: "gear/pickaxe_striker", way: 0 },
    Piece { key: "striker_carvel", mesh: "gear/pickaxe_striker", way: 1 },
    Piece { key: "mattock", mesh: "gear/pickaxe_mattock", way: 0 },
    Piece { key: "mattock_clinker", mesh: "gear/pickaxe_mattock", way: 1 },
    Piece { key: "adze", mesh: "gear/pickaxe_adze", way: 0 },
    Piece { key: "adze_strake", mesh: "gear/pickaxe_adze", way: 1 },
    Piece { key: "icebeak", mesh: "gear/pickaxe_icebeak", way: 0 },
    Piece { key: "icebeak_spindrift", mesh: "gear/pickaxe_icebeak", way: 1 },
    Piece { key: "conductor", mesh: "gear/pickaxe_conductor", way: 0 },
    Piece { key: "conductor_dogwatch", mesh: "gear/pickaxe_conductor", way: 1 },
    Piece { key: "gaff", mesh: "gear/pickaxe_gaff", way: 0 },
    Piece { key: "gaff_gannet", mesh: "gear/pickaxe_gaff", way: 1 },
    Piece { key: "stakemaul", mesh: "gear/pickaxe_stakemaul", way: 0 },
    Piece { key: "stakemaul_bogle", mesh: "gear/pickaxe_stakemaul", way: 1 },
    Piece { key: "sieve", mesh: "gear/pickaxe_sieve", way: 0 },
];
/// Which pickaxe an outfit brings along, by its name and the key above. An outfit that is not here brings the stock one.
pub const OF_OUTFIT: &[(&str, &str)] = &[
    ("Davit", "kedge_crane"),
    ("Leadline", "kedge"),
    ("Tenor", "striker"),
    ("Carvel", "striker_carvel"),
    ("Samphire", "mattock"),
    ("Clinker", "mattock_clinker"),
    ("Trig", "adze"),
    ("Strake", "adze_strake"),
    ("Cornice", "icebeak"),
    ("Spindrift", "icebeak_spindrift"),
    ("Fetch", "conductor"),
    ("Dogwatch", "conductor_dogwatch"),
    ("Sedge", "gaff"),
    ("Gannet", "gaff_gannet"),
    ("Ballast", "stakemaul"),
    ("Bogle", "stakemaul_bogle"),
    ("Oddment", "sieve"),
];

/// Off: bots wear what comes with their outfits.
const BOTS_CHOOSE: bool = true;

/// Names in the settings file. A pickaxe is saved by its key, the others by their number.
const BACK: &str = "back";
const PICKAXE: &str = "pickaxe";
const GLIDER: &str = "glider";
const TRAIL: &str = "trail";

/// The player's choice from the settings file. What is missing or unknown comes with the outfit.
pub fn wear(config: &Config) -> Wear {
    let number = |name: &str| config.prefs.extra(name)?.parse().ok();
    let pickaxe = config.prefs.extra(PICKAXE).and_then(numbered);
    Wear { back: number(BACK), pickaxe, glider: number(GLIDER), trail: number(TRAIL), colours: colours::chosen(config), person: 0 }
}

pub fn choose_back(config: &mut Config, back: Option<u8>) {
    save_number(config, BACK, back);
}

pub fn choose_pickaxe(config: &mut Config, pickaxe: Option<u8>) {
    let key = pickaxe.map(|at| PICKAXES.get(at as usize).map_or("", |piece| piece.key));
    config.prefs.set_extra(PICKAXE, key.unwrap_or(WITH_OUTFIT));
}

pub fn choose_glider(config: &mut Config, glider: Option<u8>) {
    save_number(config, GLIDER, glider);
}

pub fn choose_trail(config: &mut Config, trail: Option<u8>) {
    save_number(config, TRAIL, trail);
}

/// Stands in the settings file for what comes with the outfit.
const WITH_OUTFIT: &str = "outfit";

pub(super) fn save_number(config: &mut Config, name: &str, number: Option<u8>) {
    config.prefs.set_extra(name, &number.map_or(WITH_OUTFIT.into(), |number| number.to_string()));
}

/// Gives some bots another pickaxe or something on the back, the same in every run with this seed. The first `team` actors
/// keep what they wore in the lobby.
pub fn dress_bots(actors: &mut [Actor], team: usize, seed: u64) {
    if !BOTS_CHOOSE {
        return;
    }
    for actor in actors.iter_mut().skip(team.max(1)) {
        let mut rng = Rng::new(seed ^ 0x3EA2 ^ ((actor.id as u64) << 20));
        let pickaxe = rng.below(PICKAXES.len()) as u8;
        let back = 1 + rng.below(BACKS.len()) as u8;
        actor.wear.pickaxe = rng.chance(0.5).then_some(pickaxe);
        actor.wear.back = (rng.chance(0.4) && backs::fits(actor.outfit)).then_some(back);
    }
}

/// Number of the pickaxe that an outfit brings along.
pub fn pickaxe_of(outfit: u8) -> u8 {
    let name = pal_character::OUTFIT_NAMES[outfit as usize % pal_character::OUTFITS_READY];
    let own = OF_OUTFIT.iter().find(|(outfit, _)| *outfit == name);
    own.and_then(|(_, key)| numbered(key)).unwrap_or(0)
}

/// Number of a pickaxe by its key.
pub fn numbered(key: &str) -> Option<u8> {
    PICKAXES.iter().position(|piece| piece.key == key).map(|at| at as u8)
}

/// Meshes of everything there is to wear and which pickaxe belongs to each outfit, looked up once.
pub struct Racks {
    pub backs: Backs,
    pickaxes: Vec<Option<MeshId>>,
    of_outfit: Vec<u8>,
}

impl Racks {
    pub fn new(reg: &MeshRegistry) -> Racks {
        let find = |piece: &Piece| {
            let id = reg.get(piece.mesh);
            if id.is_none() {
                crate::warn!("assets", "missing mesh {}", piece.mesh);
            }
            id
        };
        Racks {
            backs: Backs::new(reg),
            pickaxes: PICKAXES.iter().map(find).collect(),
            of_outfit: (0..pal_character::OUTFITS_READY as u8).map(pickaxe_of).collect(),
        }
    }

    /// The pickaxe in the hands of somebody with this outfit; the stock one where the chosen one is missing.
    pub fn pickaxe(&self, outfit: u8, wear: &Wear) -> Option<MeshId> {
        let own = self.pickaxes.get(self.number(outfit, wear)).copied().flatten();
        own.or_else(|| self.pickaxes.first().copied().flatten())
    }

    /// `Instance.fx.y` for the thing in his hands: a pickaxe in its second paint takes layer 1 of the textures, written as -1.
    pub fn paint(&self, held: MeshId, outfit: u8, wear: &Wear) -> f32 {
        let way = PICKAXES.get(self.number(outfit, wear)).map_or(0, |piece| piece.way);
        if self.pickaxe(outfit, wear) == Some(held) { -(way as f32) } else { 0.0 }
    }

    /// Everything somebody wears that has textures of its own.
    pub fn worn(&self, outfit: u8, wear: &Wear) -> Vec<Option<MeshId>> {
        vec![self.pickaxe(outfit, wear), self.backs.mesh(outfit, wear)]
    }

    /// Place in `PICKAXES`.
    fn number(&self, outfit: u8, wear: &Wear) -> usize {
        let brought = || self.of_outfit.get(outfit as usize % self.of_outfit.len().max(1)).copied().unwrap_or(0);
        wear.pickaxe.unwrap_or_else(brought) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::MeshData;

    #[test]
    fn a_choice_survives_the_settings_file() {
        let read = |config: &Config| wear(&Config::parse(config.text().as_bytes()));
        let mut config = Config::default();
        assert_eq!(read(&config), Wear::default());
        choose_back(&mut config, Some(4));
        choose_pickaxe(&mut config, Some(1));
        choose_glider(&mut config, Some(0));
        choose_trail(&mut config, Some(2));
        assert_eq!(read(&config), Wear { back: Some(4), pickaxe: Some(1), glider: Some(0), trail: Some(2), ..Default::default() });
        choose_glider(&mut config, None);
        choose_pickaxe(&mut config, Some(200));
        assert_eq!(read(&config), Wear { back: Some(4), pickaxe: None, glider: None, trail: Some(2), ..Default::default() });
    }

    #[test]
    fn an_outfit_brings_its_pickaxe_until_another_is_chosen() {
        let mut reg = MeshRegistry::new();
        for piece in PICKAXES.iter().filter(|p| p.way == 0) {
            reg.add_lods(piece.mesh, vec![(MeshData::default(), 10.0)], Vec::new());
        }
        let (stock, kedge) = (reg.get(PICKAXES[0].mesh), reg.get(PICKAXES[1].mesh));
        let racks = Racks { of_outfit: vec![0, 1, 2], ..Racks::new(&reg) };
        let chosen = |pickaxe| Wear { pickaxe, ..Default::default() };
        assert!(stock.is_some() && kedge.is_some());
        assert_eq!(racks.pickaxe(0, &chosen(None)), stock);
        assert_eq!(racks.pickaxe(1, &chosen(None)), kedge);
        assert_eq!(racks.pickaxe(1, &chosen(Some(0))), stock);
        assert_eq!(racks.pickaxe(0, &chosen(Some(1))), kedge);
        // a number from a newer game
        assert_eq!(racks.pickaxe(0, &chosen(Some(99))), stock);
        // Davit's orange anchor is the second paint; the same paint must not reach a gun or another pickaxe
        let crane = racks.pickaxe(2, &chosen(None)).unwrap_or(MeshId(0));
        assert_eq!(racks.paint(crane, 2, &chosen(None)), -1.0);
        assert_eq!(racks.paint(crane, 0, &chosen(None)), 0.0);
    }

    #[test]
    fn the_lists_fit_together() {
        for (index, piece) in PICKAXES.iter().enumerate() {
            assert!(piece.key != WITH_OUTFIT && numbered(piece.key) == Some(index as u8), "{}", piece.key);
        }
        for (outfit, key) in OF_OUTFIT {
            assert!(numbered(key).is_some(), "{outfit} brings {key}, which is no pickaxe");
        }
    }
}
