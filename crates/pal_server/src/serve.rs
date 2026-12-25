//! The server's clock: sixty times a second take in what has arrived, move the matches on, send what there is to tell.
use crate::{hall::Hall, post::Post, room::Room, way::Way};
use pal_core::GameEvent;
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_nanos(16_666_667);
/// A line in the log every ten seconds.
const REPORT: u64 = 600;

/// How long the last ticks took, in milliseconds.
#[derive(Default)]
struct Work {
    ticks: u64,
    sum: f64,
    worst: f64,
    late: u32,
}

impl Work {
    fn add(&mut self, ms: f64) {
        self.ticks += 1;
        self.sum += ms;
        self.worst = self.worst.max(ms);
        self.late += (ms > 16.6) as u32;
    }

    fn report(&mut self, hall: &Hall) {
        let (people, matches, mean) = (hall.people(), hall.rooms().count(), self.sum / REPORT as f64);
        println!("lobby: people {people} matches {matches} mean {mean:.2} ms max {:.2} late {}", self.worst, self.late);
        (self.sum, self.worst) = (0.0, 0.0);
    }
}

/// Says when somebody's body falls, also while a bot holds the place: a tester who comes back has to know why he is out.
fn outs(room: &Room) {
    for event in &room.told {
        if let GameEvent::Eliminated { actor, by, .. } = event {
            if room.seats.iter().any(|seat| seat.me == *actor) {
                println!("out: place {actor} by {by:?} at tick {}", room.host.sim.tick)
            }
        }
    }
}

/// Runs until `end` says so; it hears how many milliseconds the last tick took. `post`: where the guard program of a public server is told how things stand.
pub fn run(mut way: Way, mut hall: Hall, mut post: Option<Post>, mut end: impl FnMut(&Hall, f64) -> bool) {
    let mut work = Work::default();
    let mut next = Instant::now();
    let mut took = 0.0;
    while !end(&hall, took) {
        let begin = Instant::now();
        way.receive(|from, packet| hall.packet(from, packet));
        hall.tick();
        hall.rooms().for_each(outs);
        way.send(hall.out.drain(..));
        if let Some(told) = post.as_mut().and_then(|p| p.tick(hall.people(), hall.rooms().count())) {
            match told {
                Ok(time) => hall.closing = !time,
                // the guard sees that the state is old and switches off
                Err(e) => eprintln!("the state cannot be written: {e}"),
            }
        }
        took = begin.elapsed().as_secs_f64() * 1e3;
        work.add(took);
        if work.ticks % REPORT == 0 {
            work.report(&hall);
        }
        next += TICK;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else if now - next > TICK * 6 {
            next = now; // after a long pause go on from here rather than race
        }
    }
    println!("closing");
}
