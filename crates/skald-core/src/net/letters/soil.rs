//! Gegrabenes auf der Leitung: jedes Loch für sich, und für alle, die später kommen, der ganze Boden in Teilen.
use glam::Vec2;
use skald_land::Dig;
use skald_net::bits::{Bad, Got, Reader, Writer};

/// Mehr Bytes hat kein Teil
const MOST: usize = 2 << 20;

#[derive(Clone, Debug, PartialEq)]
pub enum Soil {
    Dig(Dig),
    /// So, wie [`skald_land::Dug::pack`] ihn liefert
    Part(Vec<u8>),
}
impl Soil {
    pub(super) fn write(&self, w: &mut Writer) {
        w.bit(matches!(self, Self::Part(_)));
        match self {
            Self::Part(b) => w.blob(b),
            Self::Dig(d) => {
                // Auf das Bit genau, sonst läge der Boden überall ein wenig anders
                [d.at.x, d.at.y, d.radius, d.depth, d.flat, d.rim].iter().for_each(|v| w.put(v.to_bits(), 32));
                w.bit(d.level.is_some());
                d.level.iter().for_each(|v| w.put(v.to_bits(), 32));
            }
        }
    }
    pub(super) fn read(r: &mut Reader) -> Got<Self> {
        if r.bit()? {
            return Ok(Self::Part(r.blob(MOST)?));
        }
        let mut one = || {
            let v = f32::from_bits(r.get(32)?);
            if v.is_finite() { Ok(v) } else { Err(Bad("number")) }
        };
        let [x, y, radius, depth, flat, rim] = [one()?, one()?, one()?, one()?, one()?, one()?];
        let level = if r.bit()? { Some(f32::from_bits(r.get(32)?)).filter(|v| v.is_finite()) } else { None };
        // Ein Loch von hier bis zum Horizont ließe das Spiel stehen
        if !(0.0..=100.0).contains(&radius) {
            return Err(Bad("radius"));
        }
        Ok(Self::Dig(Dig { at: Vec2::new(x, y), radius, depth, flat, rim, level }))
    }
}
