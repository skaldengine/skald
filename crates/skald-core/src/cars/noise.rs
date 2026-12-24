//! Klang eines Autos: Motor, Reifen und Fahrtwind als gerechnete Dauerklänge, dazu Schalten, Turbo und Stöße.
use super::{Garage, Vehicle};
use crate::world::{AudioCmd, Ring, World};
use glam::Vec3;
use skald_drive::smooth;

/// Weiter weg ist ein Auto nicht zu hören
const FAR: f32 = 420.0;
const KINDS: [&str; 3] = ["engine", "tyre", "wind"];

#[derive(Clone, Default)]
pub struct Noise {
    /// Welche Dauerklänge gerade laufen
    on: [bool; 3],
    /// Geglättet, damit nichts knackt
    slip: f32,
    load: f32,
    bang: f32,
}
fn key(id: u32, k: usize) -> String {
    format!("car {id} {}", KINDS[k])
}
impl Noise {
    pub fn silence(&self, id: u32, out: &mut Vec<AudioCmd>) {
        for k in (0..3).filter(|k| self.on[*k]) {
            let (key, how) = (key(id, k), Ring::default());
            out.push(AudioCmd::Loop { key, name: "synth:wind".into(), vol: 0.0, fade: 0.2, how });
        }
    }
    fn hold(&mut self, id: u32, k: usize, name: String, vol: f32, how: Ring, out: &mut Vec<AudioCmd>) {
        if vol > 0.005 || self.on[k] {
            self.on[k] = vol > 0.005;
            let vol = if self.on[k] { vol } else { 0.0 };
            out.push(AudioCmd::Loop { key: key(id, k), name, vol, fade: 0.12, how });
        }
    }
}
impl Garage {
    pub(super) fn sing(&mut self, w: &mut World) {
        for (id, v) in &mut self.cars {
            let at = v.car.s.pos.as_vec3();
            if at.distance(w.eye_near(at)) > FAR {
                v.noise.silence(*id, &mut w.audio);
                v.noise.on = [false; 3];
                continue;
            }
            let worst = v.car.out.wheels.iter().filter(|o| o.touching).max_by(|a, b| a.slide.total_cmp(&b.slide));
            let (loose, wet) = worst.map_or((0.0, 0.0), |o| (self.surfaces.get(o.surface).loose, o.wet.min(1.0)));
            sing(*id, v, loose, wet, w);
        }
    }
}
fn sing(id: u32, v: &mut Vehicle, loose: f32, wet: f32, w: &mut World) {
    let (car, e) = (&v.car, &v.make.desc.engine);
    let ease = 1.0 - (-w.dt / 0.035).exp();
    let eye = w.eye_near(car.s.pos.as_vec3());
    // Der Mensch hört sein eigenes Auto vor allen anderen
    let own = v.driver.is_none();
    let (vol, priority) = if own { (1.0, Some(0.95)) } else { (0.75, Some(0.6)) };
    let at = |x: Vec3| Some(x);
    let mid = v.make.desc.middle();
    let back = Vec3::new(0.0, 0.35, v.make.desc.size[0] * 0.42);
    let out = &mut w.audio;
    let load = if car.out.cut { 0.0 } else { car.out.load.max(0.0) };
    v.noise.load += (load - v.noise.load) * ease;
    let rpm = car.rpm();
    let values = [v.noise.load, rpm / 1000.0, e.rough, e.loud];
    let how = Ring { on: Some(id), pos: at(back), values: Some(values), range: Some(FAR), priority, ..Ring::default() };
    // Was getreten wird, hat keinen Motor
    let vol_e = if e.sound == "none" { 0.0 } else { vol };
    let loud = vol_e * (0.45 + 0.4 * v.noise.load + 0.15 * (rpm / e.limit).min(1.0));
    v.noise.hold(id, 0, format!("synth:engine_{}", e.sound), loud, how, out);

    // Reifen: rollen, dann singen, dann kreischen
    let speed = car.s.vel.length();
    let slip = car.out.wheels.iter().filter(|o| o.touching).map(|o| {
        let share = o.load / (v.make.desc.mass * 2.45);
        smooth(0.72, 1.55, o.slip) * smooth(0.4, 4.0, o.slide) * share.min(1.4)
    });
    let slip = slip.fold(0.0, f32::max).min(1.0);
    v.noise.slip += (slip - v.noise.slip) * ease;
    let touching = car.out.wheels.iter().any(|o| o.touching);
    let roll = if touching { smooth(1.0, 45.0, speed) * 0.45 } else { 0.0 };
    let values = [v.noise.slip, speed * 3.6 / 100.0, loose, wet];
    let how = Ring {
        on: Some(id),
        pos: at(mid * 0.3),
        values: Some(values),
        range: Some(160.0),
        priority,
        ..Ring::default()
    };
    let vol_t = vol * (roll + 0.75 * v.noise.slip).min(1.0);
    v.noise.hold(id, 1, "synth:tyre".into(), vol_t, how, out);

    // Fahrtwind hört nur, wer mitfährt
    let near = 1.0 - smooth(8.0, 22.0, eye.distance(car.s.pos.as_vec3()));
    let gale = smooth(14.0, 85.0, speed) * near;
    let values = [gale, 1.15, 0.35, 0.0];
    let how = Ring { on: Some(id), pos: at(mid), values: Some(values), range: Some(60.0), ..Ring::default() };
    v.noise.hold(id, 2, "synth:wind".into(), 0.6 * gale, how, out);

    let once = |name: &str, vol: f32, values: [f32; 4]| {
        let how = Ring { pos: at(car.s.pos.as_vec3()), vol: Some(vol), values: Some(values), ..Ring::default() };
        AudioCmd::Play { name: name.into(), how }
    };
    if car.out.shifted && speed > 1.0 {
        out.push(once("synth:metal", 0.10 * vol, [0.25, 0.7, 0.2, 0.0]));
    }
    // Ein frischer Stoß: Blech, bei harten Stößen auch Glas
    if v.bang > v.noise.bang + 0.02 {
        out.push(once("synth:metal", 0.35 + 0.65 * v.bang, [0.4 + 0.6 * v.bang, 0.45, 0.8, 0.0]));
        if v.bang > 0.7 {
            out.push(once("synth:glass", 0.5 * v.bang, [v.bang, 1.0, 0.7, 0.0]));
        }
    }
    v.noise.bang = v.bang;
}
