use super::{NONE, Smash, Tear, debris::KEEP, gape::OPEN, hurt_of, levels, weaker};
use crate::world::World;
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Broken {
    pub torn: Vec<u8>,
    pub open: Vec<(u32, u8)>,
    pub bare: Vec<u32>,
    pub fallen: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lies: Vec<(u32, Vec3, Quat)>,
}
impl Broken {
    pub const GONE: Self =
        Self { torn: Vec::new(), open: Vec::new(), bare: Vec::new(), fallen: true, lies: Vec::new() };
    pub fn is_whole(&self) -> bool {
        self.torn.is_empty() && self.open.is_empty()
    }
    fn tore(&self, bond: u32) -> bool {
        self.torn.get(bond as usize / 8).is_some_and(|t| (t >> (bond % 8)) & 1 == 1)
    }
}
impl World {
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
        Some(Broken { torn, open, bare, fallen, lies: vec![] })
    }
    pub fn trace(&self) -> String {
        let mut out = String::new();
        for (id, w) in &self.wrecks.list {
            let of = self.broken(*id).unwrap_or_default();
            out += &format!("  wreck {id} busy {} bare {:?} lies {:?}\n", w.busy, of.bare, self.rubble(*id).iter().map(|l| l.0).collect::<Vec<_>>());
            for (n, l) in w.clumps.iter().enumerate().filter(|(_, l)| !l.dead) {
                let own: Vec<usize> = (0..w.chips.len()).filter(|k| w.chips[*k].lump == n as u32).collect();
                let kg: f32 = own.iter().map(|k| w.chips[*k].mass).sum();
                let v = self.phys.clump(l.body).map_or(-1.0, |c| c.vel.length());
                let at = own.first().map(|k| w.spot(*k)).unwrap_or_default();
                out += &format!("    {n} fixed {} chips {own:?} kg {kg:.0} calm {:.2} laid {} v {v:.3} at {at:.3} q {:.3}\n", l.fixed, l.calm, l.laid, l.at.1);
            }
        }
        out
    }
    pub(crate) fn rubble(&self, id: u32) -> Vec<(u32, Vec3, Quat)> {
        let Some(w) = self.wrecks.list.get(&id) else { return vec![] };
        let mut kg = vec![0.0; w.clumps.len()];
        let mut first = vec![None; w.clumps.len()];
        for (k, c) in w.chips.iter().enumerate().filter(|c| c.1.lump != NONE) {
            kg[c.lump as usize] += c.mass;
            first[c.lump as usize].get_or_insert(k as u32);
        }
        let fine = |x: f32, n: f32| (x * n).round() / n;
        let lie = |(k, l): (usize, &super::Lump)| {
            let calm = !l.fixed && !l.dead && l.fade == 0.0 && l.calm > 0.2;
            let q = Quat::from_array(l.at.1.to_array().map(|x| fine(x, 1e4)));
            (calm && (w.is_building() || kg[k] >= KEEP)).then_some((first[k]?, (l.at.0 * 1e3).round() / 1e3, q))
        };
        let mut all: Vec<_> = w.clumps.iter().enumerate().filter_map(lie).collect();
        all.sort_unstable_by_key(|l| l.0);
        all
    }
    pub fn break_like(&mut self, id: u32, b: &Broken, hit: Option<(Vec3, Vec3)>, late: bool) {
        if b.torn.is_empty() {
            return self.crack_like(id, b, late);
        }
        let count = self.breakable(id).map(|s| s.bonds.len());
        let Some(count) = count.filter(|n| n.div_ceil(8) == b.torn.len()) else { return };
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
            let tear = w.tear(&x);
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
            return self.sweep(id, &b.lies);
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
                open.push(Tear { at: at.transform_point3(x.at), area: x.area * size, kind: weaker(&s, x).kind });
            }
        }
        self.wrecks.dents.insert(id, new);
        if !late && !open.is_empty() {
            self.tell_crack(id, &open);
        }
    }
    fn sweep(&mut self, id: u32, lies: &[(u32, Vec3, Quat)]) {
        let Some(w) = self.wrecks.list.get_mut(&id) else { return };
        w.fall = Default::default();
        let mut first = vec![None; w.clumps.len()];
        for (k, c) in w.chips.iter().enumerate().filter(|c| c.1.lump != NONE) {
            first[c.lump as usize].get_or_insert(k as u32);
        }
        for (k, l) in w.clumps.iter_mut().enumerate().filter(|(_, l)| !l.fixed && !l.dead) {
            let old = first[k].and_then(|f| lies.binary_search_by_key(&f, |l| l.0).ok()).map(|i| lies[i]);
            if let Some((_, p, q)) = old.filter(|l| l.1.is_finite() && l.2.length_squared() > 0.5) {
                (l.at, l.prev) = ((p, q.normalize()), (p, q.normalize()));
                self.phys.put_clump(l.body, l.at);
                continue;
            }
            let mine = |c: &&mut super::Chip| c.lump == k as u32;
            if w.chips.iter().filter(|c| c.lump == k as u32).map(|c| c.mass).sum::<f32>() < KEEP {
                l.dead = true;
                self.phys.drop_clump(l.body);
                w.chips.iter_mut().filter(mine).for_each(|c| c.lump = NONE);
            }
        }
    }
}
