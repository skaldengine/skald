//! Die Simulation im Spielstand: gepackt und als Text, denn ein Spielstand ist JSON. Steht unter `_sim.<szene>`.
use super::soil;
use crate::world::World;
use anyhow::{Result, bail};
use serde_json::{Value, json};
use skald_sim::Sim;

const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Je drei Bytes vier Zeichen, ohne Füllzeichen am Ende
fn text(b: &[u8]) -> String {
    let mut out = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let v = c.iter().fold(0_u32, |v, b| v << 8 | *b as u32) << (8 * (3 - c.len()));
        (0..=c.len()).for_each(|k| out.push(SIGNS[(v >> (18 - 6 * k) & 63) as usize] as char));
    }
    out
}
fn bytes(t: &str) -> Result<Vec<u8>> {
    let mut back = [255_u8; 256];
    SIGNS.iter().enumerate().for_each(|(k, s)| back[*s as usize] = k as u8);
    let mut out = Vec::with_capacity(t.len() / 4 * 3 + 3);
    for c in t.as_bytes().chunks(4) {
        let mut v = 0_u32;
        for s in c {
            match back[*s as usize] {
                255 => bail!("the saved simulation is damaged"),
                k => v = v << 6 | k as u32,
            }
        }
        v <<= 6 * (4 - c.len());
        out.extend_from_slice(&v.to_be_bytes()[1..c.len().max(1)]);
    }
    Ok(out)
}
impl World {
    /// Beim Speichern und beim Verlassen der Szene
    pub(crate) fn keep_sim(&mut self) {
        let Some(l) = &self.sim else { return };
        let t = match l.sim.save() {
            Ok(b) => text(&b),
            Err(e) => return log::error!("the simulation cannot be saved: {e:#}"),
        };
        let all = self.store.entry("_sim").or_insert_with(|| json!({}));
        if let Some(all) = all.as_object_mut() {
            all.insert(self.scene_name.clone(), Value::String(t));
        }
        self.store_dirty = true;
    }
    pub(crate) fn forget_sim(&mut self) {
        let gone = self.store.get_mut("_sim").and_then(Value::as_object_mut).map(|all| {
            all.remove(&self.scene_name);
            all.is_empty()
        });
        if gone == Some(true) {
            self.store.remove("_sim");
        }
    }
    /// Vor dem Skript: weiter, wo der Spielstand aufhört
    pub(crate) fn restore_sim(&mut self) -> Result<()> {
        let saved = self.store.get("_sim").and_then(|s| s.get(&self.scene_name)?.as_str()).map(bytes).transpose()?;
        // Läuft jetzt weiter, der alte Stand wäre nur Ballast
        self.forget_sim();
        let Some(b) = saved else { return Ok(()) };
        let Some(mut l) = self.sim.take() else { return Ok(()) };
        l.sim = Sim::load(l.sim.desc.clone(), &soil(self), &b)?;
        l.bridges = Default::default();
        l.far = Default::default();
        l.paint = super::paint::Paint::new(&l.sim);
        l.bridges.fit(&l.sim, self);
        l.solid.clear(self);
        l.settle(self);
        self.sim = Some(l);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn there_and_back() {
        for n in 0..9_usize {
            let b: Vec<u8> = (0..n).map(|k| (k * 77 + 250) as u8).collect();
            assert_eq!(super::bytes(&super::text(&b)).unwrap(), b);
        }
        assert!(super::bytes("a!bc").is_err());
    }
}
