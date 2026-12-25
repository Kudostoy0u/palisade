//! Local match journals. Inputs use exact float bits, not network quantization.
//! No renderer state or credentials enter the offline format. One build per folder.
use crate::{
    cli::Start,
    connect::{online::Join, replay::Replay, teams::Lineup},
    play::{Match, MatchCfg},
};
use pal_core::{scene::Camera, *};
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const HEADER: usize = 40;
const STEP: usize = 24;
pub fn folder(support: &Path) -> PathBuf {
    support.join("Replays").join("18")
}
pub fn list(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let stamp = p.file_stem()?.to_str()?.strip_prefix("match-")?.parse::<u128>().ok()?;
            if !matches!(p.extension()?.to_str()?, "local" | "party") || !e.file_type().ok()?.is_file() {
                return None;
            }
            Some((stamp, p))
        })
        .collect();
    files.sort_by_key(|e| std::cmp::Reverse(e.0));
    files.into_iter().map(|e| e.1).collect()
}
pub fn destination(support: &Path, net: bool) -> Option<PathBuf> {
    let dir = folder(support);
    fs::create_dir_all(&dir).ok()?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_millis();
    Some(dir.join(format!("match-{stamp}.{}", if net { "party" } else { "local" })))
}
pub fn trim(support: &Path) {
    let mut size = 0;
    for (i, p) in list(&folder(support)).iter().enumerate() {
        size += p.metadata().map_or(0, |m| m.len());
        if i >= 12 || (i > 0 && size > 1_000_000_000) {
            let _ = fs::remove_file(p);
        }
    }
}
pub fn label(p: &Path) -> String {
    let seconds = p
        .file_stem()
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_prefix("match-"))
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or_default()
        / 1000;
    let age = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .saturating_sub(seconds);
    let ago = match age {
        0..60 => "just now".to_owned(),
        60..3600 => format!("{} min ago", age / 60),
        3600..86400 => format!("{} hr ago", age / 3600),
        _ => format!("{} days ago", age / 86400),
    };
    let bytes = p.metadata().map_or(0, |m| m.len());
    if is_net(p) {
        format!("Party     /     {ago}     /     {:.1} MB", bytes as f32 / 1e6)
    } else {
        let sec = bytes.saturating_sub(HEADER as u64) / STEP as u64 / 60;
        format!("Island     /     {ago}     /     {}:{:02}", sec / 60, sec % 60)
    }
}
fn is_net(p: &Path) -> bool {
    p.extension().is_some_and(|x| x == "party")
}

pub struct Journal(BufWriter<File>);
impl Journal {
    pub fn create(p: &Path, m: &Match, own: f32) -> std::io::Result<Self> {
        let mut j = Self(BufWriter::new(File::create_new(p)?));
        j.0.write_all(&header(&m.cfg, m.me().wear, own))?;
        Ok(j)
    }
    pub fn write(dst: &mut Option<Self>, record: &[u8; STEP]) {
        if let Some(j) = dst {
            if let Err(e) = j.0.write_all(record) {
                crate::warn!("replay", "recording stopped: {e}");
                *dst = None
            }
        }
    }
}
fn header(c: &MatchCfg, w: Wear, own: f32) -> [u8; HEADER] {
    let mut h = [0; HEADER];
    h[..4].copy_from_slice(b"PR18");
    h[4..12].copy_from_slice(&c.seed.to_le_bytes());
    h[12..16].copy_from_slice(&c.skill.to_le_bytes());
    h[16..20].copy_from_slice(&own.to_le_bytes());
    let plan = &c.lineup.plan;
    h[20..27].copy_from_slice(&[
        c.mode.team as u8,
        c.mode.build as u8,
        c.outfit,
        plan.actors() as u8,
        plan.team_of.iter().take_while(|&&i| i == 0).count() as u8,
        c.lineup.outfits.len() as u8,
        match c.start {
            Start::Ground => 1,
            Start::Air => 2,
            _ => 0,
        },
    ]);
    for (dst, v) in h[27..31].iter_mut().zip(&c.lineup.outfits) {
        *dst = *v
    }
    h[31..36].copy_from_slice(&[w.back, w.pickaxe, w.glider, w.trail, w.colours].map(|v| v.unwrap_or(255)));
    h[36] = w.person;
    h
}
fn float(b: &[u8]) -> f32 {
    f32::from_le_bytes(b[..4].try_into().unwrap())
}
fn parse(h: &[u8]) -> Option<(MatchCfg, Wear, f32)> {
    if h.get(..HEADER)?[..4] != *b"PR18" {
        return None;
    }
    let seed = u64::from_le_bytes(h[4..12].try_into().ok()?);
    let skill = float(&h[12..]);
    let own = float(&h[16..]);
    let team = *TeamSize::ALL.get(h[20] as usize)?;
    let count = h[23] as usize;
    let seats = h[24] as usize;
    if !(1..=64).contains(&count)
        || !(1..=team.people()).contains(&seats)
        || seats > count
        || h[25] > 4
        || !(0.0..=1.0).contains(&own)
        || !(0.0..=1.0).contains(&skill)
    {
        return None;
    }
    let plan = TeamPlan::new(team, seats, (count + team.people() - seats) as u32);
    let outfits = h[27..27 + h[25] as usize].to_vec();
    if plan.actors() != count
        || outfits
            .iter()
            .chain([&h[22]])
            .any(|&o| o as usize >= pal_character::OUTFITS_READY)
    {
        return None;
    }
    let cfg = MatchCfg {
        lineup: Lineup { plan, outfits },
        mode: MatchMode { team, build: h[21] != 0 },
        seed,
        skill,
        start: match h[26] {
            1 => Start::Ground,
            2 => Start::Air,
            _ => Start::Transport,
        },
        autoplay: false,
        outfit: h[22],
        time_scale: 1.,
        realtime: true,
        join: None,
    };
    let opt = |v: u8| (v != 255).then_some(v);
    Some((
        cfg,
        Wear {
            back: opt(h[31]),
            pickaxe: opt(h[32]),
            glider: opt(h[33]),
            trail: opt(h[34]),
            colours: opt(h[35]),
            person: h[36],
        },
        own,
    ))
}
pub fn encode(f: InputFrame, closer: bool) -> [u8; STEP] {
    let mut b = [0; STEP];
    for (chunk, v) in b[1..17].chunks_exact_mut(4).zip([f.mv.x, f.mv.y, f.yaw, f.pitch]) {
        chunk.copy_from_slice(&v.to_le_bytes());
    }
    let flags = [
        f.jump,
        f.jump_pressed,
        f.sprint,
        f.crouch_pressed,
        f.fire,
        f.fire_pressed,
        f.ads,
        f.reload_pressed,
        f.use_held,
        f.use_pressed,
        f.drop_pressed,
        f.build_toggle,
        f.rotate_pressed,
        f.cycle_material,
        f.edit_pressed,
        closer,
    ];
    for (i, x) in flags.iter().enumerate() {
        b[17 + i / 8] |= (*x as u8) << (i % 8)
    }
    b[19] = f.select_slot.unwrap_or(255);
    b[20] = f.slot_delta as u8;
    b[21] = pal_net::input::PIECES
        .iter()
        .position(|p| p == &f.build_piece)
        .unwrap_or_default() as u8;
    b[22] = f.emote.map_or(255, |x| x as u8);
    b
}
fn decode(b: &[u8]) -> Option<(InputFrame, bool)> {
    let flag = |i: usize| b[17 + i / 8] & (1u8 << (i % 8)) != 0;
    let mv = vec2(float(&b[1..]), float(&b[5..]));
    let yaw = float(&b[9..]);
    let pitch = float(&b[13..]);
    if !mv.is_finite() || !yaw.is_finite() || !pitch.is_finite() {
        return None;
    }
    Some((
        InputFrame {
            mv,
            yaw,
            pitch,
            jump: flag(0),
            jump_pressed: flag(1),
            sprint: flag(2),
            crouch_pressed: flag(3),
            fire: flag(4),
            fire_pressed: flag(5),
            ads: flag(6),
            reload_pressed: flag(7),
            use_held: flag(8),
            use_pressed: flag(9),
            drop_pressed: flag(10),
            build_toggle: flag(11),
            rotate_pressed: flag(12),
            cycle_material: flag(13),
            edit_pressed: flag(14),
            select_slot: (b[19] <= 5).then_some(b[19]),
            slot_delta: b[20] as i8,
            build_piece: *pal_net::input::PIECES.get(b[21] as usize)?,
            emote: Emote::ALL.get(b[22] as usize).copied(),
        },
        flag(15),
    ))
}
pub fn command(kind: u8, a: u8, b: u8) -> [u8; STEP] {
    let mut bytes = [0; STEP];
    bytes[..3].copy_from_slice(&[kind, a, b]);
    bytes
}
pub fn marker(p: Option<Vec2>) -> [u8; STEP] {
    let mut b = command(3, p.is_some() as u8, 0);
    if let Some(p) = p {
        b[2..6].copy_from_slice(&p.x.to_le_bytes());
        b[6..10].copy_from_slice(&p.y.to_le_bytes())
    }
    b
}
pub struct Playback {
    pub path: PathBuf,
    bytes: Vec<u8>,
    at: usize,
    pub ticks: u32,
    pub target: u32,
    pub ended: bool,
    pub paused: bool,
    pub speed: usize,
    pub lens: usize,
    pub orbit: Vec2,
    pub clean: bool,
    pub wear: Option<Wear>,
    pub own: f32,
}
pub const RATES: [f32; 6] = [0.25, 0.5, 1., 2., 4., 8.];
impl Playback {
    pub fn load(path: PathBuf, mut cfg: MatchCfg) -> Result<(MatchCfg, Self), String> {
        let mut bytes = vec![];
        let mut own = cfg.skill;
        let mut wear = None;
        if is_net(&path) {
            cfg.join = Some(Join {
                server: std::net::SocketAddr::from(([127, 0, 0, 1], 0)).into(),
                name: "Replay".into(),
                line: [0.; 3],
                key: Default::default(),
                replay: Replay::Show(path.clone()),
            });
        } else {
            if path.metadata().map_err(|e| e.to_string())?.len() > 16 * 1024 * 1024 {
                return Err("Recording too large".into());
            }
            bytes = fs::read(&path).map_err(|e| e.to_string())?;
            let (local, w, s) = parse(&bytes).ok_or("Damaged recording")?;
            if bytes.len() < HEADER + STEP {
                return Err("Recording ended before play".into());
            }
            cfg = local;
            wear = Some(w);
            own = s;
        }
        Ok((
            cfg,
            Self {
                path,
                bytes,
                at: HEADER,
                ticks: 0,
                target: 0,
                ended: false,
                paused: false,
                speed: 2,
                lens: 0,
                orbit: vec2(0., -0.23),
                clean: false,
                wear,
                own,
            },
        ))
    }
    pub fn rate(&self) -> f32 {
        if self.ended {
            0.
        } else if self.target > self.ticks {
            16.
        } else if self.paused {
            0.
        } else {
            RATES[self.speed]
        }
    }
    pub fn read(&mut self, sim: &mut pal_sim::Sim, ai: &mut Option<pal_ai::AiDirector>) -> Option<(InputFrame, bool)> {
        loop {
            let b = self.bytes.get(self.at..self.at + STEP)?;
            self.at += STEP;
            match b[0] {
                0 => return decode(b),
                1 if b[1] <= 5 && b[2] <= 5 => sim.swap_slots(0, b[1], b[2]),
                2 if b[1] <= 5 => sim.drop_slot(0, b[1]),
                3 => {
                    if let Some(ai) = ai {
                        let p = vec2(float(&b[2..]), float(&b[6..]));
                        ai.set_wish(0, (b[1] != 0 && p.is_finite()).then_some(p))
                    }
                }
                _ => return None,
            }
        }
    }
    pub fn camera(&self, m: &Match, mut c: Camera) -> Camera {
        let a = m.viewed();
        if matches!(a.mv.mode, MoveMode::Transport | MoveMode::Vehicle) || !a.alive {
            return c;
        }
        let p = m.pose(m.view_of as usize);
        if self.lens == 1 {
            c.pos = p.vis + a.mv.eye() - a.mv.pos;
            c.rot = math::look_rot(p.yaw + p.recoil.y, p.pitch + p.recoil.x);
            c.near = 0.04;
        } else if self.lens == 2 {
            let anchor = p.vis + Vec3::Y * 1.1;
            c.rot = math::look_rot(self.orbit.x, self.orbit.y);
            c.fov_y = 0.77;
            let distance = m
                .sim
                .phys
                .raycast(anchor, -c.fwd(), 5., |_| false)
                .map_or(5., |hit| (hit.pos.distance(anchor) - 0.15).max(0.12));
            c.pos = anchor - c.fwd() * distance;
        }
        c
    }
    pub fn title(&self) -> String {
        let sec = self.ticks / 60;
        let status = if self.ended {
            "End"
        } else if self.target > self.ticks {
            "Seeking"
        } else if self.paused {
            "Paused"
        } else {
            "Replay"
        };
        format!(
            "{status}    {:02}:{:02}    /    {}    /    {}x",
            sec / 60,
            sec % 60,
            ["Follow", "First person", "Orbit"][self.lens],
            RATES[self.speed]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_precision_input() {
        let mut f = InputFrame {
            mv: vec2(0.000312, -0.9722),
            yaw: 1.1234567,
            pitch: -1.0098765,
            slot_delta: -2,
            select_slot: Some(5),
            jump_pressed: true,
            ads: true,
            use_pressed: true,
            cycle_material: true,
            edit_pressed: true,
            build_piece: Some(PieceKind::Floor),
            ..Default::default()
        };
        for emote in Emote::ALL {
            f.emote = Some(emote);
            let bytes = encode(f, true);
            let (got, closer) = decode(&bytes).unwrap();
            assert_eq!(format!("{got:?}"), format!("{f:?}"));
            assert!(closer)
        }
    }
    #[test]
    fn roundtrip_settings() {
        for mode in MatchMode::ALL {
            for people in 1..=mode.team.people() {
                let lineup = Lineup {
                    plan: TeamPlan::new(mode.team, people, mode.players(50)),
                    outfits: vec![1; people],
                };
                let cfg = MatchCfg {
                    lineup,
                    mode,
                    seed: u64::MAX,
                    skill: 0.25,
                    start: Start::Transport,
                    autoplay: false,
                    outfit: 1,
                    time_scale: 1.,
                    realtime: true,
                    join: None,
                };
                let wear = Wear {
                    back: Some(3),
                    pickaxe: Some(2),
                    ..Default::default()
                };
                let bytes = header(&cfg, wear, 0.65);
                let (copy, w, s) = parse(&bytes).unwrap();
                assert_eq!(copy.mode, mode);
                assert_eq!(copy.seed, cfg.seed);
                assert_eq!(copy.skill, cfg.skill);
                assert_eq!(copy.lineup.plan.team_of, cfg.lineup.plan.team_of);
                assert_eq!(copy.lineup.outfits, cfg.lineup.outfits);
                assert_eq!(wear, w);
                assert_eq!(s, 0.65);
                for n in 0..HEADER {
                    assert!(parse(&bytes[..n]).is_none())
                }
            }
        }
    }
}
