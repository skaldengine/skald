//! Bits schreiben und lesen. Gelesen wird, was Fremde schicken: Jeder Griff prüft, ob noch etwas da ist.

/// Was ankam, passt nicht. Der Text sagt, was gerade gelesen wurde
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bad(pub &'static str);
impl std::fmt::Display for Bad {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid data: {}", self.0)
    }
}
impl std::error::Error for Bad {}
pub type Got<T> = Result<T, Bad>;

#[derive(Clone, Default, Debug)]
pub struct Writer {
    buf: Vec<u8>,
    acc: u64,
    n: u32,
}
/// Stelle, zu der ein Schreiber zurückkann
#[derive(Clone, Copy)]
pub struct Mark(usize, u64, u32);

impl Writer {
    pub fn new() -> Self {
        Self::default()
    }
    /// Die unteren `bits` Bits von `v`, höchstens 32
    #[inline]
    pub fn put(&mut self, v: u32, bits: u32) {
        debug_assert!(bits <= 32);
        let v = if bits == 32 { v as u64 } else { v as u64 & ((1 << bits) - 1) };
        self.acc |= v << self.n;
        self.n += bits;
        while self.n >= 8 {
            self.buf.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    #[inline]
    pub fn bit(&mut self, b: bool) {
        self.put(b as u32, 1);
    }
    pub fn long(&mut self, v: u64) {
        self.put(v as u32, 32);
        self.put((v >> 32) as u32, 32);
    }
    pub fn float(&mut self, v: f32) {
        self.put(v.to_bits(), 32);
    }
    /// Auf ein Viertausendstel genau, dafür nur 20 Bits
    pub fn rough(&mut self, v: f32) {
        self.put(v.to_bits().saturating_add(0x800) >> 12, 20);
    }
    /// Meist kleine Zahl: 2 Bits sagen, ob 3, 7, 14 oder 32 folgen
    #[inline]
    pub fn small(&mut self, v: u32) {
        let k = SMALL.iter().position(|b| *b == 32 || v < 1 << b).unwrap_or(3);
        self.put(k as u32, 2);
        self.put(v, SMALL[k]);
    }
    /// Dasselbe mit Vorzeichen
    #[inline]
    pub fn signed(&mut self, v: i32) {
        self.small(((v << 1) ^ (v >> 31)) as u32);
    }
    pub fn bytes(&mut self, b: &[u8]) {
        if self.n == 0 {
            self.buf.extend_from_slice(b);
        } else {
            b.iter().for_each(|b| self.put(*b as u32, 8));
        }
    }
    /// Länge, dann Bytes
    pub fn blob(&mut self, b: &[u8]) {
        self.small(b.len() as u32);
        self.bytes(b);
    }
    pub fn text(&mut self, t: &str) {
        self.blob(t.as_bytes());
    }
    pub fn mark(&self) -> Mark {
        Mark(self.buf.len(), self.acc, self.n)
    }
    /// Alles seit `m` vergessen. Von Bytes nach `m` ist keines mehr da, davor hat sich keines geändert
    pub fn back(&mut self, m: Mark) {
        self.buf.truncate(m.0);
        (self.acc, self.n) = (m.1, m.2);
    }
    /// Volle Bytes, wenn jetzt Schluss wäre
    pub fn len(&self) -> usize {
        self.buf.len() + (self.n > 0) as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn count(&self) -> usize {
        self.buf.len() * 8 + self.n as usize
    }
    pub fn done(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.buf.push(self.acc as u8);
        }
        self.buf
    }
}
const SMALL: [u32; 4] = [3, 7, 14, 32];

#[derive(Clone, Debug)]
pub struct Reader<'a> {
    buf: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, at: 0 }
    }
    /// Bits, die noch da sind, mit bis zu 7 zum Auffüllen
    pub fn left(&self) -> usize {
        self.buf.len() * 8 - self.at
    }
    #[inline]
    pub fn get(&mut self, bits: u32) -> Got<u32> {
        if self.left() < bits as usize || bits > 32 {
            return Err(Bad("too short"));
        }
        let (byte, off) = (self.at / 8, self.at % 8);
        let mut v = 0u64;
        for (k, b) in self.buf[byte..].iter().take(5).enumerate() {
            v |= (*b as u64) << (8 * k);
        }
        self.at += bits as usize;
        let v = v >> off;
        Ok(if bits == 32 { v as u32 } else { (v & ((1 << bits) - 1)) as u32 })
    }
    #[inline]
    pub fn bit(&mut self) -> Got<bool> {
        self.get(1).map(|b| b == 1)
    }
    pub fn long(&mut self) -> Got<u64> {
        Ok(self.get(32)? as u64 | (self.get(32)? as u64) << 32)
    }
    /// Nur echte Zahlen: Unendlich und NaN haben in keinem Spiel etwas zu suchen
    pub fn float(&mut self) -> Got<f32> {
        let v = f32::from_bits(self.get(32)?);
        if v.is_finite() { Ok(v) } else { Err(Bad("not a number")) }
    }
    pub fn rough(&mut self) -> Got<f32> {
        let v = f32::from_bits(self.get(20)? << 12);
        if v.is_finite() { Ok(v) } else { Err(Bad("not a number")) }
    }
    #[inline]
    pub fn small(&mut self) -> Got<u32> {
        let k = self.get(2)?;
        self.get(SMALL[k as usize])
    }
    #[inline]
    pub fn signed(&mut self) -> Got<i32> {
        self.small().map(|v| (v >> 1) as i32 ^ -((v & 1) as i32))
    }
    pub fn bytes(&mut self, n: usize) -> Got<Vec<u8>> {
        if self.left() < n.saturating_mul(8) {
            return Err(Bad("too short"));
        }
        if self.at.is_multiple_of(8) {
            let a = self.at / 8;
            self.at += n * 8;
            return Ok(self.buf[a..a + n].to_vec());
        }
        (0..n).map(|_| self.get(8).map(|b| b as u8)).collect()
    }
    pub fn blob(&mut self, most: usize) -> Got<Vec<u8>> {
        let n = self.small()? as usize;
        if n > most { Err(Bad("too long")) } else { self.bytes(n) }
    }
    pub fn text(&mut self, most: usize) -> Got<String> {
        String::from_utf8(self.blob(most)?).map_err(|_| Bad("not UTF-8"))
    }
    /// Der Rest als Bytes. Nur an einer Bytegrenze, sonst gehen Bits verloren
    pub fn rest(&mut self) -> &'a [u8] {
        let a = self.at.div_ceil(8);
        self.at = self.buf.len() * 8;
        &self.buf[a..]
    }
}
/// So viele Bits braucht eine Zahl bis `most`
#[inline]
pub fn width(most: u32) -> u32 {
    32 - most.leading_zeros()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::Dice;
    #[test]
    fn everything_comes_back() {
        let mut d = Dice(1);
        for _ in 0..200 {
            let list: Vec<(u32, u32)> = (0..50)
                .map(|_| {
                    let bits = 1 + d.below(32);
                    (if bits == 32 { d.next() as u32 } else { d.next() as u32 & ((1 << bits) - 1) }, bits)
                })
                .collect();
            let mut w = Writer::new();
            for (k, (v, b)) in list.iter().enumerate() {
                w.put(*v, *b);
                let m = w.mark();
                w.put(d.next() as u32, 1 + d.below(32));
                w.back(m);
                w.small(*v);
                w.signed(*v as i32);
                if k % 7 == 0 {
                    w.text("åb");
                }
            }
            let b = w.done();
            let mut r = Reader::new(&b);
            for (k, (v, n)) in list.iter().enumerate() {
                assert_eq!((r.get(*n), r.small(), r.signed()), (Ok(*v), Ok(*v), Ok(*v as i32)));
                if k % 7 == 0 {
                    assert_eq!(r.text(3).as_deref(), Ok("åb"));
                }
            }
            assert!(r.left() < 8);
        }
    }
    #[test]
    fn short_and_wrong_data_is_an_error() {
        assert_eq!(Reader::new(&[1]).get(9), Err(Bad("too short")));
        assert!(Reader::new(&f32::NAN.to_bits().to_le_bytes()).float().is_err());
        assert!(Reader::new(&[0xff; 9]).blob(100).is_err());
        assert_eq!((width(1), width(100), width(255), width(256)), (1, 7, 8, 9));
    }
}
