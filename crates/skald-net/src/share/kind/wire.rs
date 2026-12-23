//! Werte auf der Leitung: nur Unterschiede zu dem, was der Empfänger schon hat.
use super::{super::Texts, Kind, around};
use crate::bits::{Bad, Got, Reader, Writer, width};

/// Bits für Unterschiede: so viele folgen auf die Klasse
const DELTA: [u32; 4] = [0, 6, 11, 32];

fn delta(w: &mut Writer, d: i32) {
    let z = ((d << 1) ^ (d >> 31)) as u32;
    let k = DELTA.iter().position(|b| *b == 32 || z < 1 << b).unwrap_or(3);
    w.put(k as u32, 2);
    w.put(z, DELTA[k]);
}
fn read_delta(r: &mut Reader) -> Got<i32> {
    let k = r.get(2)? as usize;
    let z = r.get(DELTA[k])?;
    Ok((z >> 1) as i32 ^ -((z & 1) as i32))
}

impl Kind {
    /// Neuen Wert schreiben. `old` kennt der Empfänger
    pub fn write(&self, w: &mut Writer, old: &[i32], new: &[i32], texts: &Texts) {
        match self {
            Self::Grid(_) => new.iter().zip(old).for_each(|(n, o)| delta(w, n.wrapping_sub(*o))),
            Self::Turn => {
                w.put(new[0] as u32, 2);
                let same = new[0] == old[0];
                w.bit(same);
                for k in 1..4 {
                    if same { delta(w, new[k] - old[k]) } else { w.put(new[k] as u32, 12) }
                }
            }
            Self::Angle => {
                let d = around(new[0] - old[0]);
                let near = (-32..32).contains(&d);
                w.bit(near);
                w.put(if near { d as u32 } else { new[0] as u32 }, if near { 6 } else { 12 });
            }
            Self::Text(_) => w.text(texts.get(new[0])),
            Self::Thing => w.small(new[0] as u32),
            _ => new.iter().for_each(|n| w.put(*n as u32, self.bits())),
        }
    }
    /// Bits einer Zelle bei allen, die nicht nach Unterschied gehen
    fn bits(&self) -> u32 {
        match self {
            Self::Bool => 1,
            Self::Whole(a, b) => width(b.wrapping_sub(*a) as u32),
            Self::Step(_, _, n) => width(*n as u32),
            Self::Word(w) => width(w.len() as u32 - 1),
            Self::Direction => 24,
            Self::Player => 7,
            _ => 32,
        }
    }
    pub fn read(&self, r: &mut Reader, old: &[i32], out: &mut [i32], texts: &mut Texts) -> Got<()> {
        match self {
            Self::Grid(_) => {
                for (o, n) in old.iter().zip(out) {
                    *n = o.wrapping_add(read_delta(r)?);
                }
            }
            Self::Turn => {
                out[0] = r.get(2)? as i32;
                let same = r.bit()?;
                for k in 1..4 {
                    // Zwölf Bits mit Vorzeichen
                    let v = if same { old[k].wrapping_add(read_delta(r)?) } else { (r.get(12)? as i32) << 20 >> 20 };
                    out[k] = v.clamp(-2048, 2047);
                }
            }
            Self::Angle => {
                out[0] = if r.bit()? {
                    (old[0] + ((r.get(6)? as i32) << 26 >> 26)).rem_euclid(4096)
                } else {
                    r.get(12)? as i32
                }
            }
            Self::Text(most) => out[0] = texts.id(&r.text(*most)?),
            Self::Thing => out[0] = i32::from(u16::try_from(r.small()?).map_err(|_| Bad("entity"))?),
            Self::Number | Self::Vector => {
                for n in out {
                    *n = r.float()?.to_bits() as i32;
                }
            }
            _ => {
                let v = r.get(self.bits())?;
                let most = match self {
                    Self::Whole(a, b) => b.wrapping_sub(*a) as u32,
                    Self::Step(_, _, n) => *n as u32,
                    Self::Word(w) => w.len() as u32 - 1,
                    Self::Player => 64,
                    _ => u32::MAX,
                };
                if v > most {
                    return Err(Bad("out of range"));
                }
                out[0] = v as i32;
            }
        }
        Ok(())
    }
}
