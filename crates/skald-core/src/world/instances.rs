//! Welche Netze ein Bild zeigt: Sichtbarkeit, Entfernung, Material und Detailgrad je Ding.
use super::{Entity, World};
use glam::{Mat4, Vec3};
use skald_render::{I_TERRAIN, I_WIND, Instance, MAX_INST};
use std::collections::HashMap;

impl World {
    pub(super) fn instances(&self, mesh: &HashMap<String, u32>, slot: &HashMap<u32, u32>) -> Vec<Instance> {
        let mut out = vec![];
        for e in &self.entities {
            let Some(&m) = mesh.get(&e.model) else { continue };
            // 1 = an der Grenze, ab der das Ding verschwindet
            let gone = if e.far > 0.0 { e.pos.distance(self.cam.pos) / e.far } else { 0.0 };
            if gone >= 1.0 || self.hidden(e) {
                continue;
            }
            let skinned = slot.get(&e.id).copied().filter(|_| e.char.is_some() || self.cloths.list.contains_key(&e.id));
            if e.char.is_some() && skinned.is_none() {
                continue;
            }
            let mut i = self.instance(e, m, skinned);
            if gone > 0.8 && !e.rt {
                // Kurz vor der Grenze schrumpfen, sonst springt es ins Bild
                i.xform *= Mat4::from_scale(Vec3::splat((1.0 - gone) * 5.0));
            }
            self.tune(e, &mut i);
            match self.wrecks.of(e) {
                Some(w) => w.show(mesh, &i, &mut out),
                None => out.push(i),
            }
        }
        self.nearest(&mut out);
        out
    }
    /// Mehr Dinge, als die Karte fasst: Die fernsten bleiben weg. Die Reihenfolge der übrigen ändert sich nicht.
    fn nearest(&self, all: &mut Vec<Instance>) {
        let most = MAX_INST as usize;
        if all.len() <= most {
            return;
        }
        // Gelände bleibt immer, sein Ursprung sagt nichts über seinen Abstand
        let far = |i: &Instance| {
            if i.flags & I_TERRAIN != 0 { 0.0 } else { i.xform.w_axis.truncate().distance_squared(self.cam.pos) }
        };
        let mut d: Vec<f32> = all.iter().map(far).collect();
        let limit = *d.select_nth_unstable_by(most, f32::total_cmp).1;
        all.retain(|i| far(i) < limit);
    }
    fn hidden(&self, e: &Entity) -> bool {
        !e.visible
            || e.dissolve >= 1.0
            || e.attach.as_ref().is_some_and(|a| self.get(a.parent).is_none_or(|p| !p.visible))
    }
    fn instance(&self, e: &Entity, mesh: u32, skinned: Option<u32>) -> Instance {
        // Die Ecken von Figuren liegen schon in Weltkoordinaten
        let mut i = Instance::new(mesh, if skinned.is_some() { Mat4::IDENTITY } else { e.xform() });
        i.snow = if e.snow < 0.0 { self.scene.env.snow_cover } else { e.snow };
        (i.glow, i.tint, i.variation, i.dissolve, i.rt) = (e.glow, e.tint, e.variation, e.dissolve, e.rt);
        i.skinned = skinned;
        i.paint = e.paint.clone();
        if skinned.is_none() {
            i.prev = e.prev;
        } else {
            i.origin = Some((self.middle(e), e.scale.x));
        }
        i
    }
    /// Wo eine Figur oder ein Tuch wirklich ist: Gefallene und Gewehtes sind nicht mehr dort, wo ihr Ding steht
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
    /// Sonderfälle: lange Leiber, Laub, Gelände
    fn tune(&self, e: &Entity, i: &mut Instance) {
        if let Some(c) = e.char.as_ref().filter(|c| c.anim.rig.free.is_some()) {
            i.body = c.anim.global.iter().map(|g| g.1).collect();
            i.lod_bias = 1.6;
        }
        let model = self.models.get(&e.model);
        if e.wind {
            i.flags |= I_WIND;
            if model.is_some_and(|m| m.cards) {
                i.lod_bias = 0.45; // Laub verzeiht grobe Stufen, und es ist überall
            }
        }
        if model.is_some_and(|m| m.materials.first().is_some_and(|m| m == "terrain")) {
            i.flags |= I_TERRAIN;
            i.lod_bias = 2.0;
        }
    }
}
