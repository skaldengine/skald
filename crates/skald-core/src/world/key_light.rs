use super::{Entity, World, things::CHAR};
use crate::{phys::Sight, scene::KeyLight};
use glam::{FloatExt, Vec3};
use skald_render::{Camera, Env, KEYED, Lamp, Probe};
use std::collections::HashMap;

const KEY: u64 = 5 << 60;
const FIGURES: usize = 4;
const LAMPS: usize = 6;
const LUMA: Vec3 = Vec3::new(0.2126, 0.7152, 0.0722);

#[derive(Clone, Default)]
pub struct Keys {
    now: HashMap<u32, Mood>,
    eye: Vec3,
}
#[derive(Clone, Copy)]
struct Mood {
    dir: Vec3,
    light: Vec3,
    sky: Vec3,
    side: f32,
    gain: [f32; 2],
}
impl Mood {
    fn towards(&self, new: &Mood, k: f32) -> Self {
        Self {
            dir: self.dir.lerp(new.dir, k).normalize_or(new.dir),
            light: self.light.lerp(new.light, k),
            sky: self.sky.lerp(new.sky, k),
            side: self.side.lerp(new.side, k * 0.5),
            gain: self.gain,
        }
    }
    fn adapt(&mut self, l: &KeyLight, stops: f32, dt: f32) {
        let step = |old: f32, want: f32, low: f32| (old + want.clamp(-1.0, 1.0) * dt * 1.5).clamp(low, l.adapt);
        self.gain[0] = step(self.gain[0], l.contrast - stops.abs(), -l.adapt);
        self.gain[1] = step(self.gain[1], -stops - l.contrast * 2.2, 0.0);
    }
}
impl Keys {
    pub(super) fn inherit(&mut self, old: &mut Keys, ids: &[(u32, u32)]) {
        self.now = ids.iter().filter_map(|i| Some((i.1, old.now.remove(&i.0)?))).collect();
    }
    pub(super) fn ids(&self) -> impl Iterator<Item = u32> {
        self.now.keys().copied()
    }
    pub(super) fn meets(&self, e: &Entity) -> bool {
        self.now.contains_key(&e.id)
    }
}

impl World {
    pub fn step_keys(&mut self, cam: &Camera, seen: Option<(u32, f32)>) {
        self.keys.eye = cam.pos;
        let on: Vec<(u32, KeyLight)> = self.keyed().into_iter().map(|(e, l)| (e.id, l)).collect();
        if on.is_empty() {
            return self.keys.now.clear();
        }
        let dt = self.input.dt.clamp(0.0, 0.05);
        let k = 1.0 - (-dt * 4.0).exp();
        let (env, lamps) = (self.air().0, self.lights(&HashMap::new()).0);
        let right = (cam.target - cam.pos).cross(Vec3::Y).normalize_or(Vec3::X);
        let mut now = HashMap::new();
        for (id, l) in on {
            let Some(e) = self.get(id) else { continue };
            let new = self.surround(e, &env, &lamps, right);
            let mut m = match self.keys.now.get(&id) {
                Some(o) if self.cut => Mood { gain: o.gain, ..new },
                Some(o) => o.towards(&new, k),
                None => new,
            };
            if let Some((_, stops)) = seen.filter(|s| s.0 == id) {
                m.adapt(&l, stops, dt);
            }
            now.insert(id, m);
        }
        self.keys.now = now;
    }
    fn keyed(&self) -> Vec<(&Entity, KeyLight)> {
        let (eye, away) = (self.keys.eye, self.hidden_here());
        let shown = |e: &&Entity| !self.hidden(e) && !e.unseen && away.binary_search(&e.id).is_err();
        let mut all: Vec<_> = self
            .entities
            .of(CHAR)
            .filter(shown)
            .filter_map(|e| {
                let c = e.char.as_ref().filter(|c| c.key_light > 0.0)?;
                Some((e, KeyLight::new(c.desc.key_light.as_ref()?, &self.scene.key_light)))
            })
            .filter(|(e, l)| e.pos.distance(eye) < l.far)
            .collect();
        all.sort_by(|a, b| a.0.pos.distance_squared(eye).total_cmp(&b.0.pos.distance_squared(eye)));
        all.truncate(FIGURES);
        all
    }
    fn surround(&self, e: &Entity, env: &Env, lamps: &[Lamp], right: Vec3) -> Mood {
        let at = e.pos + Vec3::Y * tall(e) * 0.75;
        let not_me = Sight { ignore: e.id, ..Default::default() };
        let free = |to: Vec3, far: f32| self.phys.look(at, to, far, self.height.as_deref(), &not_me).is_none();
        let mut from: Vec<(Vec3, Vec3, f32)> = vec![];
        for l in lamps.iter().filter(|l| l.channels & e.channels as u16 != 0) {
            let d = l.pos.distance(at);
            if d < l.range {
                let edge = 1.0 - (d / l.range).powi(4);
                let light = l.color * edge * edge / (d * d).max(0.2);
                from.push(((l.pos - at).normalize_or(Vec3::Y), light, (d - l.gap.max(0.4)).max(0.0)));
            }
        }
        from.sort_by(|a, b| b.1.dot(LUMA).total_cmp(&a.1.dot(LUMA)));
        from.truncate(LAMPS);
        if env.sun_strength > 0.0 {
            from.push((env.sun_dir(), Vec3::from(env.sun_color) * env.sun_strength, 200.0));
        }
        let (mut dir, mut light) = (Vec3::ZERO, Vec3::ZERO);
        for (to, c, far) in from {
            if free(to, far) {
                dir += to * c.dot(LUMA);
                light += c;
            }
        }
        let up = [Vec3::Y, Vec3::new(0.7, 0.7, 0.0), Vec3::new(-0.7, 0.7, 0.0), Vec3::new(0.0, 0.7, 0.7)];
        let open = up.iter().filter(|d| free(**d, 40.0)).count() as f32 / up.len() as f32;
        let sky = (Vec3::from(env.zenith) + Vec3::from(env.horizon)) * 0.5 * env.sky * open;
        let dir = dir.normalize_or(Vec3::new(0.3, 0.8, 0.5).normalize());
        Mood { dir, light, sky, side: if dir.dot(right) < 0.0 { -1.0 } else { 1.0 }, gain: [0.0; 2] }
    }
    pub(super) fn key_lights(&self, out: &mut Vec<Lamp>) {
        for (e, l) in self.keyed() {
            let (Some(m), Some(c)) = (self.keys.now.get(&e.id), &e.char) else { continue };
            let h = tall(e);
            let at = e.pos + Vec3::Y * h * 0.8;
            let back = (self.keys.eye - at).with_y(0.0).normalize_or(Vec3::Z);
            let side = Vec3::Y.cross(back).normalize_or(Vec3::X) * m.side;
            let gone = ((at.distance(self.keys.eye) / l.far - 0.7) / 0.3).clamp(0.0, 1.0);
            let level = (m.light + m.sky * 3.0).dot(LUMA).max(l.floor) * c.key_light * (1.0 - gone);
            let warm = tone(m.light + m.sky * 0.3);
            let cold = tone(m.sky + m.light * 0.15);
            let [rim, fill] = m.gain.map(f32::exp2);
            let set = [
                (m.dir * 0.7 + side * 0.75 + back * 0.55 + Vec3::Y * 0.45, l.key * fill, l.key_color, warm, 0.35, 1.0),
                (side * -0.55 - back + Vec3::Y * 0.6, l.rim * rim, l.rim_color, warm.lerp(cold, 0.5), 0.12, 1.3),
                (back - side * 0.5 + Vec3::Y * 0.05, l.fill * fill, l.fill_color, cold, 0.6, 1.2),
            ];
            for (i, (to, share, own, color, size, far)) in set.into_iter().enumerate() {
                let (to, d) = (to.normalize_or(back), h * 1.5 * far);
                out.push(Lamp {
                    id: KEY | (e.id as u64) << 2 | i as u64,
                    pos: at + to * d,
                    dir: -to,
                    side: at,
                    color: own.map_or(color, Vec3::from) * level * share * d * d,
                    radius: h * size,
                    range: d * 3.0,
                    channels: KEYED,
                    gap: d - h * 0.9,
                    fog: 0.0,
                    ..Default::default()
                });
            }
        }
    }
    pub(super) fn probe(&self) -> Option<Probe> {
        let (e, _) = self.keyed().into_iter().next()?;
        let h = tall(e);
        Some(Probe { id: e.id, foot: e.pos + Vec3::Y * h * 0.35, head: e.pos + Vec3::Y * h, radius: h * 0.16 })
    }
}
fn tall(e: &Entity) -> f32 {
    e.char.as_ref().map_or(1.8, |c| c.desc.height * e.scale.y).max(0.3)
}
fn tone(c: Vec3) -> Vec3 {
    (c / c.dot(LUMA).max(1e-5)).lerp(Vec3::ONE, 0.25)
}
