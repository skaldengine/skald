//! `fx:burst` und `fx:emitter`: Teilchen, die fliegen, vom Wind getragen werden und am Boden abprallen.
use super::Fx;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_render::Particle;

pub const KINDS: [&str; 6] = ["staub", "glut", "brocken", "funke", "flamme", "gischt"];
/// Plätze in `KINDS`, die sich besonders verhalten
const DUST: u8 = 0;
const EMBER: u8 = 1;
const CHUNK: u8 = 2;
const FLAME: u8 = 4;
const SPRAY: u8 = 5;
const MAX: usize = 6000;

/// Ein Stoß Partikel oder, mit `rate`, eine dauerhafte Quelle.
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct FxDesc {
    /// "staub", "glut", "brocken", "funke", "flamme", "gischt"
    pub kind: String,
    pub pos: Vec3,
    pub count: u32,
    /// Teilchen je Sekunde (nur bei fx.emitter)
    pub rate: f32,
    /// Halbe Kanten des Startbereichs
    pub area: Vec3,
    pub vel: Vec3,
    /// Zufällige Geschwindigkeit in alle Richtungen
    pub spread: f32,
    pub size: f32,
    /// Größe am Ende im Verhältnis zum Anfang
    pub grow: f32,
    pub life: f32,
    pub gravity: f32,
    pub drag: f32,
    #[serde(deserialize_with = "super::hue::rgba")]
    pub color: [f32; 4],
    /// Wie stark der Wind mitnimmt
    pub wind: f32,
}
impl Default for FxDesc {
    fn default() -> Self {
        Self {
            kind: "staub".into(),
            pos: Vec3::ZERO,
            count: 10,
            rate: 0.0,
            area: Vec3::ZERO,
            vel: Vec3::Y,
            spread: 0.5,
            size: 0.05,
            grow: 1.0,
            life: 1.0,
            gravity: 0.0,
            drag: 1.0,
            color: [1.0; 4],
            wind: 0.0,
        }
    }
}
#[derive(Clone)]
pub(super) struct P {
    pos: Vec3,
    vel: Vec3,
    t: f32,
    life: f32,
    size: f32,
    grow: f32,
    gravity: f32,
    drag: f32,
    wind: f32,
    color: [f32; 4],
    kind: u8,
    /// Fester Körper unter dem Ursprung, etwa eine Brücke: Dort landen sie
    floor: Option<Vec3>,
}
/// So weit um den Ursprung gilt `P::floor`, Meter
const DECK: f32 = 1.5;

#[derive(Clone)]
pub struct Emitter {
    pub id: u32,
    pub desc: FxDesc,
    /// Entity, der die Quelle folgt
    pub follow: Option<u32>,
    /// Fester Körper unter der Quelle
    pub floor: Option<Vec3>,
    acc: f32,
}

impl P {
    pub fn shift(&mut self, by: Vec3) {
        self.pos += by;
    }
    /// Ein Bild weiter. `false`, wenn es vergangen ist
    pub fn step(
        &mut self,
        dt: f32,
        wind: Vec3,
        ground: &dyn Fn(f32, f32) -> f32,
        see: &dyn Fn(f32, f32) -> f32,
    ) -> bool {
        self.t += dt;
        self.vel += (Vec3::Y * -self.gravity + (wind * self.wind - self.vel) * self.drag) * dt;
        self.pos += self.vel * dt;
        if self.kind == SPRAY && self.pos.y < see(self.pos.x, self.pos.z) {
            self.t = self.life;
        }
        if self.kind != EMBER && self.kind != FLAME {
            let deck = self.floor.filter(|f| (self.pos.x - f.x).hypot(self.pos.z - f.z) < DECK);
            let g = ground(self.pos.x, self.pos.z).max(deck.map_or(f32::MIN, |f| f.y));
            if self.pos.y < g + self.size * 0.3 {
                self.pos.y = g + self.size * 0.3;
                let bounce = if self.kind == DUST { 0.0 } else { 0.28 };
                self.vel = Vec3::new(self.vel.x * 0.5, self.vel.y.abs() * bounce, self.vel.z * 0.5);
            }
        }
        self.t < self.life
    }
    /// Fester Würfel je Teilchen, 0 bis 1: Beim Ausdünnen verschwinden immer dieselben
    fn luck(&self) -> f32 {
        let b = self.life.to_bits() ^ self.size.to_bits().rotate_left(13);
        (b.wrapping_mul(0x9E37_79B1) >> 16) as f32 / 65536.0
    }
    fn view(&self) -> Particle {
        let q = self.t / self.life;
        // Weich ein- und ausblenden, Staub löst sich langsam auf
        let slow = self.kind == DUST || self.kind == FLAME;
        let a = (q * 12.0).min(1.0) * if slow { (1.0 - q).powf(1.4) } else { (1.0 - q).min(0.35) / 0.35 };
        let c = self.color;
        Particle {
            pos: self.pos.into(),
            size: self.size * (1.0 + (self.grow - 1.0) * q.sqrt()),
            color: [c[0], c[1], c[2], c[3] * a],
            vel: self.vel.into(),
            kind: self.kind as f32,
        }
    }
}

impl Fx {
    /// `floor`: Stelle auf einem festen Körper darunter, ohne ihn zählt das Gelände
    pub fn burst(&mut self, d: &FxDesc, n: u32, floor: Option<Vec3>) {
        let kind = KINDS.iter().position(|k| *k == d.kind).unwrap_or(0) as u8;
        for _ in 0..n {
            if self.p.len() >= MAX || self.muted {
                return;
            }
            let r = &mut self.rng;
            let mut b = || Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
            let (o, mut s) = (b(), b());
            while s.length_squared() > 1.0 {
                s = b();
            }
            let (l, z) = (r.range(0.6, 1.3), r.range(0.55, 1.4));
            self.p.push(P {
                pos: d.pos + o * d.area,
                vel: d.vel * r.range(0.7, 1.2) + s * d.spread,
                t: 0.0,
                life: d.life * l,
                size: d.size * z,
                grow: d.grow,
                gravity: d.gravity,
                drag: d.drag,
                wind: d.wind,
                color: d.color,
                kind,
                floor,
            });
        }
    }
    pub fn emitter(&mut self, id: u32, desc: FxDesc, follow: Option<u32>) {
        self.emitters.push(Emitter { id, desc, follow, floor: None, acc: 0.0 });
    }
    /// Dauerhafte Quellen stoßen aus, was in dieser Zeit fällig ist.
    pub(super) fn emit(&mut self, dt: f32) {
        let mut todo = vec![];
        for e in &mut self.emitters {
            e.acc += e.desc.rate * dt;
            let n = e.acc.floor();
            e.acc -= n;
            if n > 0.0 {
                todo.push((e.desc.clone(), n as u32, e.floor));
            }
        }
        for (d, n, floor) in todo {
            self.burst(&d, n, floor);
        }
    }
    pub fn count(&self) -> usize {
        self.p.len()
    }
    /// `share`: so viel von dem, was in Massen fliegt. Brocken und Flammen bleiben alle
    pub fn view(&self, share: f32) -> Vec<Particle> {
        let many = |p: &&P| share >= 1.0 || matches!(p.kind, FLAME | CHUNK) || p.luck() < share;
        self.p.iter().filter(many).map(P::view).collect()
    }
}
