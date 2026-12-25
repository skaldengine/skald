//! Aus einem ganzen Ding werden seine Stücke, erst einmal noch fest verbunden.
use super::{Bind, Chip, Lump, Wreck, Wrecks, stuff_name};
use crate::{
    phys::{NewClump, Shells},
    world::{Entity, World},
};
use glam::Vec3;
use skald_asset::shatter::{Shard, Shards};
use std::{collections::BTreeMap, sync::Arc};

/// Fällt nichts Schwereres an: kg je m³ gelten für volle Größe, ein kleineres Ding wiegt weniger
fn volume(s: Vec3) -> f32 {
    s.x * s.y * s.z
}

impl World {
    /// Kann dieses Ding brechen?
    pub fn breakable(&self, id: u32) -> Option<&Arc<Shards>> {
        let e = self.get(id)?;
        if !e.breaks || e.char.is_some() { None } else { self.wrecks.kinds.get(&e.model) }
    }
    /// Ding in seine Stücke zerlegen, die noch zusammenhalten. Schäden aus früheren Schlägen bleiben.
    pub(super) fn take_apart(&mut self, id: u32) -> bool {
        if self.wrecks.list.contains_key(&id) {
            return true;
        }
        let Some(shards) = self.breakable(id).cloned() else { return false };
        let dt = self.dt.max(1e-3);
        let i = self.index(id).unwrap();
        let host = self.phys.core(id);
        let motion = self.phys.motion(host);
        let carried = self.is_carried(id);
        let e = &mut self.entities[i];
        // Ein Boot hat keinen Fuß, auf dem es stehen bliebe
        let free = carried || e.boat.is_some();
        let loose = free || e.body.as_ref().is_some_and(|b| b.mass > 0.0);
        let vel = motion.map_or((e.pos - e.prev.w_axis.truncate()) / dt, |m| m.0).clamp_length_max(20.0);
        let spin = motion.map_or(Vec3::ZERO, |m| m.1);
        let kind = e.body.as_ref().map(|b| b.desc.material.clone()).filter(|m| !m.is_empty());
        let kind = kind.unwrap_or_else(|| stuff_name(shards.kind).into());
        let layer = e.body.as_ref().map(|b| b.desc.layer.clone()).unwrap_or_default();
        // Ein loses Ding wiegt so viel, wie in der Szene steht
        let real: f32 = (0..shards.pieces.len()).map(|k| shards.weight(k)).sum::<f32>() * volume(e.scale);
        let share = e.body.as_ref().filter(|b| b.mass > 0.0).map_or(1.0, |b| b.mass / real.max(1e-4));
        let (at, scale) = ((e.pos, e.rot), e.scale);
        if let Some(b) = &mut e.body {
            b.on = false;
        }
        if carried {
            self.let_go(id);
        }
        let hung = self.phys.unhang(id);
        self.phys.remove(id);
        let kind = self.phys.rules.kind(&kind);
        let chips: Vec<_> = (0u32..)
            .zip(&shards.pieces)
            .map(|(k, p)| (k, p.mid * scale, (shards.weight(k as usize) * volume(scale) * share).max(0.002)))
            .collect();
        // Balken in einer Mauer klingen nach Holz, was auch immer das Ding ist
        let more: Vec<u16> = shards.grades.iter().map(|g| self.phys.rules.kind(stuff_name(g.kind))).collect();
        let of = |p: &Shard| if p.grade == 0 { kind } else { more[p.grade as usize - 1] };
        let kinds: Vec<u16> = if more.is_empty() { vec![] } else { shards.pieces.iter().map(of).collect() };
        let shells = self.wrecks.shells[&self.entities[i].model].clone();
        let (fixed, chips, shells, layer, kinds) = (!loose, &chips[..], &shells, &layer[..], &kinds[..]);
        let new = NewClump { id, at, vel, spin, fixed, chips, shells, scale, kind, layer, kinds };
        let (body, own) = self.phys.add_clump(&new);
        let mids: Vec<_> = own.iter().copied().zip(chips.iter().map(|c| c.1)).collect();
        self.phys.hang(hung, body, &mids);
        let anchor = |k: usize| !loose && shards.pieces[k].low <= shards.anchor;
        let chips: Vec<Chip> = own
            .into_iter()
            .zip(chips)
            .enumerate()
            .map(|(k, (body, c))| Chip { body, lump: 0, mass: c.2, anchor: anchor(k) })
            .collect();
        let hurt = self.wrecks.dents.remove(&id).unwrap_or_default();
        let bonds = 0..shards.bonds.len();
        let bonds = bonds.map(|k| Bind { of: k as u32, hurt: hurt.get(k).copied().unwrap_or(0.0) }).collect();
        let lump = Lump {
            body,
            fixed: !loose,
            at,
            prev: at,
            count: chips.len() as u32,
            calm: 0.0,
            fade: 0.0,
            born: self.time,
            wait: f32::MAX,
            dead: false,
            laid: false,
        };
        let model = self.entities[i].model.clone();
        let lift = vec![0.0; chips.len()];
        let (clumps, creaked) = (vec![lump], f64::MIN);
        let (truss, fall) = Default::default();
        let (busy, slick) = (0, 0.0);
        let w = Wreck { shards, model, scale, chips, bonds, clumps, kind, busy, slick, lift, creaked, truss, fall };
        self.wrecks.list.insert(id, w);
        let _ = self.seat_below(id);
        true
    }
    /// Trümmer eines Dings wegräumen
    pub(in crate::world) fn clear_wreck(&mut self, id: u32) {
        self.wrecks.dents.remove(&id);
        if let Some(w) = self.wrecks.list.remove(&id) {
            w.clumps.iter().filter(|l| !l.dead).for_each(|l| self.phys.drop_clump(l.body));
        }
    }
    /// Zerbrochenes wieder ganz machen
    pub fn mend(&mut self, id: u32) {
        if self.others.leads(self, id) {
            return;
        }
        self.others.broke(id, None);
        self.make_whole(id);
    }
    pub(super) fn make_whole(&mut self, id: u32) {
        if self.wrecks.list.contains_key(&id) {
            self.clear_wreck(id);
            // Mit dem Bruch ging auch der Rumpf, und das Deck kommt nach ihm
            if let Some(e) = self.get(id)
                && let Some(b) = e.boat.clone()
            {
                let (p, q, s) = (e.pos, e.rot, e.scale.x);
                let _ = self.phys.launch(id, &b, p, q, s);
            }
            let _ = self.collider(id, true);
        }
        self.wrecks.dents.remove(&id);
    }
}
impl Wrecks {
    pub fn new(kinds: BTreeMap<String, Arc<Shards>>) -> Self {
        let shells = kinds.iter().map(|(n, s)| (n.clone(), Arc::new(Shells::new(s)))).collect();
        Self { kinds, shells, ..Default::default() }
    }
    /// Zeigt dieses Ding schon seine Stücke?
    pub fn of(&self, e: &Entity) -> Option<&Wreck> {
        if self.list.is_empty() { None } else { self.list.get(&e.id) }
    }
}
