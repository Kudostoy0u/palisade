//! Bit packing. Reading never panics and never reads past the end: it returns None, and the packet is dropped.
#[derive(Default)]
pub struct Writer { buf: Vec<u8>, acc: u64, n: u32 }
impl Writer {
    pub fn new() -> Self { Self::default() }
    /// The lowest `n` bits of `v`, `n` up to 32.
    pub fn bits(&mut self, v: u32, n: u32) { let n = n.min(32); let v = v as u64 & ((1u64 << n) - 1); self.acc |= v << self.n; self.n += n; while self.n >= 8 { self.buf.push(self.acc as u8); self.acc >>= 8; self.n -= 8 } }
    pub fn bit(&mut self, v: bool) { self.bits(v as u32, 1) }
    /// Small numbers take little room.
    pub fn var(&mut self, v: u32) { let l = 32 - v.leading_zeros(); self.bits(l, 6); self.bits(v, l) }
    pub fn len(&self) -> usize { self.buf.len() * 8 + self.n as usize }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn append(&mut self, o: &Bits) { let mut r = Reader::new(&o.data); let mut left = o.len as u32; while left > 0 { let n = left.min(32); self.bits(r.bits(n).unwrap_or(0), n); left -= n } }
    pub fn finish(mut self) -> Vec<u8> { if self.n > 0 { self.buf.push(self.acc as u8) } self.buf }
    pub fn done(self) -> Bits { let len = self.len(); Bits { len, data: self.finish() } }
}
/// A finished piece of a packet, measured in bits so that it can be fitted into what is left.
#[derive(Clone, Debug, Default)]
pub struct Bits { pub data: Vec<u8>, pub len: usize }
pub struct Reader<'a> { d: &'a [u8], at: usize }
impl<'a> Reader<'a> {
    pub fn new(d: &'a [u8]) -> Self { Reader { d, at: 0 } }
    pub fn left(&self) -> usize { (self.d.len() * 8).saturating_sub(self.at) }
    pub fn bits(&mut self, n: u32) -> Option<u32> {
        if n > 32 || n as usize > self.left() { return None } let (mut v, mut got) = (0u64, 0u32);
        while got < n { let b = *self.d.get(self.at / 8)? as u64 >> (self.at % 8); let take = (8 - (self.at % 8) as u32).min(n - got); v |= (b & ((1 << take) - 1)) << got; got += take; self.at += take as usize }
        Some(v as u32)
    }
    pub fn bit(&mut self) -> Option<bool> { self.bits(1).map(|b| b == 1) }
    pub fn var(&mut self) -> Option<u32> { let l = self.bits(6)?; self.bits(l) }
}
