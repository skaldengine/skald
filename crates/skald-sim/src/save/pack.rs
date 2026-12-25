//! Das Format eines Spielstands: Spalten in Abschnitten, die Bytes nach Wertigkeit sortiert, damit sie sich gut
//! packen lassen. Mehrere Abschnitte sind ein Paket, und jedes Paket packt ein anderer Kern.
use anyhow::{Context, Result, ensure};
use skald_work::gather;

/// Alles in einem Stück, so schrieben es die ersten Fassungen
const OLD: &[u8; 8] = b"skaldsm1";
const NEW: &[u8; 8] = b"skaldsm2";
/// So viele Zeilen einer Spalte stehen am Stück
const ROWS: usize = 1 << 16;
/// Ab so vielen Bytes beginnt ein neues Paket: kleiner packt schlechter, größer lässt Kerne warten
const LOAD: usize = 1 << 19;
const DAMAGED: &str = "the saved simulation is damaged";
const CUT: &str = "the saved simulation is cut off";

/// Was in den Spielstand kommt, noch da, wo es liegt
#[derive(Clone, Copy)]
pub enum Raw<'a> {
    Text(&'a [u8]),
    Short(&'a [u16]),
    Word(&'a [u32]),
    Real(&'a [f32]),
}
impl<'a> Raw<'a> {
    fn len(self) -> usize {
        match self {
            Raw::Text(v) => v.len(),
            Raw::Short(v) => v.len(),
            Raw::Word(v) => v.len(),
            Raw::Real(v) => v.len(),
        }
    }
    fn bytes(self) -> usize {
        self.len() * if matches!(self, Raw::Text(_)) { 1 } else { 4 }
    }
    fn part(self, from: usize) -> Raw<'a> {
        let r = from..self.len().min(from + ROWS);
        match self {
            Raw::Text(v) => Raw::Text(&v[r]),
            Raw::Short(v) => Raw::Short(&v[r]),
            Raw::Word(v) => Raw::Word(&v[r]),
            Raw::Real(v) => Raw::Real(&v[r]),
        }
    }
    fn write(self, out: &mut Vec<u8>) {
        match self {
            Raw::Text(v) => out.extend_from_slice(v),
            Raw::Short(v) => shuffle(v.iter().map(|v| *v as u32), out),
            Raw::Word(v) => shuffle(v.iter().copied(), out),
            Raw::Real(v) => shuffle(v.iter().map(|v| v.to_bits()), out),
        }
    }
}
/// Die Bytes gleicher Stelle nebeneinander: Zahlen, die sich ähneln, unterscheiden sich nur in den hinteren
fn shuffle(v: impl ExactSizeIterator<Item = u32> + Clone, out: &mut Vec<u8>) {
    (0..4).for_each(|k| out.extend(v.clone().map(|x| (x >> (8 * k)) as u8)));
}
pub fn pack(all: &[Raw]) -> Result<Vec<u8>> {
    let mut loads: Vec<Vec<Raw>> = vec![];
    let mut size = LOAD;
    for r in all {
        for from in (0..r.len()).step_by(ROWS) {
            if size >= LOAD {
                loads.push(vec![]);
                size = 0;
            }
            let part = r.part(from);
            size += part.bytes();
            loads.last_mut().expect("one was just added").push(part);
        }
    }
    let packed: Vec<std::io::Result<(usize, Vec<u8>)>> = gather(loads.len(), 1, |some, out| {
        let mut raw = vec![];
        for l in &loads[some] {
            raw.clear();
            l.iter().for_each(|p| p.write(&mut raw));
            out.push(zstd::bulk::compress(&raw, 3).map(|z| (raw.len(), z)));
        }
    });
    let packed = packed.into_iter().collect::<std::io::Result<Vec<_>>>()?;
    let mut out = NEW.to_vec();
    out.extend((packed.len() as u32).to_le_bytes());
    for (raw, z) in &packed {
        out.extend((*raw as u32).to_le_bytes());
        out.extend((z.len() as u32).to_le_bytes());
    }
    packed.iter().for_each(|(_, z)| out.extend_from_slice(z));
    Ok(out)
}
/// Ein ausgepackter Spielstand, der der Reihe nach gelesen wird
pub struct Body {
    all: Vec<u8>,
    at: usize,
    rows: usize,
}
impl Body {
    pub fn unpack(b: &[u8]) -> Result<Self> {
        if b.starts_with(OLD) {
            let size = b.get(8..16).context(CUT)?;
            let size = u64::from_le_bytes(size.try_into()?).min(1 << 31) as usize;
            let all = zstd::bulk::decompress(&b[16..], size).context(DAMAGED)?;
            return Ok(Self { all, at: 0, rows: usize::MAX });
        }
        Self::open(b, 1 << 31)
    }
    /// Höchstens `most` Bytes: Was über eine Leitung kam, darf nicht den Speicher füllen
    pub fn open(b: &[u8], most: usize) -> Result<Self> {
        ensure!(b.len() > 16 && b.starts_with(NEW), "this is not a saved simulation");
        let number = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
        let mut at = 12 + number(&b[8..12]) * 8;
        let mut loads = vec![];
        for e in b.get(12..at).context(CUT)?.chunks_exact(8) {
            let (raw, size) = (number(e), number(&e[4..]));
            ensure!(raw <= LOAD + ROWS * 4, DAMAGED);
            loads.push((b.get(at..at + size).context(CUT)?, raw));
            at += size;
        }
        let size = loads.iter().map(|l| l.1).sum::<usize>();
        ensure!(size <= most, DAMAGED);
        let parts: Vec<Option<Vec<u8>>> = gather(loads.len(), 1, |some, out| {
            let one = |(z, raw): &(&[u8], usize)| zstd::bulk::decompress(z, *raw).ok().filter(|v| v.len() == *raw);
            out.extend(loads[some].iter().map(one));
        });
        let all = parts.into_iter().collect::<Option<Vec<_>>>().context(DAMAGED)?.concat();
        Ok(Self { all, at: 0, rows: ROWS })
    }
    pub fn text(&mut self, n: usize) -> Result<&[u8]> {
        let b = self.all.get(self.at..self.at.saturating_add(n)).context(CUT)?;
        self.at += n;
        Ok(b)
    }
    /// Die nächste Spalte mit `n` Zeilen
    pub fn column(&mut self, n: usize) -> Result<Vec<u32>> {
        let rows = self.rows;
        let mut out = vec![];
        for p in self.text(n.saturating_mul(4))?.chunks(rows.saturating_mul(4)) {
            let n = p.len() / 4;
            out.extend((0..n).map(|i| u32::from_le_bytes([p[i], p[n + i], p[2 * n + i], p[3 * n + i]])));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_columns_come_back() {
        let words: Vec<u32> = (0..200_001_u32).map(|k| k.wrapping_mul(2_654_435_761)).collect();
        let reals: Vec<f32> = (0..70_000).map(|k| k as f32 * 0.25 - 3.0).collect();
        let b = pack(&[
            Raw::Text(b"head"),
            Raw::Word(&words),
            Raw::Short(&[]),
            Raw::Short(&[7, 65_535]),
            Raw::Real(&reals),
        ])
        .unwrap();
        let mut r = Body::unpack(&b).unwrap();
        assert_eq!(r.text(4).unwrap(), b"head");
        assert_eq!(r.column(words.len()).unwrap(), words);
        assert_eq!((r.column(0).unwrap(), r.column(2).unwrap()), (vec![], vec![7, 65_535]));
        assert!(r.column(reals.len()).unwrap().iter().zip(&reals).all(|(a, b)| *a == b.to_bits()));
        assert!(r.column(1).is_err() && Body::unpack(&b[..b.len() - 1]).is_err());
        assert!(Body::open(&b, 1000).is_err());
    }
    #[test]
    fn the_first_format_still_opens() {
        let mut all = b"head".to_vec();
        shuffle([1_u32, 70_000, 3].into_iter(), &mut all);
        let mut b = OLD.to_vec();
        b.extend((all.len() as u64).to_le_bytes());
        b.extend(zstd::bulk::compress(&all, 3).unwrap());
        let mut r = Body::unpack(&b).unwrap();
        assert_eq!(r.text(4).unwrap(), b"head");
        assert_eq!(r.column(3).unwrap(), [1, 70_000, 3]);
    }
}
