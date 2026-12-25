//! For tests: a match on a server, kept as one player's own program received it, and shown again later without any server.
//! So two programs can play on a build box that cannot draw, and this Mac draws afterwards what each of them had on the screen.
//! File: the welcome, then for every tick the input, the wish and the packets. Every part is a length (4 bytes, little end first) and so many bytes.
use pal_core::InputFrame;
use pal_net::{bits::{Reader, Writer}, input::{InputPacket, NetInput}, Welcome};
use pal_sim::net::Cmd;
use std::{collections::VecDeque, fs::File, io::{BufWriter, Write}, path::PathBuf};

#[derive(Clone, Debug, Default)]
pub enum Replay {
    #[default]
    No,
    /// Write the match into this file.
    Keep(PathBuf),
    /// Show the match in this file.
    Show(PathBuf),
}

pub struct Keeper(BufWriter<File>);

impl Keeper {
    pub fn new(path: &PathBuf, welcome: &Welcome) -> Result<Keeper, String> {
        let file = File::create(path).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        let mut keeper = Keeper(BufWriter::new(file));
        keeper.part(&Welcome { key: 0, ..*welcome }.write());
        Ok(keeper)
    }

    pub fn tick(&mut self, frame: &InputFrame, cmd: Option<Cmd>, packets: &VecDeque<Vec<u8>>) {
        let mut w = Writer::new();
        InputPacket { first: 0, ack: 0, mask: 0, inputs: vec![NetInput { frame: *frame, cmd, behind: 0 }] }.write(&mut w);
        self.part(&w.finish());
        // Only the snapshots consumed by Client::tick belong here. Never
        // archive retransmitted welcomes, lobby calls, or party chat.
        let frames = packets.iter().filter(|p| pal_net::Tag::of(p) == Some(pal_net::Tag::Snapshot));
        let _ = self.0.write_all(&(frames.clone().count() as u32).to_le_bytes());
        frames.for_each(|p| self.part(p));
    }

    fn part(&mut self, bytes: &[u8]) {
        // a test tool: a full disk shows as a file that ends early
        let _ = self.0.write_all(&(bytes.len() as u32).to_le_bytes()).and_then(|()| self.0.write_all(bytes));
    }
}

pub struct Shower {
    bytes: Vec<u8>,
    at: usize,
}

pub struct Tick {
    pub frame: InputFrame,
    pub cmd: Option<Cmd>,
    pub packets: VecDeque<Vec<u8>>,
}

impl Shower {
    pub fn open(path: &PathBuf) -> Result<(Shower, Welcome), String> {
        let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let mut shower = Shower { bytes, at: 0 };
        let welcome = shower.part().and_then(|p| Welcome::read(&p)).ok_or("not a kept match of this build")?;
        Ok((shower, welcome))
    }

    /// None: the end.
    pub fn tick(&mut self) -> Option<Tick> {
        let input = InputPacket::read(&mut Reader::new(&self.part()?))?.inputs.pop()?;
        let count = self.number()?; if count > 256 { return None }
        let packets = (0..count).map(|_| self.part()).collect::<Option<_>>()?;
        Some(Tick { frame: input.frame, cmd: input.cmd, packets })
    }

    fn number(&mut self) -> Option<u32> {
        let bytes = self.bytes.get(self.at..self.at + 4)?;
        self.at += 4;
        bytes.try_into().ok().map(u32::from_le_bytes)
    }

    fn part(&mut self) -> Option<Vec<u8>> {
        let length = self.number()? as usize;
        let part = self.bytes.get(self.at..self.at.checked_add(length)?)?.to_vec();
        self.at += length;
        Some(part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keep_snapshots_without_reconnect_key_or_chat() {
        use pal_net::Tag;
        let dir = std::env::temp_dir().join(format!("pal-reel-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("party-test");
        let w = Welcome { me: 0, actors: 2, key: 7654321, tick: 10, sites: 1, mode: Default::default(), own: 1 };
        let mut k = Keeper::new(&file, &w).unwrap();
        let snapshot = vec![Tag::Snapshot as u8, 7, 8];
        k.tick(&InputFrame { jump: true, ..Default::default() }, None,
            &VecDeque::from([w.write(), vec![Tag::Talk as u8, 44], snapshot.clone()]));
        drop(k);
        let (mut reader, received) = Shower::open(&file).unwrap();
        assert_eq!(received.key, 0);
        let tick = reader.tick().unwrap();
        assert!(tick.frame.jump);
        assert_eq!(tick.packets, VecDeque::from([snapshot]));
        assert!(reader.tick().is_none());
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
