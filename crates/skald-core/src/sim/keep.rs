//! Die Simulation im Spielstand: gepackt und als Text, denn ein Spielstand ist JSON. Steht unter `_sim.<szene>`.
use super::soil;
use crate::world::World;
use anyhow::{Result, bail};
use serde_json::{Value, json};
use skald_sim::Sim;
use skald_work::gather;

/// Hier liegt ein Stand, der sich nicht laden ließ
const KEPT: &str = "_sim_kept";
const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
/// So viele Bytes schreibt ein Kern am Stück, ein Vielfaches von 3
const PART: usize = 3 << 15;

/// Je drei Bytes vier Zeichen, ohne Füllzeichen am Ende
fn text(b: &[u8]) -> String {
    let out = gather(b.len().div_ceil(PART), 1, |some, out: &mut Vec<u8>| {
        for c in b[some.start * PART..b.len().min(some.end * PART)].chunks(3) {
            let v = c.iter().fold(0_u32, |v, b| v << 8 | *b as u32) << (8 * (3 - c.len()));
            out.extend((0..=c.len()).map(|k| SIGNS[(v >> (18 - 6 * k) & 63) as usize]));
        }
    });
    String::from_utf8(out).expect("only plain letters")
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
        // Wer zusieht, behält, was er selbst gespielt hat: Diese hier gehört dem Server
        let t = if l.follows(self) {
            let Some(t) = l.share.own.clone() else { return };
            t
        } else {
            match l.sim.save() {
                Ok(b) => text(&b),
                Err(e) => return log::error!("the simulation cannot be saved: {e:#}"),
            }
        };
        self.store_sim("_sim", t);
    }
    fn store_sim(&mut self, place: &str, t: String) {
        let all = self.store.entry(place).or_insert_with(|| json!({}));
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
    /// Vor dem Skript: weiter, wo der Spielstand aufhört. Lässt er sich nicht lesen, geht es von vorn los, und er
    /// bleibt daneben liegen: Eine Szene, die nicht mehr lädt, wäre schlimmer, und verloren ist so nichts
    pub(crate) fn restore_sim(&mut self) {
        let saved = self.store.get("_sim").and_then(|s| Some(s.get(&self.scene_name)?.as_str()?.to_string()));
        // Läuft jetzt weiter, der alte Stand wäre nur Ballast
        self.forget_sim();
        let Some(t) = saved else { return };
        let Some(mut l) = self.sim.take() else { return };
        match bytes(&t).and_then(|b| Sim::load(l.sim.desc.clone(), &soil(self), &b)) {
            Ok(s) => l.sim = s,
            Err(e) => {
                log::error!("the saved simulation cannot be used and starts anew: {e:#}. The save keeps it as {KEPT}");
                self.sim = Some(l);
                return self.store_sim(KEPT, t);
            }
        }
        for what in &l.sim.lost {
            log::warn!("this save is from another version of the game and loses {what}");
        }
        l.share = Default::default();
        l.share.own = Some(t);
        l.anew(self);
        self.sim = Some(l);
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn there_and_back() {
        for n in (0..9_usize).chain([super::PART - 1, super::PART * 2, super::PART * 2 + 1]) {
            let b: Vec<u8> = (0..n).map(|k| (k * 77 + 250) as u8).collect();
            assert_eq!(super::bytes(&super::text(&b)).unwrap(), b);
        }
        assert!(super::bytes("a!bc").is_err());
    }
}
