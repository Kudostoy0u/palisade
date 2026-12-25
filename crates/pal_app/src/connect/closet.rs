//! Baked textures of the things to wear (pickaxes, gliders, back pieces). There are many of them, each about 22 MB, and in a match
//! only the player's own ones are ever seen from close by. So everything starts without its largest level, a quarter of the memory,
//! and what the player wears is read again in full in the background.
use crate::gfx::Renderer;
use crate::wings::{Flier, Wings};
use pal_core::hero::{HeroPack, HeroSet};
use pal_core::{MeshId, MeshRegistry};
use pal_gear::gliders;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::{Mutex, PoisonError};

/// Off: every pack stays in memory in full.
const ON: bool = true;
/// The first letters of the meshes that this is about. The stock pickaxe and glider are not among them: nearly everybody has them.
const WEARABLE: [&str; 3] = ["gear/pickaxe_", "gear/glider_", "gear/back_"];
/// How many of the largest levels are left out: 1 = 1024 instead of 2048 pixels.
const SMALLER: u32 = 1;

/// One pack on the disk and the meshes that are drawn with it.
struct Pack {
    file: PathBuf,
    meshes: Vec<String>,
    full: bool,
}

#[derive(Default)]
pub struct Closet {
    packs: Vec<Pack>,
    /// Numbers in `packs` that somebody reads at the moment, and whether in full.
    reading: Option<Reading>,
}

struct Reading {
    work: Vec<(usize, bool)>,
    /// Behind a lock only so that the assets can be read from several threads.
    result: Mutex<Receiver<Vec<HeroSet>>>,
}

/// Every mesh of the glider that somebody flies, for [`Closet::show`].
pub fn glider(wings: &Wings, reg: &MeshRegistry, flier: Flier) -> Vec<Option<MeshId>> {
    let Some(own) = wings.of(flier).and_then(|pick| gliders::ALL.get(pick.number() as usize - 1)) else { return Vec::new() };
    std::iter::once(&own.whole).chain(own.pieces).map(|mesh| reg.get(mesh)).collect()
}

fn megabytes<'a>(sets: impl Iterator<Item = &'a HeroSet>) -> usize {
    sets.map(|set| set.albedo.len() + set.normal.len() + set.orm.len()).sum::<usize>() >> 20
}

fn wearable(set: &HeroSet) -> bool {
    WEARABLE.iter().any(|start| set.name.starts_with(start))
}

impl Closet {
    /// Makes everything wearable in `sets` smaller. `from` = the file of every set, in the same order.
    pub fn new(sets: &mut [HeroSet], from: Vec<PathBuf>) -> Closet {
        let mut closet = Closet::default();
        if !ON {
            return closet;
        }
        let before = megabytes(sets.iter());
        for (set, file) in sets.iter_mut().zip(from).filter(|(set, _)| wearable(set)) {
            let drawn = std::iter::once(&set.name).chain(&set.also).cloned();
            match closet.packs.iter_mut().find(|pack| pack.file == file) {
                Some(pack) => pack.meshes.extend(drawn),
                None => closet.packs.push(Pack { meshes: drawn.collect(), file, full: false }),
            }
            *set = set.coarser(SMALLER);
        }
        let after = megabytes(sets.iter());
        crate::info!("assets", "baked textures: {after} MB instead of {before} MB, {} packs smaller until worn", closet.packs.len());
        closet
    }

    /// Once per frame: `worn` = what the player wears. Costs nothing while that stays the same. Returns whether pictures changed.
    pub fn show(&mut self, worn: &[Option<MeshId>], reg: &MeshRegistry, renderer: &mut Renderer) -> bool {
        if let Some(reading) = &mut self.reading {
            let sets = match reading.result.get_mut().unwrap_or_else(PoisonError::into_inner).try_recv() {
                Ok(sets) => sets,
                Err(TryRecvError::Empty) => return false,
                // the thread is gone without an answer: what is there stays, and is not asked for again
                Err(TryRecvError::Disconnected) => Vec::new(),
            };
            for (pack, full) in self.reading.take().into_iter().flat_map(|reading| reading.work) {
                self.packs[pack].full = full;
            }
            if let Err(e) = renderer.set_hero(reg, &sets) {
                crate::warn!("assets", "textures of worn things: {e}");
            }
            return !sets.is_empty();
        }
        let work = self.work(|mesh| reg.get(mesh).is_some_and(|id| worn.contains(&Some(id))));
        if !work.is_empty() {
            self.read(work);
        }
        false
    }

    /// Which packs have the wrong size.
    fn work(&self, worn: impl Fn(&str) -> bool) -> Vec<(usize, bool)> {
        let wanted = self.packs.iter().map(|pack| pack.meshes.iter().any(|mesh| worn(mesh)));
        let wrong = self.packs.iter().zip(wanted).enumerate().filter(|(_, (pack, full))| pack.full != *full);
        wrong.map(|(index, (_, full))| (index, full)).collect()
    }

    fn read(&mut self, work: Vec<(usize, bool)>) {
        let files: Vec<(PathBuf, bool)> = work.iter().map(|(pack, full)| (self.packs[*pack].file.clone(), *full)).collect();
        let (answer, result) = channel();
        let job = move || {
            let mut sets = Vec::new();
            for (file, full) in files {
                let Some(pack) = HeroPack::load(&file) else {
                    crate::warn!("assets", "cannot read {} again", file.display());
                    continue;
                };
                let wearable = pack.sets.into_iter().filter(wearable);
                sets.extend(wearable.map(|set| if full { set } else { set.coarser(SMALLER) }));
            }
            let _ = answer.send(sets);
        };
        match std::thread::Builder::new().name("closet".into()).spawn(job) {
            Ok(_) => self.reading = Some(Reading { work, result: Mutex::new(result) }),
            Err(e) => {
                crate::warn!("assets", "no thread for textures: {e}");
                work.into_iter().for_each(|(pack, full)| self.packs[pack].full = full);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(name: &str) -> HeroSet {
        let mut set = HeroSet { name: name.into(), size: 64, mips: 7, ways: 2, lods: 1, ..Default::default() };
        let layer = set.layer_bytes();
        (set.albedo, set.normal, set.orm) = (vec![1; 2 * layer], vec![2; layer], vec![3; layer]);
        set
    }

    #[test]
    fn only_things_to_choose_get_smaller() {
        let mut sets = vec![set("gear/pickaxe"), set("gear/pickaxe_kedge"), set("body/datum"), set("gear/back_bird_box")];
        let closet = Closet::new(&mut sets, ["a", "b", "c", "d"].map(PathBuf::from).to_vec());
        assert_eq!(sets.iter().map(|set| set.size).collect::<Vec<_>>(), [64, 32, 64, 32]);
        assert!(sets.iter().all(HeroSet::valid));
        assert_eq!(closet.packs.len(), 2);
        assert!(closet.work(|_| false).is_empty());
        assert_eq!(closet.work(|mesh| mesh == "gear/back_bird_box"), [(1, true)]);
    }

    #[test]
    fn what_is_put_on_comes_in_full_and_what_is_taken_off_goes_back() {
        let file = std::env::temp_dir().join(format!("pal_closet_{}.bin", std::process::id()));
        let mut reg = MeshRegistry::new();
        let kedge = reg.add_lods("gear/pickaxe_kedge", vec![(pal_core::MeshData::default(), 10.0)], Vec::new());
        let pack = HeroPack { sets: vec![set("gear/pickaxe_kedge")], ..Default::default() };
        pack.save(&file).expect("the test writes its own pack");
        let mut closet = Closet::new(&mut [set("gear/pickaxe_kedge")], vec![file.clone()]);
        let mut read = |closet: &mut Closet, worn: bool| {
            let work = closet.work(|_| worn);
            closet.read(work.clone());
            let reading = closet.reading.take().expect("nothing is read");
            let sets = reading.result.into_inner().expect("poisoned").recv().expect("no answer");
            closet.packs[0].full = worn;
            (work, sets[0].size)
        };
        assert_eq!(read(&mut closet, true), (vec![(0, true)], 64));
        assert_eq!(read(&mut closet, false), (vec![(0, false)], 32));
        assert!(reg.get("gear/pickaxe_kedge") == Some(kedge));
        let _ = std::fs::remove_file(file);
    }
}
