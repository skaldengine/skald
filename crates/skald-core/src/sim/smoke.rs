//! Rauch aus den Schornsteinen, solange jemand wach ist oder arbeitet, und Feuer auf Häusern, die brennen. Nur im
//! Bild und in der Nähe, je Haus ein paar Mal in der Sekunde, reihum.
use super::Living;
use crate::{fx::FxDesc, world::World};
use glam::{Quat, Vec3};
use skald_render::{Camera, Lamp};
use skald_sim::{
    table::{HEADING, X, Z},
    town::{Town, col::*},
};
use std::iter::once;

/// So oft in der Sekunde kommt eine Gruppe von Häusern dran, und so viele Gruppen gibt es
const TURNS: f32 = 60.0;
const GROUPS: usize = 15;
const FAR: f32 = 620.0;
/// So weit leuchtet ein Brand
const GLARE: f32 = 55.0;

/// Wo in der Runde und wie viel Zeit noch offen ist
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Turn {
    at: usize,
    left: f32,
}
impl Living {
    pub(super) fn smoke(&mut self, w: &mut World) {
        let Some(t) = &self.sim.town else { return };
        self.turn.left = (self.turn.left + w.dt * TURNS).min(8.0);
        let rows = self.sim.stage.tables[HOUSES].rows();
        while self.turn.left >= 1.0 {
            self.turn.left -= 1.0;
            self.turn.at = (self.turn.at + 1) % GROUPS;
            for r in (self.turn.at..rows).step_by(GROUPS) {
                self.chimney(w, t, r);
            }
        }
        for h in t.fires() {
            self.blaze(w, t, *h as usize);
        }
        for e in self.sim.events.iter().filter(|e| e.table == HOUSES && e.name == "burnt") {
            let at = Vec3::new(e.x, w.ground(e.x, e.z), e.z);
            fall(w, at);
        }
    }
    /// Ort im Haus zu Ort in der Welt und wie weit die nächste Kamera weg ist, die es sieht. `None` = keine: zu weit weg
    /// oder hinter ihr. Bis `near` gilt auch, was hinter ihr ist
    fn on_house(&self, w: &World, r: usize, p: [f32; 3], near: f32) -> Option<(Vec3, f32)> {
        let h = &self.sim.stage.tables[HOUSES];
        let (x, z) = (h.f(X)[r], h.f(Z)[r]);
        let at = Vec3::new(x, w.ground(x, z), z);
        // Auf einem geteilten Bildschirm raucht es für jeden
        let seen = |c: &Camera| {
            let way = at - c.pos;
            let far = way.length();
            let ahead = || way.dot((c.target - c.pos).normalize_or(Vec3::NEG_Z)) >= far * 0.45;
            (far <= FAR && (far <= near || ahead())).then_some(far)
        };
        let far = once(&w.cam).chain(w.panes.more.iter().map(|m| &m.0)).filter_map(seen).min_by(f32::total_cmp)?;
        let turned = Quat::from_rotation_y(h.f(HEADING)[r].to_radians()) * Vec3::from(p);
        Some((at + turned, far))
    }
    fn chimney(&self, w: &mut World, t: &Town, r: usize) {
        let h = &self.sim.stage.tables[HOUSES];
        if !h.is_live(r) || h.f(BURNING)[r] > 0.0 {
            return;
        }
        let works = &t.list.works[h.u(KIND)[r] as usize];
        let all = &works.desc.chimneys;
        let look = h.u(LOOK)[r] as usize % works.desc.looks.len().max(1);
        let Some(p) = all.get(look).or(all.last()) else { return };
        let people = &self.sim.stage.tables[PEOPLE];
        let awake = || t.inside[r].iter().any(|p| people.u(DOING)[*p as usize] != SLEEPS);
        // In jedem zweiten Haus ist gerade kein Feuer im Herd, das wechselt mit den Stunden
        let hour = self.sim.clock.hour() as u32 / 2;
        let lit = skald_sim::chance::mix((r as u64) << 8 | hour as u64) % 5 < 3;
        let busy = works.desc.workers > 0 && h.u(PRESENT)[r] > 0;
        if !(busy || lit && awake()) {
            return;
        }
        let Some((pos, far)) = self.on_house(w, r, *p, 40.0) else { return };
        // Fern genügen weniger, dafür größere Wolken
        let few = (90.0 / far).powi(2).clamp(0.04, 1.0);
        if w.fx.chance() > few {
            return;
        }
        let size = 0.3 / few.powf(0.28);
        let desc = FxDesc {
            pos,
            vel: Vec3::Y * 1.7,
            spread: 0.22,
            size,
            grow: 6.0,
            life: 6.0,
            drag: 0.35,
            wind: 0.35,
            color: [0.55, 0.55, 0.57, if busy { 0.2 } else { 0.13 }],
            ..FxDesc::default()
        };
        w.puff(&desc, 1);
    }
    /// Höhe, in der Flammen aus dem Dach schlagen: knapp unter dem Schornstein, sonst im oberen Drittel
    fn roof(&self, w: &World, t: &Town, r: usize) -> f32 {
        let all = &t.works(&self.sim.stage, r).desc;
        let look = self.sim.stage.tables[HOUSES].u(LOOK)[r] as usize % all.looks.len().max(1);
        let top = || all.looks.get(look).map_or(5.5, |m| (w.top_of(m) * 0.7).max(0.6));
        all.chimneys.get(look).or(all.chimneys.last()).map_or_else(top, |p| (p[1] - 1.8).max(2.0))
    }
    /// Der Schein der Brände auf den Häusern ringsum
    pub(crate) fn glare(&self, w: &World) -> Vec<Lamp> {
        let Some(town) = &self.sim.town else { return vec![] };
        let h = &self.sim.stage.tables[HOUSES];
        let one = |r: &u32| {
            let r = *r as usize;
            let f = h.f(BURNING)[r];
            // Der Schein reicht vor die Kamera, auch wenn das Feuer hinter ihr brennt
            let up = self.roof(w, town, r) + 3.0;
            let (pos, _) = self.on_house(w, r, [0.0, up, 0.0], GLARE * 2.0).filter(|_| f > 0.0)?;
            let t = w.time as f32 + r as f32 * 1.7;
            let k = 0.85 + 0.1 * (t * 9.1).sin() * (t * 5.3).cos() + 0.05 * (t * 21.0).sin();
            let color = Vec3::new(1.0, 0.42, 0.12) * 150.0 * f * k;
            Some(Lamp { id: 5 << 60 | r as u64, pos, color, radius: 1.5, range: GLARE, ..Default::default() })
        };
        town.fires().iter().filter_map(one).take(24).collect()
    }
    fn blaze(&self, w: &mut World, t: &Town, r: usize) {
        let h = &self.sim.stage.tables[HOUSES];
        let f = h.f(BURNING)[r];
        if !h.is_live(r) || f <= 0.0 {
            return;
        }
        let [a, b] = t.works(&self.sim.stage, r).desc.size;
        let Some((pos, far)) = self.on_house(w, r, [0.0, self.roof(w, t, r), 0.0], 40.0) else { return };
        let few = (120.0 / far).clamp(0.25, 1.0);
        let area = Vec3::new(a * 0.32, 1.6, b * 0.32);
        let mut some = |per_second: f32, d: FxDesc| {
            let n = per_second * few * w.dt;
            let n = n as u32 + (w.fx.chance() < n.fract()) as u32;
            w.puff(&FxDesc { pos, area, ..d }, n);
        };
        some(
            70.0 * f,
            FxDesc {
                kind: "flamme".into(),
                color: [5.0, 1.5, 0.28, 0.9],
                vel: Vec3::Y * 3.2,
                spread: 0.7,
                size: 1.1 + f * 1.3,
                grow: 0.4,
                life: 0.9,
                wind: 0.3,
                ..FxDesc::default()
            },
        );
        some(
            9.0 * f,
            FxDesc {
                kind: "glut".into(),
                vel: Vec3::Y * 5.0,
                spread: 2.0,
                wind: 0.8,
                life: 3.0,
                size: 0.05,
                ..FxDesc::default()
            },
        );
        some(
            8.0 * (0.3 + f),
            FxDesc {
                vel: Vec3::Y * 4.2,
                spread: 0.8,
                size: 1.5,
                grow: 5.0,
                life: 8.0,
                drag: 0.3,
                wind: 0.6,
                color: [0.07, 0.065, 0.06, 0.5],
                ..FxDesc::default()
            },
        );
    }
}
/// Ein ausgebranntes Haus stürzt zusammen: eine Wolke, die am Boden entlangrollt, und Funken
fn fall(w: &mut World, at: Vec3) {
    if at.distance(w.eye_near(at)) > FAR {
        return;
    }
    let dust = FxDesc {
        pos: at + Vec3::Y * 1.5,
        area: Vec3::new(4.0, 1.5, 4.0),
        vel: Vec3::Y * 0.8,
        spread: 4.0,
        size: 1.8,
        grow: 4.0,
        life: 7.0,
        drag: 1.2,
        wind: 0.4,
        color: [0.2, 0.18, 0.16, 0.45],
        ..FxDesc::default()
    };
    w.puff(&dust, 40);
    let sparks = FxDesc {
        kind: "glut".into(),
        vel: Vec3::Y * 7.0,
        spread: 4.0,
        life: 3.5,
        wind: 0.8,
        pos: at + Vec3::Y * 2.0,
        area: Vec3::new(3.0, 1.0, 3.0),
        ..FxDesc::default()
    };
    w.puff(&sparks, 60);
}
