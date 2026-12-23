//! Prüfsummen: Rechnen wirklich alle dasselbe? Und wenn nicht, was ist zuerst verschieden?
use super::super::{Net, stage::Stage};
use crate::world::World;
use skald_net::{
    bits::{Bad, Got, Reader, Writer},
    door::number,
    share::Value,
};

/// Ein Wert eines geteilten Dings als Bits. `ent` 0: die gemeinsamen Werte
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fact {
    pub ent: u32,
    pub what: u8,
    pub bits: u32,
}
/// Vor den eigenen Feldern
const PARTS: [&str; 10] = ["pos.x", "pos.y", "pos.z", "rot.x", "rot.y", "rot.z", "rot.w", "vel.x", "vel.y", "vel.z"];
/// Mehr davon verschickt niemand
const MOST: u32 = 1 << 16;

fn bits(v: &Value) -> u32 {
    match v {
        Value::Number(n) => (*n as f32).to_bits(),
        Value::Bool(b) => *b as u32,
        v => number(&format!("{v:?}")) as u32,
    }
}
pub fn facts(s: &Stage, w: &World) -> Vec<Fact> {
    let mut all = vec![];
    for (ent, l) in &s.live {
        let Some(e) = w.get(*ent) else { continue };
        let vel = e.char.as_ref().map_or([0.0; 3], |c| c.vel.to_array());
        let parts = e.pos.to_array().into_iter().chain(e.rot.to_array()).chain(vel).map(f32::to_bits);
        let all_bits = parts.chain(l.own.iter().map(bits));
        all.extend(all_bits.enumerate().map(|(k, bits)| Fact { ent: *ent, what: k as u8, bits }));
    }
    all.extend(s.state.iter().enumerate().map(|(k, v)| Fact { ent: 0, what: k as u8, bits: bits(v) }));
    all
}
pub fn sum(all: &[Fact]) -> u64 {
    all.iter().fold(0xCBF2_9CE4_8422_2325, |s, f| {
        let v = (f.ent as u64) << 40 ^ (f.what as u64) << 32 ^ f.bits as u64;
        (s ^ v).wrapping_mul(0x100_0000_01B3).rotate_left(17)
    })
}
pub fn write(w: &mut Writer, all: &[Fact]) {
    let all = &all[..all.len().min(MOST as usize)];
    w.small(all.len() as u32);
    for f in all {
        w.small(f.ent);
        w.put(f.what as u32, 8);
        w.put(f.bits, 32);
    }
}
pub fn read(r: &mut Reader) -> Got<Vec<Fact>> {
    let n = r.small()?;
    if n > MOST {
        return Err(Bad("list"));
    }
    (0..n).map(|_| Ok(Fact { ent: r.small()?, what: r.get(8)? as u8, bits: r.get(32)? })).collect()
}
impl Net {
    /// Ein Satz über den ersten Unterschied
    pub(super) fn differs(&self, w: &World, mine: &[Fact], theirs: &[Fact]) -> String {
        let k = mine.iter().zip(theirs).position(|(a, b)| a != b).unwrap_or(mine.len().min(theirs.len()));
        let name = |f: &Fact| {
            let what = f.what as usize;
            if f.ent == 0 {
                return format!("net.state.{}", self.rules.state().fields.get(what + 1).map_or("?", |f| &f.name));
            }
            let part = match PARTS.get(what) {
                Some(p) => p.to_string(),
                None => format!("net.{}", self.stage.field_name(f.ent, what - PARTS.len())),
            };
            let who = w.get(f.ent).map_or("something gone", |e| if e.name.is_empty() { &e.model } else { &e.name });
            format!("'{who}' (entity {}) {part}", f.ent)
        };
        match (mine.get(k), theirs.get(k)) {
            (Some(a), Some(b)) if (a.ent, a.what) == (b.ent, b.what) => {
                format!("{} is {} here and {} at the host", name(a), f32::from_bits(a.bits), f32::from_bits(b.bits))
            }
            (Some(a), Some(b)) if a.ent > b.ent => format!("entity {} exists only at the host", b.ent),
            (Some(a), _) => format!("{} exists only here", name(a)),
            (None, Some(b)) => format!("entity {} exists only at the host", b.ent),
            (None, None) => "the values are the same now".into(),
        }
    }
}
