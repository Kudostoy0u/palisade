//! The match server, one match, for this machine only (127.0.0.1). `pal_server [--port 7177] [--actors 50] [--seed 7] [--island 1] [--minutes 0] [--ground] [--kit] [--lobby]`
//! `--pack FOLDER` writes the finished island and ends. `--public --port 7177 --run FOLDER` is the server on the internet: the lobby behind the encrypted line,
//! with the island from the folder `island` beside the program.
//! `--self-play 6 --minutes 15 [--run FOLDER] [--island 1]` opens no port and lets invented players keep six matches busy, to measure the machine; never with `--public`.
//! `--build` prints the number that server and game must share.
//! `--near line|hook|pad|spring|fuel|fish|food|cache|car`, for tests: like `--kit`, but beside one of these things, with everything it takes; the first player uses it, the next ones stand by.
//! `--kit`, for tests: players stand together on open ground with a rifle and material.
use pal_line::keys::Pair;
use pal_server::{crowd::Crowd, door::Door, hall::{Hall, Plan}, host::Host, island, load::{self, Load}, post::Post, random::Source, room::Room, serve, way::Way};
use std::{net::Ipv4Addr, path::{Path, PathBuf}};
use pal_core::*;
use std::time::{Duration, Instant};
/// The n-th player to come in: beside the others, armed.
fn kit(room: &mut Room, n: usize) {
    let Some(me) = room.seats.get(n).map(|s| s.me as usize) else { return }; let s = &mut room.host.sim; let c = open(s); let p = c + vec3(n as f32 * 3.0, 0.0, 0.0); let y = s.phys.ground(p.x, p.z); let Some(a) = s.actors.get_mut(me) else { return };
    a.mv = pal_move::MoveState::spawn(vec3(p.x, y + 0.05, p.z), 0.0, MoveMode::Ground); a.res = [500; 3]; a.ammo = [300; 5]; a.slots[0] = Some(pal_sim::Stack::new(ItemKind::AssaultRifle, Rarity::Rare, 1));
}
/// `--near`: the n-th player beside something of the sandbox, looking at it.
fn near(room: &mut Room, n: usize, what: &str) {
    let Some(me) = room.seats.get(n).map(|s| s.me as usize) else { return };
    let line = room.host.line_on_foot();
    let (sandbox, sim) = (&room.host.sandbox, &mut room.host.sim);
    let town = sim.chests.iter().find(|c| !c.ammo).map(|c| c.pos + vec3(0.0, 0.5, 2.0));
    let (at, look) = match what {
        "line" => line,
        "fuel" => sandbox.fuel.tanks.iter().find(|t| t.kind == pal_sandbox::TankKind::Pump).map(|t| (t.pos + vec3(16.0, 0.0, 0.0), -Vec3::X)),
        "fish" => sandbox.fish.racks.first().map(|r| (r.pos + math::yaw_right(r.yaw) * 2.5, -math::yaw_dir(r.yaw))),
        // beside the driver's door; both players get in one after the other
        "car" => {
            // a truck that stands upright, with nothing beside its doors and room to drive ahead
            let clear = |c: &pal_vehicle::world::Car, way: Vec3, far: f32| sim.phys.raycast(c.body.pos + Vec3::Y * 0.6, c.body.rot * way, far, |o| o == c.owner()).is_none();
            let good = |c: &&pal_vehicle::world::Car| c.kind == VehicleKind::Truck && !c.flipped() && clear(c, -Vec3::Z, 40.0) && clear(c, Vec3::X, 5.0) && clear(c, -Vec3::X, 5.0);
            room.host.cars.cars.iter().find(good).map(|c| (c.body.pos + c.body.rot * vec3(-2.4, 0.0, -0.3), c.body.rot * Vec3::X))
        }
        "spring" => sandbox.springs.list.first().map(|s| (s.pos + vec3(0.0, 0.0, 3.5), -Vec3::Z)),
        "food" => sandbox.food.items.iter().find(|m| !m.gone).map(|m| (m.pos + vec3(0.0, 0.0, 1.3), -Vec3::Z)),
        "cache" => sandbox.caches.list.first().map(|c| (c.pos + vec3(0.0, 0.0, 1.2), -Vec3::Z)),
        "hook" => town.map(|t| (t, -Vec3::Z)),
        _ => Some((open(sim), -Vec3::Z)),
    }.unwrap_or((Vec3::Y * 50.0, -Vec3::Z));
    let (yaw, side) = ((-look.x).atan2(-look.z), vec3(-look.z, 0.0, look.x).normalize_or_zero());
    // the others stand four metres behind him and to the side, so that they have him in the picture
    let back = vec3(look.x, 0.0, look.z).normalize_or_zero();
    let mut p = at + if n > 0 { side * (n as f32 * 2.5) - back * 4.0 } else { Vec3::ZERO };
    let floor = sim.phys.raycast(p + Vec3::Y * 2.0, -Vec3::Y, 12.0, |_| false).map_or(sim.phys.ground(p.x, p.z), |h| h.pos.y);
    p.y = if n == 0 && what == "line" { at.y + 0.3 } else { floor + 0.05 };
    println!("player {n} stands at {p:.1} for {what} at {at:.1}");
    let Some(a) = sim.actors.get_mut(me) else { return };
    a.mv = pal_move::MoveState::spawn(p, yaw, MoveMode::Ground);
    // the hook needs something above and not too near to bite into
    let bites = |&(yaw, pitch): &(f32, f32)| pal_sandbox::Sandbox::bite(sim, &sim.actors[me], yaw, pitch).is_some_and(|(b, _)| b.distance(p) > 14.0 && b.y > p.y + 1.5);
    let aim = if what == "hook" { (0..400).map(|k| (yaw + (k % 40) as f32 * 0.157, (k / 40) as f32 * 0.09)).find(bites) } else { None };
    let Some(a) = sim.actors.get_mut(me) else { return };
    (a.mv.yaw, a.mv.pitch) = aim.unwrap_or((yaw, match what { "pad" | "cache" => -0.7, "food" => -0.4, _ => 0.0 }));
    a.res = [500; 3];
    a.ammo = [300; 5];
    a.health = if what == "food" { 40.0 } else { 100.0 };
    let full = |k| Some(pal_sim::Stack { mag: 8, ..pal_sim::Stack::new(k, Rarity::Rare, 1) });
    a.slots = [full(ItemKind::Grappler), Some(pal_sim::Stack::new(ItemKind::LaunchPad, Rarity::Rare, 2)), Some(pal_sim::Stack::new(ItemKind::TideRod, Rarity::Common, 1)), full(ItemKind::AssaultRifle), None];
}
fn random() -> u64 { pal_server::random::random().unwrap_or_else(|| { eprintln!("the system has no random numbers"); std::process::exit(2) }) }
/// Flat ground with nothing on it, 40 m across.
fn open(s: &pal_sim::Sim) -> Vec3 {
    for i in 0..60_000 { let a = i as f32 * 2.399963; let r = (i as f32).sqrt() * 3.4; let (x, z) = (a.cos() * r, a.sin() * r); let y = s.phys.ground(x, z); if y < 1.5 { continue }
        if (0..12).all(|k| { let a = k as f32 * 0.5236; let (sx, sz) = (a.cos(), a.sin()); (s.phys.ground(x + sx * 20.0, z + sz * 20.0) - y).abs() < 1.5 && s.phys.raycast(vec3(x, y + 1.2, z), vec3(sx, 0.0, sz), 20.0, |_| false).is_none() }) { return vec3(x, y, z) } }
    Vec3::ZERO
}
/// `--lobby`: parties, friends and their matches instead of one single match. For this machine only; ends when nobody has come for a quarter of an hour.
fn lobby(port: u16, hall: Hall, minutes: u64) {
    let way = Way::here(port).unwrap_or_else(|e| stop(&format!("cannot listen on 127.0.0.1:{port}: {e}"))); println!("lobby on 127.0.0.1:{port}");
    let (start, mut last) = (Instant::now(), Instant::now());
    serve::run(way, hall, None, |h, _| { if h.people() > 0 { last = Instant::now() } last.elapsed().as_secs() > 15 * 60 || minutes > 0 && start.elapsed().as_secs() > minutes * 60 })
}
/// `--public`: the lobby behind the encrypted line, for the machine in docs/ONLINE.md section 8. Its guard program ends it.
fn public(bind: Ipv4Addr, port: u16, hall: Hall, folder: &Path) {
    let key = || Pair::new().unwrap_or_else(|_| stop("the system has no random numbers")); let (own, tonight) = (key(), key());
    let line = pal_line::Server::open((bind, port).into(), &own, tonight.public()).unwrap_or_else(|e| stop(&format!("cannot listen on port {port}: {e}")));
    let post = Post::new(folder.into()); if let Err(e) = post.door(own.public(), &tonight) { stop(&format!("cannot write to {}: {e}", folder.display())) }
    println!("open on port {port}, encrypted"); serve::run(Way::Line(line), hall, Some(post), |_, _| false)
}
/// `--self-play`: opens no port; invented players keep every match busy, and the numbers go to the log and into the folder. Ends after 20 minutes at the latest.
fn self_play(hall: Hall, mark: u64, minutes: u64, folder: Option<PathBuf>) {
    let games = hall.most;
    let mut load = Load::new(games, minutes, folder.clone().map(Post::new));
    println!("self-play, {games} matches, no port open");
    let way = Way::Within(Box::new(Crowd::new(games, pal_net::build(), mark)));
    serve::run(way, hall, folder.map(Post::new), |h, ms| load.tick(h, ms))
}
fn stop(why: &str) -> ! { eprintln!("{why}"); std::process::exit(2) }
/// The finished island that was packed with this program. Making it would take a small machine minutes.
fn beside() -> island::Island {
    let folder = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("island"))).unwrap_or_default();
    island::load(&folder).unwrap_or_else(|| stop(&format!("no usable island in {}", folder.display())))
}
fn main() {
    let args: Vec<String> = std::env::args().collect(); let num = |n: &str, d: u64| args.iter().position(|a| a == n).and_then(|k| args.get(k + 1)).and_then(|s| s.parse().ok()).unwrap_or(d); let (port, minutes) = (num("--port", 7177), num("--minutes", 0));
    if args.iter().any(|a| a == "--build") { println!("{}", pal_net::build_name()); return }
    let t = Instant::now(); let has = |n: &str| args.iter().any(|a| a == n); let folder = |n: &str| args.iter().position(|a| a == n).and_then(|k| args.get(k + 1)).map(PathBuf::from); let port = port.min(65535) as u16;
    if has("--public") && has("--self-play") { stop("--self-play is a test: never with --public") }
    let i = if has("--public") || has("--self-play") && !has("--island") { beside() } else { island::build(num("--island", 1)) }; let mark = pal_net::island_mark(&i.world, &i.reg); println!("island {:016x} ready after {:.1} s: {} objects, {} loot, {} places, exactly {:x?}", mark, t.elapsed().as_secs_f32(), i.world.objects.len(), i.world.loot.len(), i.world.pois.len(), pal_net::island_bits(&i.world));
    if let Some(f) = folder("--pack") { match i.save(&f) { Ok(()) => println!("packed into {}", f.display()), Err(e) => stop(&format!("cannot pack: {e}")) } return }
    if let Some(p) = args.iter().position(|a| a == "--dump").and_then(|k| args.get(k + 1)) { // every number of the island, to compare two makes of computer
        let w = &i.world; let v: Vec<u8> = w.objects.iter().flat_map(|o| [o.pos.x, o.pos.y, o.pos.z, o.rot.x, o.rot.y, o.rot.z, o.rot.w, o.scale]).chain(w.loot.iter().flat_map(|l| [l.pos.x, l.pos.y, l.pos.z, l.yaw])).chain(w.terrain.hf.h.iter().copied()).flat_map(|f| f.to_le_bytes()).collect(); let r = std::fs::write(p, v); println!("{r:?}"); return }
    let plan = Plan { actors: num("--actors", 50).clamp(2, 100) as u32, skill: 0.5, ground: has("--ground") };
    if has("--public") { let Some(f) = folder("--run") else { stop("--public needs --run FOLDER") }; let bind = if has("--bind") {
            args.iter().position(|a| a == "--bind").and_then(|n| args.get(n+1))
                .and_then(|s| s.parse::<Ipv4Addr>().ok())
                .filter(|ip| ip.is_private() || ip.is_loopback())
                .unwrap_or_else(|| stop("--bind requires a private or loopback IPv4 address"))
        } else { Ipv4Addr::UNSPECIFIED };
        let mut hall = Hall::new(i.into(), mark, pal_net::build(), plan, Source::System, Source::System);
        hall.most = num("--matches", hall.most as u64).clamp(1, hall.most as u64) as usize;
        return public(bind, port, hall, &f) }
    if has("--self-play") {
        let mut hall = Hall::new(i.into(), mark, pal_net::build(), plan, Source::System, Source::System);
        hall.most = num("--self-play", 6).clamp(1, 8) as usize;
        return self_play(hall, mark, num("--minutes", 15).clamp(1, load::MOST_MINUTES), folder("--run"))
    }
    if has("--lobby") { return lobby(port, Hall::new(i.into(), mark, pal_net::build(), plan, Source::System, Source::System), minutes) }
    let mut door = Door::open(port, pal_net::build(), mark).unwrap_or_else(|e| stop(&format!("cannot listen on 127.0.0.1:{port}: {e}")));
    let host = Host::with_sites(&i, num("--seed", random()), random(), num("--actors", 50).clamp(2, 100) as u32, 0, 0.5, args.iter().any(|a| a == "--ground"));
    // whoever knows a key can take that place, so every key is a fresh random number of the system
    let mut room = Room::with(host, pal_server::random::Source::System); println!("listening on 127.0.0.1:{}", door.port());
    let tick = Duration::from_nanos(16_666_667); let opened = Instant::now(); while room.seats.is_empty() { door.listen(&mut room); std::thread::sleep(tick); if opened.elapsed().as_secs() > 15 * 60 { println!("nobody came: closing"); return } }
    let beside_what = args.iter().position(|a| a == "--near").and_then(|k| args.get(k + 1)).cloned();
    let mut kitted = 0usize; let (mut next, start) = (Instant::now(), Instant::now()); let (mut n, mut late, mut sum, mut max, mut empty) = (0u64, 0u32, 0.0f64, 0.0f64, 0u32);
    loop {
        let c = Instant::now(); door.listen(&mut room);
        if let Some(what) = &beside_what { while kitted < room.seats.len() { near(&mut room, kitted, what); kitted += 1 } }
        if args.iter().any(|a| a == "--kit") { while kitted < room.seats.len() { kit(&mut room, kitted); kitted += 1 } } room.tick(); door.tell(&mut room); let ms = c.elapsed().as_secs_f64() * 1e3; sum += ms; max = max.max(ms); n += 1; late += (ms > 16.6) as u32;
        if let Some(a) = room.seats.first().and_then(|s| room.host.sim.actors.get(s.me as usize)).filter(|_| beside_what.is_some() && n % 120 == 0) { 
            println!("first player: {:?} at {:.1}, keys {:.1}, could {:?}", a.mv.mode, a.mv.pos, a.input.mv, a.interact);
            if let Some(c) = room.host.cars.aboard(a.id).and_then(|c| room.host.cars.car(c)) { println!("  his {:?}: {:.1} m/s, gas {:.1}, engine {}, stage {}, up {:.2}, nose {:.1}, tyres on the ground {}", c.kind, c.speed(), c.pedals.gas, c.engine, c.stage, c.body.up(), c.body.fwd(), c.tyres.iter().filter(|t| t.on).count()) }
        }
        if n % 600 == 0 { println!("tick {:6} players {} alive {} pieces {} mean {:.2} ms max {:.2} late {late}", room.host.sim.tick, room.seats.iter().filter(|s| s.here).count(), room.host.sim.alive(), room.host.sim.build.pieces.len(), sum / 600.0, max); sum = 0.0; max = 0.0 }
        empty = if room.seats.iter().any(|s| s.here) { 0 } else { empty + 1 }; if empty > 15 * 3600 || minutes > 0 && start.elapsed().as_secs() > minutes * 60 { println!("closing"); return }
        next += tick; let now = Instant::now(); if next > now { std::thread::sleep(next - now) } else if now - next > tick * 6 { next = now } // after a long pause go on from here rather than race
    }
}
