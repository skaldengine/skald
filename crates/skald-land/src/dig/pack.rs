//! Gegrabenes als Bytes, für den Spielstand und für Mitspieler, die später kommen.
use super::{COUNT, Dug, FULL, Piece, SIDE};
use anyhow::{Context, Result, ensure};
use std::sync::Arc;

/// Ändert sich mit dem Aufbau
const FORM: u8 = 1;
/// Ort, Höhen, was offen liegt
const EACH: usize = 8 + COUNT * 3;

impl Dug {
    /// Alles in Teilen von höchstens so vielen Stücken, jeder für sich lesbar. Leer: nichts
    pub fn pack(&self, most: usize) -> Vec<Vec<u8>> {
        let all: Vec<_> = self.all.iter().collect();
        let part = |some: &[(&super::At, &Arc<Piece>)]| {
            let mut b = Vec::with_capacity(1 + some.len() * EACH);
            b.push(FORM);
            for (at, p) in some {
                b.extend(at.0.to_le_bytes());
                b.extend(at.1.to_le_bytes());
                // Der Unterschied zum Nachbarn ist klein und packt sich gut
                let last = |k: usize| if k % SIDE > 0 { p.y[k - 1] } else { 0 };
                p.y.iter().enumerate().for_each(|(k, y)| b.extend(y.wrapping_sub(last(k)).to_le_bytes()));
                b.extend(p.bare);
            }
            zstd::encode_all(&b[..], 3).unwrap_or_default()
        };
        all.chunks(most.max(1)).map(part).collect()
    }
    /// Einen Teil dazunehmen. Was er enthält, gilt statt dem, was hier dort lag
    pub fn unpack(&mut self, packed: &[u8]) -> Result<()> {
        let b = zstd::bulk::decompress(packed, 1 + FULL * EACH).context("the dug ground is damaged")?;
        let (form, rest) = b.split_first().context("the dug ground is empty")?;
        ensure!(*form == FORM, "the dug ground was saved by another version of the engine");
        ensure!(rest.len().is_multiple_of(EACH), "the dug ground is cut off");
        for c in rest.chunks_exact(EACH) {
            let int = |k: usize| i32::from_le_bytes(c[k..k + 4].try_into().unwrap());
            let mut p = Piece::EMPTY;
            for k in 0..COUNT {
                let last = if k % SIDE > 0 { p.y[k - 1] } else { 0 };
                p.y[k] = i16::from_le_bytes(c[8 + k * 2..10 + k * 2].try_into().unwrap()).wrapping_add(last);
            }
            p.bare.copy_from_slice(&c[8 + COUNT * 2..]);
            let at = (int(0), int(4));
            // Weiter draußen liegt keine Landschaft, und es gäbe Überläufe
            let far = |v: i32| v.unsigned_abs() > 1 << 20;
            ensure!(!far(at.0) && !far(at.1), "the dug ground lies outside of every land");
            self.put(at, Arc::new(p));
        }
        ensure!(self.all.len() <= FULL, "there is more dug ground than fits into a world");
        Ok(())
    }
}
