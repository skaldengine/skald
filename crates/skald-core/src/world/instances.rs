//! Welche Netze ein Bild zeigt: Sichtbarkeit, Entfernung, Material und Detailgrad je Ding.
use super::{Entity, World, lens::Gaze};
use crate::scene::Kind;
use glam::{Mat4, Vec3};
use skald_asset::MeshInfo;
use skald_render::{I_HELD, I_LAMP, I_TERRAIN, I_UNSEEN, I_WIND, Instance, KEYED, MAX_INST};
use skald_work::{each_with, gather, part};
use std::collections::HashMap;

/// So viele Dinge sieht ein Kern am Stück durch
const CHUNK: usize = 1024;

/// Ein Ding, das im Bild vorkommt
struct Shown<'a> {
    e: &'a Entity,
    mesh: u32,
    skinned: Option<u32>,
    size: f32,
    /// So viel davon ist an seiner Grenze schon verblasst, 0 bis 1
    faint: f32,
    model: Option<&'a MeshInfo>,
}

impl World {
    pub(super) fn instances(&self, mesh: &HashMap<String, u32>, slot: &HashMap<u32, u32>) -> Vec<Instance> {
        let all: &[Entity] = &self.entities;
        let shown = gather(all.len(), CHUNK, |r, out| self.shown(&all[r], mesh, slot, out));
        // Zerbrochenes zeigt statt seines Netzes viele Stücke
        let split = |s: &Shown| self.wrecks.of(s.e).is_some() || self.wrecks.cracked(s.e).is_some();
        let whole = self.wrecks.list.is_empty() && self.wrecks.dents.is_empty();
        let (broken, shown): (Vec<_>, Vec<_>) =
            if whole { (vec![], shown) } else { shown.into_iter().partition(split) };
        let gaze = self.any_held().then(|| self.gaze(self.panes.now));
        // Dann schneit es wirklich, statt nach [env] zu liegen. Für alle Dinge gleich hoch, also einmal gerechnet
        let white = self.scene.weather.is_some().then(|| self.weather_here().cover());
        // Die Liste von vorhin: Ihr Speicher ist schon da
        let mut out = self.spare.take();
        out.resize_with(shown.len(), || Instance::new(0, Mat4::IDENTITY));
        each_with(&mut out, CHUNK / 4, |k, i| *i = self.placed(&shown[k], gaze.as_ref(), white));
        for s in &broken {
            let like = self.placed(s, gaze.as_ref(), white);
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
        self.nearest(&mut out);
        out
    }
    fn shown<'a>(
        &'a self,
        all: &'a [Entity],
        mesh: &HashMap<String, u32>,
        slot: &HashMap<u32, u32>,
        out: &mut Vec<Shown<'a>>,
    ) {
        // Gleiche Modelle stehen meist hintereinander, das spart das Nachschlagen
        let (mut name, mut known) = ("", None);
        for e in all {
            if e.model != name {
                name = &e.model;
                known = mesh.get(name).map(|m| (*m, self.models.get(name).map(|m| &**m)));
            }
            let Some((m, model)) = known else { continue };
            let thin = self.thinned(e);
            // 1 = an der Grenze, ab der das Ding verschwindet
            let away = |e: &Entity, k: f32| if e.far > 0.0 { e.pos.distance(self.cam.pos) / (e.far * k) } else { 0.0 };
            let gone = away(e, thin.1);
            // Was jemand trägt, geht mit ihm
            let holder = e.attach.as_ref().and_then(|a| self.get(a.parent)).filter(|p| p.char.is_some());
            let holder = holder.map_or(0.0, |p| away(p, 1.0));
            if gone.max(holder) >= 1.0 || thin.0 <= 0.0 || self.hidden(e) {
                continue;
            }
            // Erst fragen, ob es sich verformt: Das tun die wenigsten, und Nachschlagen kostet bei allen
            let bends = e.char.is_some() || self.cloths.list.contains_key(&e.id);
            let skinned = if bends { slot.get(&e.id).copied() } else { None };
            if e.char.is_some() && skinned.is_none() {
                continue;
            }
            // Kurz vor der Grenze schrumpfen, sonst springt es ins Bild. Was Schatten wirft, ist oft groß: Dort geht es
            // schneller, sonst sähe man Häuser versinken
            let size = ((1.0 - gone) * if e.rt { 16.0 } else { 5.0 }).min(1.0);
            // Die Ecken von Figuren und Tüchern liegen schon in der Welt, kleiner werden können sie nicht: Sie verblassen
            let there = |gone: f32| ((1.0 - gone) * 10.0).min(1.0);
            let own = if skinned.is_some() { there(gone) * thin.0 } else { 1.0 };
            let faint = 1.0 - own.min(there(holder));
            out.push(Shown { e, mesh: m, skinned, size: size * thin.0, faint, model });
        }
    }
    /// `white`: Schnee, den das Wetter auf alles legt
    fn placed(&self, s: &Shown, gaze: Option<&Gaze>, white: Option<f32>) -> Instance {
        let mut i = self.instance(s.e, s.mesh, s.skinned, white);
        if s.size != 1.0 && s.skinned.is_none() {
            let k = Mat4::from_scale(Vec3::splat(s.size));
            (i.xform, i.prev) = (i.xform * k, i.prev * k);
        }
        // Ein Geist ist es schon ein wenig. Was in Flecken vergeht, bleibt dabei
        if s.faint > 0.0 && i.dissolve <= 0.0 {
            i.dissolve = (1.0 + i.dissolve) * (1.0 - s.faint) - 1.0;
        }
        if let (Some(h), Some(g)) = (&s.e.held, gaze) {
            (i.xform, i.rt) = (self.drawn(h, g), false);
            i.flags |= I_HELD;
        }
        // Gerade erst aufgetaucht: Es kommt von nirgendwo her
        if !s.e.shown {
            i.prev = i.xform;
        }
        tune(s, &mut i);
        i
    }
    /// Weniger Bewuchs für schwache Karten: Größe und Reichweite, je 0 bis 1. In der Nähe bleibt alles stehen, weiter
    /// weg schrumpfen erst die einen, dann die anderen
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
    pub(crate) fn hidden(&self, e: &Entity) -> bool {
        !e.visible
            || e.dissolve >= 1.0
            // Was vor einem Auge ist, sieht nur dieses
            || e.held.as_ref().is_some_and(|h| self.panes.now != h.view || self.veiled(h))
            || e.attach.as_ref().is_some_and(|a| self.get(a.parent).is_none_or(|p| !p.visible))
    }
    fn instance(&self, e: &Entity, mesh: u32, skinned: Option<u32>, white: Option<f32>) -> Instance {
        // Die Ecken von Figuren liegen schon in Weltkoordinaten
        let mut i = Instance::new(mesh, if skinned.is_some() { Mat4::IDENTITY } else { e.xform() });
        i.snow = match white {
            Some(w) => e.snow.max(w),
            None if e.snow < 0.0 => self.scene.env.snow_cover,
            None => e.snow,
        };
        (i.glow, i.tint, i.variation, i.dissolve) = (e.glow, e.tint, e.variation, e.dissolve);
        (i.rt, i.rt_detail) = (e.rt, e.rt_detail);
        i.id = e.id;
        if e.unseen {
            i.flags |= I_UNSEEN;
        }
        i.skinned = skinned;
        i.scars = e.scars;
        if e.light.as_ref().is_some_and(|l| l.kind == Kind::Mesh && l.strength() > 0.0) {
            i.flags |= I_LAMP;
        }
        if self.panes.hides(e.id) || e.attach.as_ref().is_some_and(|a| self.panes.hides(a.parent)) {
            i.flags |= I_UNSEEN;
        }
        let who = e.attach.as_ref().and_then(|a| self.get(a.parent)).unwrap_or(e);
        i.channels = e.channels as u16 | if self.keys.meets(who) { KEYED } else { 0 };
        i.wet = [(who.soak[0] * 255.0).floor() + who.wet.min(0.999), who.pos.y + who.soak[1]];
        // Was an jemandem hängt, ist mit ihm gemeint
        i.mark = if e.mark > 0 { e.mark } else { who.mark };
        // und wird mit ihm dreckig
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
}
/// Sonderfälle: lange Leiber, Laub, Gelände
fn tune(s: &Shown, i: &mut Instance) {
    if let Some(c) = s.e.char.as_ref().filter(|c| c.anim.rig.free.is_some()) {
        i.body = c.anim.global.iter().map(|g| g.1).collect();
        i.lod_bias = 1.6;
    }
    if s.e.wind {
        i.flags |= I_WIND;
        if s.model.is_some_and(|m| m.cards) {
            i.lod_bias = 0.45; // Laub verzeiht grobe Stufen, und es ist überall
        }
    }
    if s.model.is_some_and(|m| m.ground || m.materials.first().is_some_and(|m| m == "terrain")) {
        i.flags |= I_TERRAIN;
        i.lod_bias = 2.0;
    }
}
