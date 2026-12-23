//! Drehungen und Orte in wenigen Bits, blockweise. Jeder Knochen bekommt je Block nur so viele, wie der erlaubte
//! Fehler verlangt. Ein Block enthält auch den ersten Zeitpunkt des nächsten, zum Abspielen genügt also immer einer.
use glam::{Quat, Vec3};

/// Schritte je Block
pub(super) const BLOCK: usize = 16;
/// Eine Spur im Block: Kopf aus Bitzahl und fehlender Achse, dann Anfang und Weite, dann die Werte
const HEAD: usize = 1;

/// Zahlen dicht an dicht
#[derive(Default)]
struct Writer {
    out: Vec<u8>,
    hold: u64,
    n: u32,
}
impl Writer {
    fn put(&mut self, v: u32, bits: u32) {
        self.hold |= (v as u64) << self.n;
        self.n += bits;
        while self.n >= 8 {
            self.out.push(self.hold as u8);
            self.hold >>= 8;
            self.n -= 8;
        }
    }
    fn end(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.out.push(self.hold as u8);
        }
        self.out
    }
}
/// `bits` ab Bit `at`. Hinter den Daten jedes Blocks liegen genug Bytes, siehe `Take`
#[inline]
fn get(b: &[u8], at: usize, bits: u32) -> u32 {
    let k = at / 8;
    let w = u32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
    (w >> (at % 8)) & ((1u32 << bits) - 1)
}

/// Werte eines Blocks als drei Zahlen je Zeitpunkt, bei Drehungen fehlt die Achse `lost`
struct Track {
    v: Vec<Vec3>,
    lost: usize,
    /// Größter Betrag, den die Werte haben können
    span: f32,
}
const TOP: f32 = 65535.0;

fn drop_axis(q: Quat, lost: usize) -> Vec3 {
    let a = if q.to_array()[lost] < 0.0 { -q } else { q }.to_array();
    let mut v = [0.0; 3];
    (0..4).filter(|i| *i != lost).zip(&mut v).for_each(|(i, v)| *v = a[i]);
    v.into()
}
#[inline]
fn with_axis(v: Vec3, lost: usize) -> Quat {
    let w = (1.0 - v.length_squared()).max(0.0).sqrt();
    let [a, b, c] = v.to_array();
    Quat::from_array(match lost {
        0 => [w, a, b, c],
        1 => [a, w, b, c],
        2 => [a, b, w, c],
        _ => [a, b, c, w],
    })
}
impl Track {
    fn turns(q: &[Quat]) -> Self {
        let low = |k: usize| q.iter().map(|q| q.to_array()[k].abs()).fold(f32::MAX, f32::min);
        let lost = (0..4).max_by(|a, b| low(*a).total_cmp(&low(*b))).unwrap();
        Self { v: q.iter().map(|q| drop_axis(*q, lost)).collect(), lost, span: 1.0 }
    }
    /// Anfang und Weite, auf 16 Bit gerundet und so, dass alles hineinpasst
    fn range(&self) -> ([u16; 3], [u16; 3]) {
        let lo = self.v.iter().fold(Vec3::MAX, |a, b| a.min(*b));
        let hi = self.v.iter().fold(Vec3::MIN, |a, b| a.max(*b));
        let code = |x: f32| ((x / self.span * 0.5 + 0.5) * TOP).clamp(0.0, TOP);
        let from = [0, 1, 2].map(|k| code(lo[k]).floor() as u16);
        (from, [0, 1, 2].map(|k| (code(hi[k]).ceil() as u16) - from[k]))
    }
    fn still(&self) -> [u16; 3] {
        let mid = self.v.iter().sum::<Vec3>() / self.v.len() as f32;
        [0, 1, 2].map(|k| ((mid[k] / self.span * 0.5 + 0.5) * TOP).round().clamp(0.0, TOP) as u16)
    }
    fn write(&self, bits: u32) -> Vec<u8> {
        let mut out = vec![(bits as u8) << 2 | self.lost as u8];
        let short = |out: &mut Vec<u8>, v: [u16; 3]| v.iter().for_each(|x| out.extend(x.to_le_bytes()));
        if bits == 0 {
            short(&mut out, self.still());
            return out;
        }
        let (from, wide) = self.range();
        short(&mut out, from);
        short(&mut out, wide);
        let (base, size) = (decode(from, self.span), Vec3::from(wide.map(|x| x as f32 / TOP * 2.0 * self.span)));
        let mut w = Writer::default();
        let top = ((1u32 << bits) - 1) as f32;
        for v in &self.v {
            let u = ((*v - base) / size.max(Vec3::splat(1e-9))).clamp(Vec3::ZERO, Vec3::ONE) * top;
            u.to_array().iter().for_each(|x| w.put(x.round() as u32, bits));
        }
        out.extend(w.end());
        out
    }
    /// So wenige Bits, dass `far` (Abweichung in Metern) nie über `most` liegt
    fn pack(&self, most: f32, far: impl Fn(usize, Vec3) -> f32) -> Vec<u8> {
        let fits = |b: &Vec<u8>| {
            let mut b = b.clone();
            b.extend([0; 4]);
            let lane = Lane::new(&b, self.span);
            (0..self.v.len()).all(|i| far(i, lane.at(i)) <= most)
        };
        [0].into_iter().chain(3..=16).map(|n| self.write(n)).find(fits).unwrap_or_else(|| self.write(16))
    }
}
#[inline]
fn decode(v: [u16; 3], span: f32) -> Vec3 {
    (Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32) / TOP - 0.5) * 2.0 * span
}
#[inline]
fn short(b: &[u8], at: usize) -> [u16; 3] {
    let b: &[u8; 6] = b[at..at + 6].try_into().unwrap();
    [u16::from_le_bytes([b[0], b[1]]), u16::from_le_bytes([b[2], b[3]]), u16::from_le_bytes([b[4], b[5]])]
}
/// Kopf einer Spur: was für alle Zeitpunkte gleich ist
struct Lane<'a> {
    bits: u32,
    lost: usize,
    from: Vec3,
    /// Weite je Schritt
    wide: Vec3,
    data: &'a [u8],
}
impl<'a> Lane<'a> {
    #[inline]
    fn new(b: &'a [u8], span: f32) -> Self {
        let (bits, lost, from) = ((b[0] >> 2) as u32, (b[0] & 3) as usize, decode(short(b, HEAD), span));
        if bits == 0 {
            return Self { bits, lost, from, wide: Vec3::ZERO, data: &[] };
        }
        let w = short(b, HEAD + 6);
        let wide = Vec3::new(w[0] as f32, w[1] as f32, w[2] as f32) / TOP * 2.0 * span;
        Self { bits, lost, from, wide: wide / ((1u32 << bits) - 1) as f32, data: &b[HEAD + 12..] }
    }
    /// Wert zum Zeitpunkt `i`
    #[inline]
    fn at(&self, i: usize) -> Vec3 {
        if self.bits == 0 {
            return self.from;
        }
        let (d, w, k) = (self.data, self.bits as usize, i * 3);
        let v = [get(d, k * w, self.bits), get(d, (k + 1) * w, self.bits), get(d, (k + 2) * w, self.bits)];
        self.from + Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32) * self.wide
    }
    /// Länge der ganzen Spur mit `n` Zeitpunkten in Bytes
    #[inline]
    fn len(&self, n: usize) -> usize {
        if self.bits == 0 { HEAD + 6 } else { HEAD + 12 + (n * 3 * self.bits as usize).div_ceil(8) }
    }
}

/// Weiter weg vom Ursprung kommt keine Hüfte, Meter
const REACH: f32 = 8.0;

/// Ein Block: erst der Weg der Hüfte, dann alle Drehungen. `lever`: so weit wirkt die Drehung eines Knochens
pub(super) fn pack(root: &[Vec3], rot: &[Vec<Quat>], lever: &[f32], most: f32) -> Vec<u8> {
    let t = Track { v: root.to_vec(), lost: 3, span: REACH };
    let mut out = t.pack(most.max(REACH / TOP * 1.5), |i, v| v.distance(root[i]));
    for (k, l) in lever.iter().enumerate() {
        let q: Vec<Quat> = rot.iter().map(|r| r[k].normalize()).collect();
        let t = Track::turns(&q);
        let far = |i: usize, v: Vec3| {
            let d = with_axis(v, t.lost).normalize().dot(q[i]).abs().min(1.0);
            2.0 * (1.0 - d * d).sqrt() * l
        };
        out.extend(t.pack(most, far));
    }
    out
}
/// Zeitpunkt `i` bis `i + 1` eines Blocks mit `n` Zeitpunkten, dazwischen gemischt
pub(super) fn unpack(b: &[u8], i: usize, n: usize, u: f32, root: &mut Vec3, rot: &mut [Quat]) {
    let j = (i + 1).min(n - 1);
    let mut at = 0;
    let lane = Lane::new(b, REACH);
    *root = lane.at(i).lerp(lane.at(j), u);
    at += lane.len(n);
    for q in rot {
        let lane = Lane::new(&b[at..], 1.0);
        let a = with_axis(lane.at(i), lane.lost);
        *q = if lane.bits > 0 && u > 0.0 && j != i {
            super::pose::nlerp(a, with_axis(lane.at(j), lane.lost), u)
        } else {
            a.normalize()
        };
        at += lane.len(n);
    }
}
