//! Ein Bruch für andere: Es zählt nur, welche Bindungen gerissen sind. Wie die Stücke dann fliegen, rechnet jeder selbst.
use super::{NONE, Smash, crack::Tear, debris::KEEP};
use crate::world::World;
use glam::Vec3;

/// Zustand eines zerbrochenen Dings
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Broken {
    /// Ein Bit je Bindung, 1 = gerissen. Leer: Es ist ganz
    pub torn: Vec<u8>,
    /// Nichts davon steht mehr
    pub fallen: bool,
}
impl Broken {
    /// Das Ding gibt es nicht mehr
    pub const GONE: Self = Self { torn: Vec::new(), fallen: true };
}
impl World {
    /// `None`: Dieses Ding gibt es nicht
    pub fn broken(&self, id: u32) -> Option<Broken> {
        self.get(id)?;
        let Some(w) = self.wrecks.list.get(&id) else { return Some(Broken::default()) };
        let mut torn = vec![0u8; w.shards.bonds.len().div_ceil(8)];
        (0..w.shards.bonds.len()).for_each(|k| torn[k / 8] |= 1 << (k % 8));
        w.bonds.iter().for_each(|b| torn[b.of as usize / 8] &= !(1 << (b.of % 8)));
        Some(Broken { torn, fallen: w.chips.iter().all(|c| !c.anchor) })
    }
    /// Hier dasselbe brechen lassen. `hit`: Ort und Stoß des Schlags. `late`: Es geschah vor langer Zeit, zu sehen ist
    /// nur noch, was steht
    pub fn break_like(&mut self, id: u32, b: &Broken, hit: Option<(Vec3, Vec3)>, late: bool) {
        if b.torn.is_empty() {
            return self.make_whole(id);
        }
        // Ein anderes Modell oder ein Ding, das hier nicht brechen kann
        let count = self.breakable(id).map(|s| s.bonds.len());
        if count.is_none_or(|n| n.div_ceil(8) != b.torn.len()) || !self.take_apart(id) {
            return;
        }
        let w = self.wrecks.list.get_mut(&id).unwrap();
        let mut tears = vec![];
        for x in std::mem::take(&mut w.bonds) {
            if b.torn[x.of as usize / 8] >> (x.of % 8) & 1 == 1 {
                tears.push(Tear { at: w.bond_at(&x), area: w.area(x.of) });
            } else {
                w.bonds.push(x);
            }
        }
        let falls = b.fallen && w.chips.iter().any(|c| c.anchor);
        if b.fallen {
            w.chips.iter_mut().for_each(|c| c.anchor = false);
        }
        if tears.is_empty() && !falls {
            return;
        }
        self.part(id);
        if late {
            return self.sweep(id);
        }
        match hit {
            Some((at, impulse)) if impulse != Vec3::ZERO => {
                let push = vec![(0.7, 0.35); self.wrecks.list[&id].chips.len()];
                let s = Smash { at, impulse, radius: 0.0, speed: 0.0, felt: None };
                self.shove_chips(id, &s, 0.6, &push);
            }
            None if falls => self.untie_wreck(id),
            _ => {}
        }
        self.tell_break(id, &tears);
    }
    /// Kleine lose Klumpen sofort wegräumen
    fn sweep(&mut self, id: u32) {
        let Some(w) = self.wrecks.list.get_mut(&id) else { return };
        for (k, l) in w.clumps.iter_mut().enumerate().filter(|(_, l)| !l.fixed && !l.dead) {
            let mine = |c: &&mut super::Chip| c.lump == k as u32;
            if w.chips.iter().filter(|c| c.lump == k as u32).map(|c| c.mass).sum::<f32>() < KEEP {
                l.dead = true;
                self.phys.drop_clump(l.body);
                w.chips.iter_mut().filter(mine).for_each(|c| c.lump = NONE);
            }
        }
    }
}
