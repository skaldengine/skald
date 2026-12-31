use super::{
    Entity, World,
    lens::Gaze,
    panes::Veil,
    slots::{Apart, Slot},
    things::still::Sort,
};
use crate::scene::Kind;
use glam::{Mat4, Vec3};
use skald_asset::MeshInfo;
use skald_render::{
    I_HELD, I_LAMP, I_LEAKS, I_SHEER, I_TERRAIN, I_UNSEEN, I_WIND, Instance, KEYED, MAX_INST, Still, nearest,
};
use skald_work::{each_with, gather, part};
use std::{collections::HashMap, ops::Range};

const CHUNK: usize = 1024;

struct Shown<'a> {
    e: &'a Entity,
    mesh: u32,
    skinned: Option<u32>,
    size: f32,
    faint: f32,
    model: Option<&'a MeshInfo>,
}

impl World {
    pub(super) fn instances(
        &self,
        mesh: &HashMap<String, u32>,
        slot: &HashMap<u32, u32>,
        moves: Option<u64>,
    ) -> (Vec<Instance>, Still, u32) {
        let white = self.scene.weather.is_some().then(|| self.weather_here().cover());
        let veil = self.veil_here();
        let key = moves.map(|m| (m, white.map(f32::to_bits), self.scene.env.snow_cover.to_bits()));
        let apart = self.set_apart(&veil);
        let (slots, epoch) = self.slots(mesh, key, &apart);
        let still = Still { epoch, stamps: slots.iter().map(|s| s.stamp).collect() };
        let shown = gather(self.entities.len(), CHUNK, |r, out| self.shown(r, &apart, (mesh, slot), out));
        let split = |s: &Shown| self.wrecks.of(s.e).is_some() || self.wrecks.cracked(s.e).is_some();
        let whole = self.wrecks.list.is_empty() && self.wrecks.dents.is_empty();
        let (broken, shown): (Vec<_>, Vec<_>) =
            if whole { (vec![], shown) } else { shown.into_iter().partition(split) };
        let gaze = self.any_held().then(|| self.gaze(self.panes.now));
        let (mut out, old) = self.spare.take();
        out.resize_with(slots.len() + shown.len(), || Instance::new(0, Mat4::IDENTITY));
        each_with(&mut out, CHUNK / 4, |k, i| match slots.get(k) {
            Some(_) if still.is_same(&old, k) => {}
            Some(s) => *i = self.placed(&self.standing(s, mesh), None, white, &veil),
            None => *i = self.placed(&shown[k - slots.len()], gaze.as_ref(), white, &veil),
        });
        for s in &broken {
            let like = self.placed(s, gaze.as_ref(), white, &veil);
            if let Some(w) = self.wrecks.of(s.e) {
                w.show(mesh, &like, &mut out);
            } else if let Some(hurt) = self.wrecks.cracked(s.e) {
                self.wrecks.show_cracked(&s.e.model, hurt, mesh, &like, &mut out);
            }
        }
        if let Some(l) = &self.sim {
            part!("simulation");
            l.instances(self, mesh, &mut out);
        }
        out.extend(self.fx.pieces.show(mesh));
        let had = out.len();
        let all = nearest(&mut out, self.cam.pos, MAX_INST as usize).is_none();
        let left_out = (had - out.len()) as u32;
        (out, if all { still } else { Still::default() }, left_out)
    }
    fn set_apart(&self, veil: &Veil) -> Apart {
        let sorted = |mut all: Vec<u32>| {
            all.sort_unstable();
            all.dedup();
            all
        };
        let broken = self.wrecks.list.keys().chain(self.wrecks.dents.keys());
        Apart {
            ids: sorted(broken.chain(self.cloths.list.keys()).copied().collect()),
            changed: sorted(self.keys.ids().chain(veil.ids()).collect()),
        }
    }
    fn standing(&self, s: &Slot, mesh: &HashMap<String, u32>) -> Shown<'_> {
        let e = &self.entities[s.at];
        let (mesh, model) = (mesh[&e.model], self.models.get(&e.model).map(|m| &**m));
        Shown { e, mesh, skinned: None, size: 1.0, faint: 0.0, model }
    }
    fn shown<'a>(
        &'a self,
        range: Range<usize>,
        apart: &Apart,
        (mesh, slot): (&HashMap<String, u32>, &HashMap<u32, u32>),
        out: &mut Vec<Shown<'a>>,
    ) {
        let all = &self.entities;
        let own = |i: &usize| match all.sort_at(*i) {
            Sort::Other => true,
            Sort::Plain(_) => apart.has(all.id_at(*i)),
            Sort::Nothing => false,
        };
        let (mut name, mut known) = ("", None);
        for e in range.filter(own).map(|i| &all[i]) {
            if e.model != name {
                name = &e.model;
                known = mesh.get(name).map(|m| (*m, self.models.get(name).map(|m| &**m)));
            }
            let Some((m, model)) = known else { continue };
            let thin = self.thinned(e);
            let away = |e: &Entity, k: f32| if e.far > 0.0 { e.pos.distance(self.cam.pos) / (e.far * k) } else { 0.0 };
            let gone = away(e, thin.1);
            let holder = e.parent().and_then(|p| self.get(p)).filter(|p| p.char.is_some());
            let holder = holder.map_or(0.0, |p| away(p, 1.0));
            if gone.max(holder) >= 1.0 || thin.0 <= 0.0 || self.hidden(e) {
                continue;
            }
            let bends = e.char.is_some() || self.cloths.list.contains_key(&e.id);
            let skinned = if bends { slot.get(&e.id).copied() } else { None };
            if e.char.is_some() && skinned.is_none() {
                continue;
            }
            let size = ((1.0 - gone) * if e.rt { 16.0 } else { 5.0 }).min(1.0);
            let there = |gone: f32| ((1.0 - gone) * 10.0).min(1.0);
            let own = if skinned.is_some() { there(gone) * thin.0 } else { 1.0 };
            let faint = 1.0 - own.min(there(holder));
            out.push(Shown { e, mesh: m, skinned, size: size * thin.0, faint, model });
        }
    }
    fn placed(&self, s: &Shown, gaze: Option<&Gaze>, white: Option<f32>, veil: &Veil) -> Instance {
        let mut i = self.instance(s.e, s.mesh, s.skinned, white);
        if s.e.unseen || veil.hides(s.e.id) {
            i.flags |= I_UNSEEN;
        }
        if s.size != 1.0 && s.skinned.is_none() {
            let k = Mat4::from_scale(Vec3::splat(s.size));
            (i.xform, i.prev) = (i.xform * k, i.prev * k);
        }
        if s.faint > 0.0 && i.dissolve <= 0.0 {
            i.dissolve = (1.0 + i.dissolve) * (1.0 - s.faint) - 1.0;
        }
        let share = veil.share(s.e.id);
        if share > 0.0 && i.dissolve <= 0.0 {
            i.flags |= if i.dissolve == 0.0 { I_SHEER } else { 0 };
            i.dissolve = (1.0 + i.dissolve) * (1.0 - share) - 1.0;
        }
        if let (Some(h), Some(g)) = (&s.e.held, gaze) {
            (i.xform, i.rt) = (self.drawn(h, g), false);
            i.flags |= I_HELD;
        }
        if !s.e.shown {
            i.prev = i.xform;
        }
        tune(s, &mut i);
        i
    }
    fn thinned(&self, e: &Entity) -> (f32, f32) {
        let less = self.desk.fewer[0];
        if less <= 0.0 || !e.name.is_empty() || e.far <= 0.0 || e.rt || e.body.is_some() {
            return (1.0, 1.0);
        }
        let d = e.pos.distance(self.cam.pos);
        let keep = 1.0 - less * ((d - 7.0) / 12.0).clamp(0.0, 1.0);
        let luck = (e.id.wrapping_mul(0x9E37_79B1) >> 16) as f32 / 65536.0;
        (((keep - luck) * 9.0).clamp(0.0, 1.0), 1.0 - less * 0.45)
    }
    pub(crate) fn hidden(&self, e: &Entity) -> bool {
        !e.is_drawn()
            || e.dissolve >= 1.0
            || e.held.as_ref().is_some_and(|h| self.panes.now != h.view || self.veiled(h))
    }
    fn instance(&self, e: &Entity, mesh: u32, skinned: Option<u32>, white: Option<f32>) -> Instance {
        let mut i = Instance::new(mesh, if skinned.is_some() { Mat4::IDENTITY } else { e.xform() });
        i.snow = match white {
            Some(w) => e.snow.max(w),
            None if e.snow < 0.0 => self.scene.env.snow_cover,
            None => e.snow,
        };
        (i.glow, i.tint, i.variation, i.dissolve) = (e.glow, e.tint, e.variation, e.dissolve);
        (i.rt, i.rt_detail) = (e.rt, e.rt_detail);
        i.flags |= if e.shelter { 0 } else { I_LEAKS };
        i.id = e.id;
        i.skinned = skinned;
        i.scars = e.scars;
        if e.light.as_ref().is_some_and(|l| l.kind == Kind::Mesh && l.strength() > 0.0) {
            i.flags |= I_LAMP;
        }
        let who = e.parent().and_then(|p| self.get(p)).unwrap_or(e);
        i.channels = e.channels as u16 | if self.keys.meets(who) { KEYED } else { 0 };
        i.wet = [(who.soak[0] * 255.0).floor() + who.wet.min(0.999), who.pos.y + who.soak[1]];
        i.mark = if e.mark > 0 { e.mark } else { who.mark };
        let d = if e.dirt > 0.0 { e } else { who };
        i.dirt = [d.dirt_color[0], d.dirt_color[1], d.dirt_color[2], d.dirt];
        (i.paint, i.shade) = (e.paint.clone(), e.shade.clone());
        i.decals = (!e.decals.is_empty()).then(|| e.decals.clone());
        if skinned.is_none() {
            i.prev = e.prev;
        } else {
            i.origin = Some((self.middle(e), e.scale.x));
        }
        i
    }
    fn middle(&self, e: &Entity) -> Vec3 {
        let model = || self.models.get(&e.model).map_or(Vec3::ZERO, |m| m.center * e.scale.x);
        if let Some(c) = &e.char {
            let down = c.anim.worn.then(|| c.anim.global.first()).flatten();
            return down.map_or(e.pos, |g| g.1 - Vec3::Y * model().y);
        }
        self.cloths.list.get(&e.id).map_or(e.pos, |c| {
            let (lo, hi) = c.bounds();
            (lo + hi) * 0.5 - model()
        })
    }
}
fn tune(s: &Shown, i: &mut Instance) {
    if let Some(c) = s.e.char.as_ref().filter(|c| c.anim.rig.free.is_some()) {
        i.body = c.anim.global.iter().map(|g| g.1).collect();
        i.lod_bias = 1.6;
    }
    if s.e.wind {
        i.flags |= I_WIND;
        if s.model.is_some_and(|m| m.cards) {
            i.lod_bias = 0.45;
        }
    }
    let made_of = |name: &str| s.model.is_some_and(|m| m.materials.first().is_some_and(|m| m == name));
    if made_of("block") {
        i.lod_bias = 8.0;
    }
    if s.model.is_some_and(|m| m.ground) || made_of("terrain") {
        i.flags |= I_TERRAIN;
        i.lod_bias = 2.0;
    }
}
