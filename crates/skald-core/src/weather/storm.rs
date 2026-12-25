use super::{Weather, WeatherDesc};
use crate::{
    fx::BoltDesc,
    scene::Rng,
    world::{AudioCmd, Event, Ring, World},
};
use glam::Vec3;
use skald_render::{Camera, Lamp};

const SOUND: f32 = 343.0;
const COLOR: Vec3 = Vec3::new(0.72, 0.82, 1.0);
const STRIKE: (f32, f32) = (2.5, 30.0);

#[derive(Clone, Default)]
pub struct Storm {
    wait: f32,
    at: Vec3,
    age: f32,
    strokes: Vec<(f32, f32)>,
    thunder: Vec<Thunder>,
}
#[derive(Clone)]
struct Thunder {
    after: f32,
    pos: Vec3,
    dist: f32,
    pitch: f32,
}
impl Storm {
    pub fn plan(&mut self, r: &mut Rng) {
        self.wait = -(1.0 - r.f()).max(1e-3).ln() * 60.0;
    }
    pub fn shift(&mut self, by: Vec3) {
        self.at += by;
        self.thunder.iter_mut().for_each(|t| t.pos += by);
    }
    fn glow(&self) -> f32 {
        let one = |&(t, k): &(f32, f32)| if self.age < t { 0.0 } else { k * (-(self.age - t) / 0.055).exp() };
        self.strokes.iter().map(one).sum()
    }
}
fn roll(ear: Vec3, t: &Thunder, vol: f32) -> Ring {
    let to = t.pos + Vec3::Y * 900.0 - ear;
    Ring {
        pos: Some(ear + to.normalize_or(Vec3::Y) * 40.0),
        size: Some(60.0),
        range: Some(500.0),
        vol: Some(vol),
        pitch: Some(t.pitch),
        priority: Some(90.0),
        ..Ring::default()
    }
}

impl Weather {
    pub(super) fn thunder(&mut self, w: &mut World, d: &WeatherDesc, dt: f32) {
        self.storm.age += dt;
        let (k, often) = self.wildest();
        self.storm.wait -= dt * often;
        if often > 0.0 && self.storm.wait <= 0.0 {
            let (at, ground) = (self.aim(w, w.eye_of(k)), self.rng.f() < 0.6);
            self.strike(w, d, at, ground);
            self.storm.plan(&mut self.rng);
        }
        self.storm.thunder.iter_mut().for_each(|t| t.after -= dt);
        for t in self.storm.thunder.extract_if(.., |t| t.after <= 0.0) {
            let vol = (1.15 - t.dist / 9000.0).clamp(0.12, 1.0);
            if !d.sounds.thunder.is_empty() {
                let name = d.sounds.thunder.clone();
                w.audio.push(AudioCmd::Play { name, how: roll(w.cam.pos, &t, vol) });
            }
            w.events.push(Event::Thunder { pos: t.pos, distance: t.dist, volume: vol });
        }
    }
    fn aim(&mut self, w: &World, cam: &Camera) -> Vec3 {
        let r = &mut self.rng;
        let common = w.base.is_some();
        let (eye, look) = if common { (w.common_eye(), Vec3::X) } else { (cam.pos, cam.target - cam.pos) };
        let wide = if r.f() < 0.65 { 0.6 } else { std::f32::consts::PI };
        let a = look.z.atan2(look.x) + r.range(-wide, wide);
        let p = eye + Vec3::new(a.cos(), 0.0, a.sin()) * (700.0 + 5200.0 * r.f().powf(1.4));
        Vec3::new(p.x, w.ground(p.x, p.z), p.z)
    }
    pub(super) fn strike(&mut self, w: &mut World, d: &WeatherDesc, at: Vec3, ground: bool) {
        let r = &mut self.rng;
        let high = d.top() - d.cloud_base;
        let from = Vec3::new(
            at.x + r.range(-350.0, 350.0),
            d.cloud_base + high * r.range(0.08, 0.30),
            at.z + r.range(-350.0, 350.0),
        );
        let mut t = 0.0;
        let strokes = (0..2 + (r.f() * 3.0) as usize)
            .map(|k| {
                let s = (t, if k == 0 { 1.0 } else { r.range(0.35, 0.9) });
                t += r.range(0.05, 0.16);
                s
            })
            .collect();
        let near = |p: Vec3| match w.base {
            Some(_) => p.distance(w.common_eye()),
            None => (0..w.panes.count()).map(|k| p.distance(w.eye_of(k).pos)).fold(f32::MAX, f32::min),
        };
        let far = near(at);
        let cloud = Vec3::new(from.x, d.cloud_base + high * 0.3, from.z);
        let dist = far.min(near(cloud));
        if ground && from.y - at.y > 5.0 {
            w.fx.bolt(BoltDesc {
                from,
                to: at,
                color: [26.0, 32.0, 46.0, 1.0],
                width: (far * 0.0004).max(0.10),
                life: t + 0.16,
                jag: (from.y - at.y) * 0.11,
                light: 0.0,
                ..Default::default()
            });
        }
        let pitch = (1.12 - dist / 12_000.0).clamp(0.7, 1.12) * r.range(0.93, 1.07);
        self.storm.thunder.push(Thunder { after: dist / SOUND, pos: at, dist, pitch });
        (self.storm.at, self.storm.age, self.storm.strokes) = (cloud, 0.0, strokes);
        if ground {
            w.scorch(at, STRIKE.0, STRIKE.1);
        }
        w.events.push(Event::Lightning { pos: at, distance: dist, ground });
    }
    pub fn flash_light(&self) -> Option<Lamp> {
        let k = self.storm.glow();
        (k > 0.02).then(|| Lamp {
            id: 5 << 60,
            pos: self.storm.at,
            radius: 60.0,
            color: COLOR * k * 2.6e7,
            range: 14_000.0,
            ..Default::default()
        })
    }
    pub(super) fn flash(&self) -> ([f32; 3], f32, [f32; 3]) {
        (self.storm.at.into(), self.storm.glow(), (COLOR * 26.0).into())
    }
}
