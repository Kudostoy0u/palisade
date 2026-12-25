//! `register` builds the models side by side. Whoever else builds on the same threads, and whoever waits for whom, the same meshes must come out
//! (24 Dec, QA-082: the flying rocket was sometimes built with the few sides of the launcher's far version).
use pal_core::{MeshAsset, MeshRegistry};
use pal_gear::parts::rocket_launcher as launcher;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

fn pool(threads: usize) -> rayon::ThreadPool { rayon::ThreadPoolBuilder::new().num_threads(threads).build().expect("a thread pool") }
fn register() -> MeshRegistry { let mut r = MeshRegistry::new(); pal_gear::register(&mut r); r }
fn tris(m: &MeshAsset) -> Vec<usize> { m.lods.iter().map(|l| l.tris()).collect() }
/// Triangles of the rocket's unfinished round parts: they change with the number of sides, and nothing in them runs in parallel.
fn rocket() -> usize { launcher::groups()[1].1.0.tris() }

#[test] fn the_same_meshes_whoever_builds_beside_them() {
    // one thread takes up nobody else's work while it waits: this is how the meshes are meant
    let (alone, full) = (pool(1).install(register), rocket()); let mut bad = vec![];
    for threads in [4, 8] {
        // Rockets come in from outside until `register` is done. Idle threads first help with what is begun and take a rocket last,
        // so a thread of `register` that waits for its helpers ends up with one.
        let (done, queued, odd, built) = (AtomicBool::new(false), AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0)); let mut busy = MeshRegistry::new();
        pool(threads).in_place_scope(|s| {
            s.spawn(|_| { busy = register(); done.store(true, SeqCst) });
            while !done.load(SeqCst) {
                if queued.load(SeqCst) > 32 { std::thread::sleep(std::time::Duration::from_micros(200)); continue }
                queued.fetch_add(1, SeqCst); s.spawn(|_| { if rocket() != full { odd.fetch_add(1, SeqCst); } built.fetch_add(1, SeqCst); queued.fetch_sub(1, SeqCst); });
            }
        });
        let (odd, built) = (odd.into_inner(), built.into_inner()); println!("{threads} threads: {built} rockets beside register, {odd} of them wrong");
        if odd > 0 { bad.push(format!("{threads} threads: {odd} of {built} rockets with another number of sides")) }
        assert_eq!(alone.meshes.len(), busy.meshes.len());
        for (a, b) in alone.meshes.iter().zip(&busy.meshes) { if a.name != b.name || tris(a) != tris(b) { bad.push(format!("{threads} threads, {}: {:?} instead of {:?}", b.name, tris(b), tris(a))) } }
        if bad.is_empty() && alone.to_bytes() != busy.to_bytes() { bad.push(format!("{threads} threads: same triangle counts, other contents")) }
    }
    for n in ["gear/rocket", "gear/ammo_rockets"] { println!("{n}: {:?}", alone.get(n).map(|i| tris(alone.asset(i)))) }
    assert!(bad.is_empty(), "register depends on what runs beside it:\n{}", bad.join("\n"));
}
