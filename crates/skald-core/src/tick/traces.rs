//! Was Figuren hinterlassen: Fußspuren, aufgewirbelter Staub, Spritzer und Wellenringe.
use crate::{
    anim::Footfall,
    fx::FxDesc,
    world::{Event, World},
};
use glam::{Quat, Vec3};
use skald_render::Stamp;

impl World {
    /// Waten: Wellenringe, solange der Körper den Spiegel durchstößt. `real`: wirkliche Geschwindigkeit
    pub(super) fn wade(&mut self, i: usize, real: Vec3) {
        self.soak(i);
        let e = &self.entities[i];
        let (c, p, s) = (e.char.as_ref().unwrap(), e.pos, e.scale.x);
        let deep = self.wet(p).map_or(0.0, |w| w.y - p.y);
        if e.visible && deep > 0.02 && deep < c.desc.height * s {
            let v = Vec3::new(real.x, 0.0, real.z);
            let r = c.desc.radius * s * 0.8;
            let bob = 0.0015 * (self.time as f32 * 3.0 + e.id as f32).sin();
            self.drops.push([p.x + v.x * 0.05, p.z + v.z * 0.05, r, bob + 0.010 * v.length().min(3.0)]);
            self.wade_through(p, v, r, deep);
        }
    }
    /// Im Wasser wird nass, was darin ist, und trocknet danach in anderthalb Minuten
    fn soak(&mut self, i: usize) {
        let e = &self.entities[i];
        let (p, s) = (e.pos, e.scale.x);
        let swims = e.char.as_ref().is_some_and(|c| c.travel.as_ref().is_some_and(|t| t.afloat()));
        let deep = self.wet(p).map_or(0.0, |w| w.y - p.y + 0.06 * s);
        let e = &mut self.entities[i];
        let high = if swims { 9.0 * s } else { deep };
        if high > 0.08 * s && high >= e.soak[1] - 0.02 {
            e.soak = [(e.soak[0] + self.dt * 5.0).min(1.0), high];
        } else if e.soak[0] > 0.0 {
            // Der Saum sinkt langsam, weil das Wasser abläuft
            e.soak[0] = (e.soak[0] - self.dt / 90.0).max(0.0);
            if e.soak[0] == 0.0 {
                e.soak[1] = 0.0;
            }
        }
    }
    pub(super) fn footfalls(&mut self, i: usize, real: Vec3) {
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        let falls = std::mem::take(&mut c.anim.falls);
        let (id, s, print) = (e.id, e.scale.x, c.desc.print);
        if !e.visible {
            return;
        }
        for mut f in falls {
            if f.on == 0 {
                f.pos.y = self.ground(f.pos.x, f.pos.z);
            }
            self.events.push(Event::Step { entity: id, pos: f.pos, force: f.force, on: f.on });
            if let Some(w) = self.wet(f.pos).filter(|w| w.y > f.pos.y + 0.03) {
                self.splash(Vec3::new(f.pos.x, w.y, f.pos.z), f.force, s, real);
            } else if let Some(deep) = self.gives(f.pos, print[2]).filter(|_| f.on == 0) {
                // Schnee liegt nur auf dem Gelände, nicht auf Brücken und Stufen
                self.imprint(&f, [print[0], print[1], deep], s, real);
            }
        }
    }
    /// Tiefe eines Abdrucks. In einer Landschaft bestimmt sie der Boden, solange kein Schnee auf ihm liegt
    fn gives(&self, p: Vec3, print: f32) -> Option<f32> {
        let Some(s) = self.scape.as_ref().filter(|_| print > 0.0) else { return (print > 0.0).then_some(print) };
        if self.scene.env.snow_cover > 0.3 || self.weather.snow_depth > 0.02 {
            return Some(print);
        }
        let deep = print.min(s.country.soft(p, self.dug().map(|d| &**d)));
        (deep > 0.002).then_some(deep)
    }
    fn splash(&mut self, at: Vec3, force: f32, s: f32, real: Vec3) {
        self.drops.push([at.x, at.z, 0.10 * s, -0.05 * force]);
        let drop = FxDesc {
            kind: "gischt".into(),
            pos: at,
            vel: Vec3::new(real.x * 0.35, 1.5, real.z * 0.35),
            spread: 0.9 * s,
            size: 0.012 * s,
            grow: 0.8,
            life: 0.55,
            drag: 0.4,
            gravity: 9.0,
            color: [1.0, 1.0, 1.0, 0.55],
            ..Default::default()
        };
        self.puff(&drop, (22.0 * force * s) as u32);
    }
    /// Abdruck und Staub. `print = [0, 0, 0]` heißt fester Boden, dann kommt niemand hierher.
    fn imprint(&mut self, f: &Footfall, print: [f32; 3], s: f32, real: Vec3) {
        let d = Quat::from_rotation_y(f.yaw.to_radians()) * Vec3::NEG_Z;
        self.stamp(Stamp {
            pos: [f.pos.x + d.x * 0.03, f.pos.z + d.z * 0.03],
            dir: [d.x, d.z],
            len: print[0] * s,
            width: print[1] * s,
            depth: print[2] * s,
            pack: 0.9,
        });
        let puff = FxDesc {
            pos: f.pos + Vec3::Y * 0.03,
            vel: Vec3::new(real.x * 0.12, 0.25, real.z * 0.12),
            spread: 0.35 * s,
            size: 0.05 * s,
            grow: 3.0,
            life: 0.7,
            drag: 3.0,
            color: [0.9, 0.95, 1.0, 0.16 * f.force],
            wind: 0.3,
            ..Default::default()
        };
        self.puff(&puff, (3.0 * f.force * s) as u32);
    }
}
