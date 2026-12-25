//! The semi-automatic shotgun as players carry it ("gear/tac"): the model of tactical_shotgun.rs plus the cartridge that is pushed into its belly.
//! A file of its own, because two other guns take shapes from tactical_shotgun.rs: a change there would cost their painted packs as well.
use super::tactical_shotgun as model;
use super::*;

pub const S: Sockets = model::S;
/// Shotgun shell: brass head and red hull, the same paints as in the model.
const HULL: Pt = pt(Mat::Plastic, 0x9A2A24, 0.0); const BRASS: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.0);
/// Height at which the shell waits above the closed gate, and where its rear end lies.
const SHELL: f32 = 0.0615; const REAR: f32 = 0.1390;
/// Order of `groups` without the body. The shell goes straight down out of the loading port and comes back the same way, once per round.
pub const PARTS: &[Part] = &[
    model::PARTS[0], model::PARTS[1], model::PARTS[2],
    Part { name: "shell", motion: Motion::Leave, moves: Moves::Reload, pivot: g(0.0, SHELL, 0.1700), axis: Vec3::NEG_Y, travel: 0.045, hand: Some(g(-0.0102, SHELL, 0.1700)) },
];
/// The whole gun at rest. The shell is out of sight then, so it is only in the pieces.
pub fn build() -> Built { model::build() }
pub fn lods() -> Vec<(MeshData, f32)> { model::lods() }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, q) in groups() { a.add(q.0); } a }
pub fn groups() -> [(&'static str, Asm); 5] { let [body, bolt, trigger, gate] = model::groups(); let mut s = Asm::default(); shell(&mut s); [body, bolt, trigger, gate, ("shell", s)] }
fn shell(a: &mut Asm) {
    a.add(turn(&[(0.0, 0.0), (0.0112, 0.0), (0.0112, 0.0018), (0.0103, 0.0020), (0.0103, 0.0125), (0.0, 0.0125)], 0.0, 14).fwd().go(0.0, SHELL, REAR).pt(BRASS));
    a.add(turn(&[(0.0, 0.0), (0.0101, 0.0), (0.0101, 0.0490), (0.0082, 0.0515), (0.0, 0.0500)], 0.0, 14).fwd().go(0.0, SHELL, REAR + 0.0124).pt(HULL));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tactical_shell_waits_inside_and_leaves_the_gun() {
        let g = groups(); assert!(g.iter().skip(1).map(|q| q.0).eq(PARTS.iter().map(|p| p.name)), "pieces and their movements are in one order");
        let (lo, hi) = g[4].1 .0.bounds(); let (below, _) = g[3].1 .0.bounds(); println!("shell {lo} {hi}, gate from {}", below.y);
        assert!(lo.x.abs() < 0.0122 && lo.y > 0.0500, "inside the port, above the gate"); assert!(hi.y - PARTS[3].travel < below.y - 0.005, "clear of the gun at the end of its way");
        let l = lods(); println!("tac lods {:?}", l.iter().map(|x| x.0.tris()).collect::<Vec<_>>()); assert!(l[0].0.tris() <= 15_000 && l.windows(2).all(|w| w[1].0.tris() < w[0].0.tris()));
    }
}
