//! Teilchen, die ein Modell zeigen: Hülsen, Ziegel, Splitter eines Dings. Es sind wenige, dafür sind sie im Bild wie
//! jedes andere Ding beleuchtet, werfen Schatten und bleiben liegen. Deshalb fliegen sie hier und nicht auf der Karte.
use super::lamps::thrown;
use crate::{
    effects::{EmitterDesc, Hit},
    scene::Rng,
};
use glam::{Mat4, Quat, Vec3};
use skald_render::{EffectBatch, Instance};
use std::{collections::HashMap, f32::consts::TAU};

/// Mehr zugleich hat eine Welt nicht, dann verschwinden die ältesten
const MOST: usize = 256;
/// Nur in jedem so vielten Bild tastet ein Stück voraus, dazwischen gilt die Fläche von zuletzt
const SCAN: usize = 6;

/// Fläche in dieser Richtung, höchstens so weit weg: Ort und Normale
pub type Feel<'a> = &'a dyn Fn(Vec3, Vec3, f32) -> Option<(Vec3, Vec3)>;
/// Ecken eines Modells, `None` = nicht geladen
pub type Bounds<'a> = &'a dyn Fn(&str) -> Option<(Vec3, Vec3)>;

struct Piece {
    model: String,
    age: f32,
    life: f32,
    /// Mitte des Modells
    pos: Vec3,
    rot: Quat,
    prev: Option<Mat4>,
    vel: Vec3,
    /// Achse mal rad/s
    spin: Vec3,
    size: f32,
    /// Mitte und halbe Kanten des Modells
    mid: Vec3,
    half: Vec3,
    gravity: f32,
    drag: f32,
    wind: f32,
    hit: Hit,
    bounce: f32,
    tint: [f32; 4],
    fade: f32,
    luck: f32,
    plane: Option<(Vec3, f32)>,
    /// So will es liegen
    rest: Option<Quat>,
}
#[derive(Default)]
pub struct Pieces {
    all: Vec<Piece>,
    count: usize,
    warned: bool,
}
impl Pieces {
    pub(super) fn add(&mut self, e: &EmitterDesc, b: &EffectBatch, r: &mut Rng) {
        for _ in 0..b.count.min(MOST as u32) {
            let (pos, vel) = thrown(b, r);
            let own = e.palette.get((r.f() * e.palette.len() as f32) as usize).copied().unwrap_or([1.0; 3]);
            let color: [f32; 3] = std::array::from_fn(|i| e.color[i] * b.tint[i] * own[i]);
            let (z, axis) = (r.f(), Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)));
            let axis = axis.normalize_or(Vec3::X);
            let free = if e.spin != 0.0 { Quat::from_axis_angle(axis, r.range(0.0, TAU)) } else { Quat::IDENTITY };
            self.all.push(Piece {
                model: e.model.clone(),
                age: 0.0,
                life: r.range(e.life[0], e.life[1]),
                pos,
                rot: Quat::from_array(b.rot) * free,
                prev: None,
                vel,
                spin: axis * e.spin.to_radians() * r.range(0.4, 1.0),
                size: b.size[0] + (b.size[1] - b.size[0]) * z * z,
                mid: Vec3::ZERO,
                half: Vec3::ZERO,
                gravity: e.gravity,
                drag: e.drag,
                wind: e.wind,
                hit: e.hit,
                bounce: e.bounce,
                tint: [color[0], color[1], color[2], if color == [1.0; 3] { 0.0 } else { 1.0 }],
                fade: e.fade[1],
                luck: r.f(),
                plane: None,
                rest: None,
            });
        }
        let over = self.all.len().saturating_sub(MOST);
        self.all.drain(..over);
    }
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
    /// Einen Schritt weiter. `wind`: Luft an einem Ort in m/s
    pub fn step(&mut self, dt: f32, wind: &dyn Fn(Vec3) -> Vec3, feel: Feel, bounds: Bounds) {
        self.count += 1;
        let (count, warned) = (self.count, &mut self.warned);
        let mut nr = 0;
        self.all.retain_mut(|p| {
            nr += 1;
            let Some((lo, hi)) = bounds(&p.model) else {
                if !std::mem::replace(warned, true) {
                    log::warn!(
                        "an effect wants to throw the model '{}', but it is not loaded. Add it to preload",
                        p.model
                    );
                }
                return false;
            };
            (p.mid, p.half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
            p.fly(dt, wind, (count + nr) % SCAN == 0, feel);
            p.age < p.life
        });
    }
    pub(super) fn inherit(&mut self, old: &mut Pieces, by: Vec3) {
        *self = std::mem::take(old);
        for p in &mut self.all {
            p.pos += by;
            p.prev = p.prev.map(|m| Mat4::from_translation(by) * m);
            p.plane = p.plane.map(|(n, d)| (n, d + n.dot(by)));
        }
    }
    /// `mesh`: Nummern der Netze
    pub fn show(&self, mesh: &HashMap<String, u32>) -> impl Iterator<Item = Instance> {
        self.all.iter().filter_map(move |p| {
            let at = p.xform();
            Some(Instance {
                prev: p.prev.unwrap_or(at),
                tint: p.tint,
                variation: p.luck,
                dissolve: ((p.age / p.life - 1.0) / p.fade.max(1e-3) + 1.0).clamp(0.0, 1.0),
                // Kleinkram kostet Strahlen mehr, als man sieht
                rt: p.half.max_element() * p.size > 0.06,
                ..Instance::new(*mesh.get(&p.model)?, at)
            })
        })
    }
}
impl Piece {
    fn xform(&self) -> Mat4 {
        let at = self.pos - self.rot * (self.mid * self.size);
        Mat4::from_scale_rotation_translation(Vec3::splat(self.size), self.rot, at)
    }
    /// So weit ragt es in Richtung `n`
    fn reach(&self, n: Vec3) -> f32 {
        (self.rot.inverse() * n).abs().dot(self.half) * self.size
    }
    fn fly(&mut self, dt: f32, wind: &dyn Fn(Vec3) -> Vec3, scan: bool, feel: Feel) {
        self.prev = (self.age > 0.0).then(|| self.xform());
        let new = self.age == 0.0;
        self.age += dt;
        if let (Some(to), Some((n, d))) = (self.rest, self.plane) {
            // Es kippt auf seine Seite, statt dorthin zu springen
            if self.rot.dot(to).abs() < 0.99999 {
                self.rot = self.rot.slerp(to, 1.0 - (-16.0 * dt).exp());
                self.pos -= n * (n.dot(self.pos) - d - self.reach(n));
            }
            return;
        }
        let air = if self.wind == 0.0 { Vec3::ZERO } else { wind(self.pos) * self.wind };
        self.vel.y -= self.gravity * dt;
        self.vel = air + (self.vel - air) * (-self.drag * dt).exp();
        if self.hit != Hit::None && (scan || new) {
            let v = self.vel.length();
            let (dir, big) = (if v > 0.05 { self.vel / v } else { Vec3::NEG_Y }, self.half.length() * self.size);
            // Bis zum nächsten Tasten, mit etwas Vorrat
            let found = feel(self.pos, dir, v * dt * (SCAN + 3) as f32 + big + 0.05);
            self.plane = found.map(|(p, n)| (n, n.dot(p)));
        }
        self.pos += self.vel * dt;
        self.rot = (Quat::from_scaled_axis(self.spin * dt) * self.rot).normalize();
        let Some((n, d)) = self.plane else { return };
        let gap = n.dot(self.pos) - d - self.reach(n);
        if gap < -0.6 - self.half.length() * self.size {
            // Weit dahinter: Die Fläche war kleiner, als es schien
            self.plane = None;
        } else if gap < 0.0 {
            self.pos -= n * gap;
            self.meet(n);
        }
    }
    fn meet(&mut self, n: Vec3) {
        let hard = -self.vel.dot(n);
        if hard <= 0.0 {
            return;
        }
        let along = self.vel + n * hard;
        match self.hit {
            Hit::None => {}
            Hit::Slide => self.vel = along * 0.9,
            Hit::Die => self.age = self.life,
            Hit::Land => self.lie(n),
            Hit::Bounce if hard < 0.5 && n.y > 0.5 && along.length() < 0.8 => self.lie(n),
            Hit::Bounce => {
                self.vel = along * 0.68 + n * hard * self.bounce;
                // Es rollt in die Richtung, in die es rutscht, und jeder Stoß wirft es ein wenig aus der Bahn
                let r = (self.half.max_element() * self.size).max(0.01);
                let odd = self.rot * Vec3::new(self.luck - 0.5, 0.3, 0.5 - self.luck);
                self.spin = (n.cross(along) * 0.5 / r + odd * hard * 6.0).clamp_length_max(35.0);
            }
        }
    }
    /// Auf die nächste Seite legen, lieber auf eine breite
    fn lie(&mut self, n: Vec3) {
        let (l, wide) = (self.rot.inverse() * n, self.half.max_element().max(1e-6));
        let score = |i: usize| l[i].abs() - 1.5 * self.half[i] / wide;
        let i = (0..3).max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap_or(1);
        let side = Vec3::AXES[i] * if l[i] < 0.0 { -1.0 } else { 1.0 };
        self.rest = Some((Quat::from_rotation_arc(self.rot * side, n) * self.rot).normalize());
        self.vel = Vec3::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    fn run(e: &EmitterDesc, secs: f32) -> Pieces {
        let (mut p, mut r) = (Pieces::default(), Rng(3));
        let start = EffectBatch { count: 20, pos: [0.0, 2.0, 0.0], ..e.batch(0) };
        p.add(e, &start, &mut r);
        let floor = |from: Vec3, dir: Vec3, max: f32| {
            let t = -from.y / dir.y;
            (dir.y < 0.0 && t <= max).then(|| (from + dir * t, Vec3::Y))
        };
        // Ein flaches Brett, dessen Nullpunkt an einem Ende liegt
        let board = |_: &str| Some((Vec3::new(0.0, -0.01, -0.1), Vec3::new(0.4, 0.01, 0.1)));
        (0..(secs / DT) as usize).for_each(|_| p.step(DT, &|_| Vec3::ZERO, &floor, &board));
        p
    }
    #[test]
    fn boards_fall_and_lie_flat_on_the_ground() {
        let e = EmitterDesc {
            model: "board".into(),
            size: [1.0, 1.0],
            life: [20.0, 20.0],
            spread: 2.0,
            spin: 400.0,
            gravity: 9.8,
            drag: 0.1,
            hit: Hit::Bounce,
            fade: [0.0, 0.1],
            ..Default::default()
        };
        let p = run(&e, 12.0);
        assert_eq!(p.all.len(), 20);
        let flat = p.all.iter().filter(|q| q.rest.is_some() && (q.pos.y - 0.01).abs() < 0.01).count();
        assert!(flat >= 13, "{flat} of 20 lie flat");
        assert!(p.all.iter().all(|q| q.pos.y > 0.0));
        let mesh = HashMap::from([("board".to_string(), 7)]);
        assert!(p.show(&mesh).all(|i| i.mesh == 7 && i.rt && i.dissolve == 0.0));
    }
    #[test]
    fn a_model_that_is_missing_stops_nothing() {
        let e = EmitterDesc { model: "nowhere".into(), ..Default::default() };
        let mut p = Pieces::default();
        p.add(&e, &EffectBatch { count: 3, ..e.batch(0) }, &mut Rng(1));
        p.step(DT, &|_| Vec3::ZERO, &|_, _, _| None, &|_| None);
        assert!(p.is_empty());
    }
    #[test]
    fn leaves_go_with_the_air_around_them() {
        let e = EmitterDesc { model: "leaf".into(), life: [9.0, 9.0], drag: 2.0, wind: 1.0, ..Default::default() };
        let mut p = Pieces::default();
        for x in [-5.0, 5.0] {
            p.add(&e, &EffectBatch { count: 1, pos: [x, 0.0, 0.0], ..e.batch(0) }, &mut Rng(1));
        }
        // Nur rechts bläst es
        let fan = |p: Vec3| if p.x > 0.0 { Vec3::Z * 4.0 } else { Vec3::ZERO };
        (0..120).for_each(|_| p.step(DT, &fan, &|_, _, _| None, &|_| Some((Vec3::splat(-0.1), Vec3::splat(0.1)))));
        let z = |right: bool| p.all.iter().find(|q| (q.pos.x > 0.0) == right).unwrap().pos.z;
        assert!(z(true) > 4.0 && z(false).abs() < 2.0, "{} {}", z(true), z(false));
    }
}
