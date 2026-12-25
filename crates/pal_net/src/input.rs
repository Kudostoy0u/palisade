//! What a player sends: buttons and view angles, one per tick, and the moment at which they see the others.
use crate::{bits::*, fields::*};
use pal_core::*;
use pal_sim::net::Cmd;

pub const PIECES: [Option<PieceKind>; 5] = [None, Some(PieceKind::Wall), Some(PieceKind::Floor), Some(PieceKind::Ramp), Some(PieceKind::Pyramid)];
#[derive(Clone, Copy, Debug, Default)]
pub struct NetInput { pub frame: InputFrame, pub cmd: Option<Cmd>, /// how many sixteenths of a tick before its own tick the player sees the others
    pub behind: u16 }
impl Fields for NetInput {
    fn visit(&mut self, c: &mut Cx) {
        let f = &mut self.frame;
        c.q(&mut f.mv.x, -1.0, 1.0, 7); c.q(&mut f.mv.y, -1.0, 1.0, 7); c.angle(&mut f.yaw, 18); c.q(&mut f.pitch, -1.55, 1.55, 17); c.u16(&mut self.behind, 10); c.b(&mut f.fire);
        for b in [&mut f.jump, &mut f.sprint, &mut f.ads, &mut f.use_held, &mut f.crouch_pressed, &mut f.edit_pressed] { c.b(b) }
        for b in [&mut f.jump_pressed, &mut f.fire_pressed, &mut f.use_pressed, &mut f.reload_pressed, &mut f.rotate_pressed, &mut f.cycle_material] { c.b(b) }
        let mut slot = f.select_slot.map_or(0, |s| s.min(5) as u32 + 1); c.u(&mut slot, 3); f.select_slot = slot.checked_sub(1).map(|s| s.min(5) as u8);
        let mut d = (f.slot_delta.clamp(-7, 7) + 8) as u32; c.u(&mut d, 4); f.slot_delta = (d as i8 - 8).max(-7); c.b(&mut f.drop_pressed); c.b(&mut f.build_toggle); c.e(&mut f.build_piece, &PIECES, 3);
        // 0 = none; a number nobody knows is none as well
        let mut e = f.emote.map_or(0, |e| e as u32 + 1); c.u(&mut e, 8); f.emote = e.checked_sub(1).and_then(|k| Emote::ALL.get(k as usize).copied());
        let mut k = match self.cmd { None => 0, Some(Cmd::Drop(s)) => 1 | (s as u32 & 7) << 2, Some(Cmd::Swap(a, b)) => 2 | (a as u32 & 7) << 2 | (b as u32 & 7) << 5, Some(Cmd::Watch(a)) => 3 | (a as u32 & 127) << 2 }; c.u(&mut k, 9);
        self.cmd = match k & 3 { 1 => Some(Cmd::Drop((k >> 2 & 7) as u8)), 2 => Some(Cmd::Swap((k >> 2 & 7) as u8, (k >> 5 & 7) as u8)), 3 => Some(Cmd::Watch((k >> 2 & 127) as u8)), _ => None };
    }
}
impl NetInput {
    /// Exactly what the server will get. The client must predict with this, not with what the mouse said.
    pub fn rounded(&self) -> NetInput { NetInput::unpack(&self.pack()) }
    /// For a tick whose input did not arrive: buttons that are held stay held, presses are not repeated.
    pub fn held(&self) -> NetInput { let f = &self.frame; NetInput { cmd: None, behind: self.behind, frame: InputFrame { mv: f.mv, yaw: f.yaw, pitch: f.pitch, jump: f.jump, sprint: f.sprint, fire: f.fire, ads: f.ads, use_held: f.use_held, ..Default::default() } } }
}
/// At most this many inputs in one packet, and at most this far ahead of the server.
pub const MAX_INPUTS: usize = 30;
#[derive(Clone, Debug, Default)]
pub struct InputPacket { /// newest snapshot received, and which of the 32 sent before it (bit k = `ack - 2(k + 1)`)
    pub ack: u32, pub mask: u32, /// tick of the first input
    pub first: u32, pub inputs: Vec<NetInput> }
impl InputPacket {
    pub fn write(&self, w: &mut Writer) {
        w.bits(self.ack, 32); w.bits(self.mask, 32); w.bits(self.first, 32); w.bits(self.inputs.len().min(MAX_INPUTS) as u32, 5); let wd = NetInput::widths(); let mut base = vec![];
        for i in self.inputs.iter().take(MAX_INPUTS) { let v = i.pack(); put_delta(w, &wd, &base, &v); base = v }
    }
    pub fn read(r: &mut Reader) -> Option<InputPacket> {
        let (ack, mask, first, n) = (r.bits(32)?, r.bits(32)?, r.bits(32)?, r.bits(5)? as usize); if n > MAX_INPUTS { return None } let wd = NetInput::widths(); let mut base = vec![]; let mut inputs = Vec::with_capacity(n);
        for _ in 0..n { base = get_delta(r, &wd, &base)?; inputs.push(NetInput::unpack(&base)) } Some(InputPacket { ack, mask, first, inputs })
    }
}
