//! Ein Bruch für andere: Es zählt nur, welche Bindungen gerissen sind, welche klaffen und was noch am Boden hält. Wie
//! die Stücke dann fliegen, rechnet jeder selbst.
use super::{NONE, Smash, crack::Tear, debris::KEEP, gape::OPEN, hurt_of, levels};
use crate::world::World;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Zustand eines zerbrochenen Dings
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Broken {
    /// Ein Bit je Bindung, 1 = gerissen. Leer: Es ist ganz
    pub torn: Vec<u8>,
    /// Was hält, aber klafft: Bindung und wie weit von 1 bis 15. Nach Bindung geordnet
    pub open: Vec<(u32, u8)>,
    /// Steht noch etwas: Stücke am Fuß, unter denen nichts mehr ist. Aufsteigend
    pub bare: Vec<u32>,
    /// Nichts davon steht mehr
    pub fallen: bool,
}
impl Broken {
    /// Das Ding gibt es nicht mehr
    pub const GONE: Self = Self { torn: Vec::new(), open: Vec::new(), bare: Vec::new(), fallen: true };
    /// Nicht einmal ein Riss
    pub fn is_whole(&self) -> bool {
        self.torn.is_empty() && self.open.is_empty()
    }
    fn tore(&self, bond: u32) -> bool {
        self.torn.get(bond as usize / 8).is_some_and(|t| (t >> (bond % 8)) & 1 == 1)
    }
}
impl World {
    /// `None`: Dieses Ding gibt es nicht
    pub fn broken(&self, id: u32) -> Option<Broken> {
        self.get(id)?;
        let Some(w) = self.wrecks.list.get(&id) else {
            let hurt = self.wrecks.dents.get(&id).map_or(&[][..], |d| &d[..]);
            return Some(Broken { open: levels((0u32..).zip(hurt.iter().copied())).collect(), ..Broken::default() });
        };
        let mut torn = vec![0u8; w.shards.bonds.len().div_ceil(8)];
        (0..w.shards.bonds.len()).for_each(|k| torn[k / 8] |= 1 << (k % 8));
        w.bonds.iter().for_each(|b| torn[b.of as usize / 8] &= !(1 << (b.of % 8)));
        let mut open: Vec<_> = w.open().collect();
        open.sort_unstable();
        let fallen = w.chips.iter().all(|c| !c.anchor);
        let foot = |k: usize| w.shards.pieces[k].low <= w.shards.anchor;
        let lost = (0..w.chips.len()).filter(|k| !fallen && !w.chips[*k].anchor && foot(*k));
        let bare = lost.map(|k| k as u32).collect();
        Some(Broken { torn, open, bare, fallen })
    }
    /// Hier dasselbe brechen lassen. `hit`: Ort und Stoß des Schlags. `late`: Es geschah vor langer Zeit, zu sehen ist
    /// nur noch, was steht
    pub fn break_like(&mut self, id: u32, b: &Broken, hit: Option<(Vec3, Vec3)>, late: bool) {
        if b.torn.is_empty() {
            return self.crack_like(id, b, late);
        }
        // Ein anderes Modell oder ein Ding, das hier nicht brechen kann
        let count = self.breakable(id).map(|s| s.bonds.len());
        let Some(count) = count.filter(|n| n.div_ceil(8) == b.torn.len()) else { return };
        // Hier ist mehr gerissen als dort: Es wurde geflickt und brach gleich noch einmal
        let hold = |w: &super::Wreck| w.bonds.iter().filter(|x| !b.tore(x.of)).count();
        if self.wrecks.list.get(&id).is_some_and(|w| hold(w) < (0..count as u32).filter(|k| !b.tore(*k)).count()) {
            self.make_whole(id);
        }
        if !self.take_apart(id) {
            return;
        }
        let w = self.wrecks.list.get_mut(&id).unwrap();
        let (mut tears, mut open) = (vec![], vec![]);
        for mut x in std::mem::take(&mut w.bonds) {
            let tear = Tear { at: w.bond_at(&x), area: w.area(x.of) };
            if b.tore(x.of) {
                tears.push(tear);
                continue;
            }
            let hurt = b.open.binary_search_by_key(&x.of, |o| o.0).map_or(0.0, |k| hurt_of(b.open[k].1));
            if x.hurt <= OPEN && hurt > OPEN {
                open.push(tear);
            }
            x.hurt = hurt;
            w.bonds.push(x);
        }
        let falls = b.fallen && w.chips.iter().any(|c| c.anchor);
        let mut lost = falls;
        for (k, c) in w.chips.iter_mut().enumerate().filter(|(_, c)| c.anchor) {
            if b.fallen || b.bare.binary_search(&(k as u32)).is_ok() {
                (c.anchor, lost) = (false, true);
            }
        }
        if tears.is_empty() && !lost {
            if !late && !open.is_empty() {
                self.tell_crack(id, &open);
            }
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
        if !tears.is_empty() {
            self.tell_break(id, &tears);
        }
    }
    /// Es ist ganz oder hat nur Risse
    fn crack_like(&mut self, id: u32, b: &Broken, late: bool) {
        let old = self.wrecks.dents.remove(&id).unwrap_or_default();
        self.make_whole(id);
        let Some(s) = self.breakable(id).filter(|_| !b.open.is_empty()).cloned() else { return };
        let e = self.get(id).unwrap();
        let (at, size) = (e.xform(), (e.scale.x * e.scale.y * e.scale.z).powf(2.0 / 3.0));
        let (mut new, mut open) = (vec![0.0; s.bonds.len()], vec![]);
        for (k, level) in &b.open {
            let k = *k as usize;
            let Some(x) = s.bonds.get(k) else { continue };
            new[k] = hurt_of(*level);
            if old.get(k).is_none_or(|h| *h <= OPEN) {
                open.push(Tear { at: at.transform_point3(x.at), area: x.area * size });
            }
        }
        self.wrecks.dents.insert(id, new);
        if !late && !open.is_empty() {
            self.tell_crack(id, &open);
        }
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
