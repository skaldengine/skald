//! Zufall, der an jedem Ort immer derselbe ist. Nur Grundrechenarten: Jeder Rechner einer Runde im Netz muss auf den Bit
//! genau dieselbe Welt bekommen, Winkelfunktionen rundet jeder anders.
use glam::{DVec2, DVec3, IVec3, Vec2, Vec3};

pub fn hash(p: IVec3, seed: u32) -> u32 {
    let mut h = seed
        ^ (p.x as u32).wrapping_mul(0x8DA6_B343)
        ^ (p.y as u32).wrapping_mul(0xD816_3841)
        ^ (p.z as u32).wrapping_mul(0xCB1A_B31F);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}
/// Zahlen der Reihe nach, zu einem Ort und einem Zweck
pub struct Dice(u32);
impl Dice {
    pub fn new(p: IVec3, seed: u32) -> Self {
        Self(hash(p, seed))
    }
    /// 0 bis knapp unter 1
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(0x9E37_79B1).wrapping_add(0x7F4A_7C15);
        let x = (self.0 ^ (self.0 >> 16)).wrapping_mul(0x85EB_CA6B);
        ((x ^ (x >> 13)) >> 8) as f32 / 16_777_216.0
    }
    /// Von `a` bis `b`, beide möglich
    pub fn between(&mut self, a: i32, b: i32) -> i32 {
        a + ((self.next() * (b - a + 1) as f32) as i32).min(b - a)
    }
}

fn ease(f: f32) -> f32 {
    f * f * f * (f * (f * 6.0 - 15.0) + 10.0)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Acht Richtungen in der Fläche
fn slope(h: u32, f: Vec2) -> f32 {
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    match h >> 9 & 7 {
        0 => f.x,
        1 => -f.x,
        2 => f.y,
        3 => -f.y,
        4 => (f.x + f.y) * D,
        5 => (f.x - f.y) * D,
        6 => (f.y - f.x) * D,
        _ => (-f.x - f.y) * D,
    }
}
/// Zwölf Kanten eines Würfels
fn edge(h: u32, f: Vec3) -> f32 {
    let (a, b) = match (h >> 9) % 12 / 4 {
        0 => (f.x, f.y),
        1 => (f.x, f.z),
        _ => (f.y, f.z),
    };
    let s = h >> 9;
    (if s & 1 == 0 { a } else { -a }) + if s & 2 == 0 { b } else { -b }
}
/// Weiche Hügel, etwa −1 bis 1. Der Ort in Wellenlängen
pub fn flat(p: DVec2, seed: u32) -> f32 {
    let c = p.floor();
    let (x, z) = (c.x as i32, c.y as i32);
    let f = (p - c).as_vec2();
    let at = |i: i32, j: i32| {
        let h = hash(IVec3::new(x.wrapping_add(i), 0, z.wrapping_add(j)), seed);
        slope(h, f - Vec2::new(i as f32, j as f32))
    };
    let (u, v) = (ease(f.x), ease(f.y));
    mix(mix(at(0, 0), at(1, 0), u), mix(at(0, 1), at(1, 1), u), v) * 1.6
}
/// Dasselbe im Raum
pub fn solid(p: DVec3, seed: u32) -> f32 {
    let c = p.floor();
    let n = c.as_ivec3();
    let f = (p - c).as_vec3();
    let at = |i: i32, j: i32, k: i32| {
        let o = IVec3::new(i, j, k);
        edge(hash(n.wrapping_add(o), seed), f - o.as_vec3())
    };
    let (u, v, w) = (ease(f.x), ease(f.y), ease(f.z));
    let low = mix(mix(at(0, 0, 0), at(1, 0, 0), u), mix(at(0, 1, 0), at(1, 1, 0), u), v);
    let high = mix(mix(at(0, 0, 1), at(1, 0, 1), u), mix(at(0, 1, 1), at(1, 1, 1), u), v);
    mix(low, high, w)
}
/// Mehrere Lagen, jede halb so groß und halb so hoch, −1 bis 1
pub fn layers(mut p: DVec2, seed: u32, n: u32) -> f32 {
    let (mut sum, mut all, mut a) = (0.0, 0.0, 1.0);
    for k in 0..n {
        sum += flat(p, seed.wrapping_add(k * 131)) * a;
        all += a;
        p = p * 2.0 + 17.3;
        a *= 0.5;
    }
    (sum / all).clamp(-1.0, 1.0)
}
/// Schroffe Grate, 0 bis 1
pub fn ridges(mut p: DVec2, seed: u32, n: u32) -> f32 {
    let (mut sum, mut all, mut a, mut last) = (0.0, 0.0, 1.0, 1.0);
    for k in 0..n {
        let r = 1.0 - flat(p, seed.wrapping_add(k * 173)).abs().min(1.0);
        let r = r * r * last;
        sum += r * a;
        all += a;
        last = r;
        p = p * 2.0 + 31.7;
        a *= 0.5;
    }
    sum / all
}
