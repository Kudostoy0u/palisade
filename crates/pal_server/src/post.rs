//! The folder through which the server and the guard program of its machine talk (docs/ONLINE.md section 8). The guard books time and switches the machine off;
//! the server has no access to anything outside.
//!
//! * `door`, written once the server listens: `{"cert": public key of the server, "ckey": tonight's key}`
//! * `state`, written every few seconds: `{"people": 3, "playing": 1, "t": seconds since 1970}`
//! * `load`, only in self-play (`crate::load`): what the machine had to do
//! * `till`, read: seconds since 1970 until when the machine is booked. The guard books more in time as long as the month and the day allow it.
use pal_line::keys::{Pair, Public};
use std::io::Result;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const EVERY: Duration = Duration::from_secs(3);
/// No new match in the last seconds of a booking: more time has then been refused.
const LAST: u64 = 90;

pub struct Post {
    folder: PathBuf,
    wrote: Option<Instant>,
}

impl Post {
    pub fn new(folder: PathBuf) -> Post {
        Post { folder, wrote: None }
    }

    pub fn door(&self, own: &Public, tonight: &Pair) -> Result<()> {
        // both are plain hexadecimal numbers, nothing in them needs quoting
        self.write("door", &format!("{{\"cert\":\"{}\",\"ckey\":\"{}\"}}", own.text(), tonight.secret_text()))
    }

    pub fn load(&self, text: &str) -> Result<()> {
        self.write("load", text)
    }

    /// Call it at every tick. Some: the state was written, and this says whether there is time for another match.
    pub fn tick(&mut self, people: usize, playing: usize) -> Option<Result<bool>> {
        if self.wrote.is_some_and(|w| w.elapsed() < EVERY) {
            return None;
        }
        self.wrote = Some(Instant::now());
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        Some(self.write("state", &format!("{{\"people\":{people},\"playing\":{playing},\"t\":{now}}}")).map(|()| self.time_left(now)))
    }

    /// Without a readable `till` there is no time.
    fn time_left(&self, now: u64) -> bool {
        let till = std::fs::read_to_string(self.folder.join("till")).ok().and_then(|t| t.trim().parse::<u64>().ok());
        till.is_some_and(|t| t > now + LAST)
    }

    /// Whoever reads sees the old file or the new one, never half of one. Other users of the machine see nothing.
    fn write(&self, name: &str, text: &str) -> Result<()> {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let new = self.folder.join(format!("{name}.new"));
        let _ = std::fs::remove_file(&new);
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o640).open(&new)?;
        file.write_all(text.as_bytes())?;
        drop(file);
        std::fs::rename(new, self.folder.join(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn the_guard_finds_what_it_expects() {
        let folder = std::env::temp_dir().join(format!("pal_post_{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (own, tonight) = (Pair::new().unwrap(), Pair::new().unwrap());
        let mut post = Post::new(folder.clone());
        post.door(own.public(), &tonight).unwrap();
        let door = std::fs::read_to_string(folder.join("door")).unwrap();
        assert_eq!(door, format!("{{\"cert\":\"{}\",\"ckey\":\"{}\"}}", own.public().text(), tonight.secret_text()));
        assert_eq!(std::fs::metadata(folder.join("door")).unwrap().permissions().mode() & 0o007, 0, "not for other users");

        assert!(!post.tick(3, 1).unwrap().unwrap(), "nothing is booked");
        let state = std::fs::read_to_string(folder.join("state")).unwrap();
        assert!(state.starts_with("{\"people\":3,\"playing\":1,\"t\":1"), "{state}");
        assert!(post.tick(3, 1).is_none(), "not at every tick");

        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        for (till, time) in [(now + 600, true), (now + 30, false), (now - 5, false)] {
            std::fs::write(folder.join("till"), format!("{till}\n")).unwrap();
            assert_eq!(post.time_left(now), time);
        }
        std::fs::write(folder.join("till"), "nonsense").unwrap();
        assert!(!post.time_left(now));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
