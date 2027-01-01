use super::things::CHAR;
use super::{Char, Entity, World};
use crate::fx::Scenery;
use glam::Vec3;
use skald_render::{Camera, EffectGust, Instance, Room, Shows, Tread, View};
use skald_work::part;
use std::{collections::HashMap, iter::once};

impl World {
    pub fn view(&self, mesh: &HashMap<String, u32>, slot: &HashMap<u32, u32>) -> View {
        self.seen(mesh, slot, None)
    }
    pub fn view_known(&self, mesh: &HashMap<String, u32>, slot: &HashMap<u32, u32>, moves: u64) -> View {
        self.seen(mesh, slot, Some(moves))
    }
    pub fn shows(&self) -> Shows {
        let (env, air) = self.air();
        let plan = self.sim.as_ref().and_then(|l| l.ground_plan());
        Shows::of(&env, &air, plan.is_some(), self.scape.is_some())
    }
    fn seen(&self, mesh: &HashMap<String, u32>, slot: &HashMap<u32, u32>, moves: Option<u64>) -> View {
        if crate::FLAT {
            return self.dressed(self.plain());
        }
        let cam = self.shaken(self.panes.now);
        let (mut lights, fires) = {
            part!("lights");
            self.lights(mesh)
        };
        self.key_lights(&mut lights);
        let (mut ribbons, bands) = self.fx.ribbons(cam.pos, &|x, z| self.surface(x, z));
        self.ai_lines(&mut ribbons);
        self.guide_lines(&mut ribbons);
        let (env, air) = self.air();
        let snowfall = env.snowfall;
        let (instances, still, left_out) = {
            part!("things");
            self.instances(mesh, slot, moves)
        };
        self.dressed(View {
            cam,
            env,
            air,
            fields: self.fields.clone(),
            shades: self.shades.all.clone(),
            waters: self.shades.waters.clone(),
            compute: self.steps.compute.clone(),
            asked: self.steps.asked(self.clock()),
            screens: self.screens.view(self.clock()),
            crowd: self.sim.as_ref().and_then(|l| l.crowd(self)),
            snow_cover: if self.scene.weather.is_some() { 0.0 } else { self.scene.env.snow_cover },
            snow_least: if self.scene.weather.is_some() { self.weather_here().cover() } else { 0.0 },
            fewer: self.desk.fewer[0],
            lights,
            fires,
            effects: {
                part!("particles");
                let cams: Vec<Vec3> = once(cam.pos).chain(self.panes.more.iter().map(|m| m.0.pos)).collect();
                let things = self.fx.things();
                let rows = rows(&things, &instances);
                let row = |id: u32| things.binary_search(&id).map_or(0, |k| rows[k]);
                self.fx.view(&Scenery { cams: &cams, share: 1.0 - self.desk.fewer[1], wind: self.wind(), row: &row })
            },
            instances,
            still,
            left_out,
            volumes: self.fx.volumes(cam.pos, &|p| self.wind_at(p)),
            ribbons,
            bands,
            stamps: self.stamps.clone(),
            marks: Some(self.marks(snowfall)),
            decals: self.decals.all.clone(),
            water: self.water.clone(),
            tide: self.tide(self.seen_from.unwrap_or(cam.pos)),
            drops: self.drops.clone(),
            mists: self.mists(cam.pos),
            rooms: self.rooms(),
            treads: self.treads(),
            rubber: self.garage.as_ref().and_then(|g| g.marks.rubber.clone()),
            drying: self.garage.as_ref().and_then(|g| g.damp.as_ref()?.seen.clone()),
            probe: self.probe(),
            plan: self.sim.as_ref().and_then(|l| l.ground_plan()),
            ..self.plain()
        })
    }
    fn plain(&self) -> View {
        View {
            cam: self.shaken(self.panes.now),
            time: self.clock(),
            dt: self.dt.max(1e-4),
            fade: self.fade,
            cut: self.cut,
            ui: self.ui.items.clone(),
            ui_looks: self.ui.looks.clone(),
            backdrop: self.desk.backdrop,
            ..Default::default()
        }
    }
    fn dressed(&self, mut v: View) -> View {
        if self.panes.is_mirror(self.panes.now) {
            v.ui.clear();
        } else {
            self.ui.hand_over(&mut v, self.pane(self.panes.now), self.panes.now);
        }
        v
    }
    pub(super) fn shaken(&self, k: usize) -> Camera {
        let mut cam = *self.eye_of(k);
        if k == 0 {
            cam.focus = self.focus();
        }
        cam.fov = self.pane_fov(k, self.desk.fov(cam.fov));
        let all = (self.shake + self.panes.shake.get(k).copied().unwrap_or(0.0)).min(1.4);
        let shake = all * self.desk.settings.shake().sqrt();
        if shake > 0.0 {
            let (t, a) = (self.clock() * 31.0 + all * 9.0, shake * shake);
            let n = |k: f32| (t * k).sin() * 0.6 + (t * k * 1.73 + k).sin() * 0.4;
            cam.target += Vec3::new(n(1.0), n(1.31), n(0.83)) * a * 0.10;
            cam.pos += Vec3::new(n(0.7), n(1.17), n(1.05)) * a * 0.035;
            cam.roll += n(0.9) * a * 1.1;
        }
        if cam.sway > 0.0 {
            let t = self.clock();
            let n = |k: f32, p: f32| (t * k + p).sin() * 0.55 + (t * k * 2.37 + p * 1.7).sin() * 0.3;
            let fine = |p: f32| (t * 7.3 + p).sin() * (t * 1.9 + p * 3.0).sin() * 0.12;
            let a = cam.sway * cam.pos.distance(cam.target) * (cam.fov / 45.0).clamp(0.3, 1.5) * 0.014;
            let right = (cam.target - cam.pos).cross(Vec3::Y).normalize_or(Vec3::X);
            cam.target += (right * (n(0.9, 0.0) + fine(1.0)) + Vec3::Y * (n(1.1, 2.0) + fine(4.0)) * 0.8) * a;
            cam.pos += (right * n(0.7, 5.0) + Vec3::Y * n(1.3, 3.0)) * cam.sway * 0.012;
            cam.roll += n(0.6, 1.0) * cam.sway * 0.35;
        }
        cam
    }
    fn rooms(&self) -> Vec<Room> {
        let own = self.places().flat_map(|s| &s.indoor).map(|r| r.room());
        let whole = self.zones.iter().filter_map(|z| z.indoor());
        own.chain(whole).collect()
    }
    fn treads(&self) -> Vec<Tread> {
        let mut out = vec![];
        for e in self.entities.of(CHAR).filter(|e| e.is_drawn()) {
            let Some(c) = &e.char else { continue };
            if c.anim.rig.free.is_none() {
                out.push(Tread {
                    pos: e.pos.into(),
                    radius: 0.30 + c.desc.radius * 1.4 * e.scale.x,
                    vel: c.vel.into(),
                    gust: 0.0,
                });
            } else if c.anim.line.at.len() > 3 {
                out.extend(gusts(e, c));
            }
        }
        self.tyres(&mut out);
        out.extend(self.fx.stirs().map(|(p, r, v)| Tread { pos: p.into(), radius: r, vel: v.into(), gust: 0.0 }));
        let flat = |g: EffectGust| Tread { pos: g.pos, radius: g.front, vel: [0.0; 3], gust: g.power / 8.0 };
        out.extend(self.fx.gusts().filter(|g| g.front > 0.0).map(flat));
        out
    }
}
impl World {
    fn tyres(&self, out: &mut Vec<Tread>) {
        for v in self.garage.iter().flat_map(|g| g.cars.values()) {
            let (at, d, vel) = (v.car.origin(), &v.make.desc, v.car.s.vel);
            if at.distance_squared(self.cam.pos) > 60.0 * 60.0 {
                continue;
            }
            let (ahead, speed) = (v.car.s.rot * Vec3::NEG_Z, vel.length());
            let radius = d.size[1] * 0.5 + 0.2;
            for k in [-0.5, 0.5] {
                let pos = (at + ahead * d.wheelbase * k).into();
                out.push(Tread { pos, radius, vel: vel.into(), gust: 0.0 });
            }
            if speed > 12.0 {
                out.push(Tread { pos: at.into(), radius: 4.0, vel: vel.into(), gust: (speed / 45.0).min(1.0) * 0.8 });
            }
        }
    }
}
fn rows(ids: &[u32], all: &[Instance]) -> Vec<u32> {
    let mut out = vec![0; ids.len()];
    if ids.is_empty() {
        return out;
    }
    for (i, one) in all.iter().enumerate() {
        if let Ok(k) = ids.binary_search(&one.id)
            && out[k] == 0
        {
            out[k] = i as u32 + 1;
        }
    }
    out
}
fn gusts(e: &Entity, c: &Char) -> [Tread; 3] {
    let (at, v0) = (&c.anim.line.at, c.vel.length());
    [1, at.len() / 3, at.len() * 2 / 3].map(|k| Tread {
        pos: at[k].into(),
        radius: 9.0 + 3.0 * c.desc.radius * e.scale.x,
        vel: ((at[k - 1] - at[k]).normalize_or_zero() * v0).into(),
        gust: (v0 / 25.0).min(2.5),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Mat4;
    #[test]
    fn a_thing_is_found_by_its_first_row() {
        let all = [4, 9, 4, 2].map(|id| Instance { id, ..Instance::new(0, Mat4::IDENTITY) });
        assert_eq!(rows(&[2, 3, 4], &all), [4, 0, 1]);
        assert!(rows(&[], &all).is_empty());
    }
}
