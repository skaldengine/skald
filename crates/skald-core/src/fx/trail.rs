//! `fx:trail`: leuchtende Spur hinter einer Klinge.
use super::ribbon::{Glow, Kind, Quad, Ribbon, hue};
use glam::Vec3;
use serde::Deserialize;
use skald_render::Shade;

/// Leuchtende Spur hinter einer Klinge
#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct TrailDesc {
    #[serde(deserialize_with = "super::hue::rgba")]
    pub color: [f32; 4],
    pub life: f32,
    /// Ab welchem Teil der Klinge, 0 = am Heft
    pub from: f32,
    /// Shader des Spiels statt des Aussehens der Engine, und seine Werte
    pub shader: String,
    pub values: Shade,
}
impl Default for TrailDesc {
    fn default() -> Self {
        Self { color: [1.0; 4], life: 0.25, from: 0.3, shader: String::new(), values: Shade::new() }
    }
}
/// Lage der Klinge in einem Bild
#[derive(Clone, Copy)]
struct Edge {
    hilt: Vec3,
    tip: Vec3,
    age: f32,
    /// Tempo der Spitze, m/s
    speed: f32,
}
pub(super) struct Trail {
    pub id: u32,
    pub who: u32,
    d: TrailDesc,
    /// Das neueste zuletzt
    at: Vec<Edge>,
    pub on: bool,
    /// Zurückgelegter Weg, damit das Muster an der Luft haftet
    way: f32,
    /// Werte aus `fx:shade`
    values: Shade,
}
impl Trail {
    pub fn new(id: u32, who: u32, mut d: TrailDesc) -> Self {
        d.life = d.life.max(0.01);
        Self { id, who, values: d.values.clone(), d, at: vec![], on: true, way: 0.0 }
    }
    pub fn shader(&self) -> &String {
        &self.d.shader
    }
    /// Leer = zurück zu den Werten vom Anfang
    pub fn shade(&mut self, new: &Shade) {
        if new.is_empty() {
            self.values.clone_from(&self.d.values);
        }
        self.values.extend(new.clone());
    }
    pub fn sweep(&mut self, blade: Option<(Vec3, Vec3)>) {
        match blade {
            Some((a, b)) => self.at.push(Edge { hilt: a.lerp(b, self.d.from), tip: b, age: 0.0, speed: 0.0 }),
            None => self.on = false,
        }
    }
    /// Luft, die die Klinge vor sich herschiebt: Ort, Reichweite, Tempo
    pub fn stir(&self) -> Option<(Vec3, f32, Vec3)> {
        let [.., a, b] = &self.at[..] else { return None };
        let way = b.hilt.lerp(b.tip, 0.6) - a.hilt.lerp(a.tip, 0.6);
        self.on
            .then(|| (b.hilt.lerp(b.tip, 0.6), b.hilt.distance(b.tip) * 0.6, way.normalize_or_zero() * b.speed * 0.6))
    }
    /// Altern lassen. `false`, wenn nichts mehr zu sehen ist
    pub fn step(&mut self, dt: f32) -> bool {
        if let [.., a, b] = &mut self.at[..]
            && b.age == 0.0
        {
            b.speed = a.tip.distance(b.tip) / dt.max(1e-4);
        }
        for a in &mut self.at {
            a.age += dt;
        }
        while self.at.len() > 1 && self.at[1].age > self.d.life {
            self.way += self.at[0].tip.distance(self.at[1].tip);
            self.at.remove(0);
        }
        self.on || self.at.last().is_some_and(|a| a.age < self.d.life)
    }
    pub fn light(&self) -> Option<Glow> {
        let e = self.at.last().filter(|e| e.speed > 4.0)?;
        let (c, p) = hue(self.d.color);
        Some((e.hilt.lerp(e.tip, 0.7), c, p * 0.6 * (e.speed / 20.0).min(1.0), 9.0))
    }
    pub fn draw(&self, out: &mut Ribbon) {
        out.wear(&self.d.shader, &self.values);
        let n = self.at.len();
        let mut way = self.way;
        for i in 0..n.saturating_sub(1) {
            let near = [i.saturating_sub(1), i, i + 1, (i + 2).min(n - 1)].map(|k| self.at[k]);
            let step = near[1].tip.distance(near[2].tip);
            let m = ((step / 0.12).ceil() as usize).clamp(1, 12);
            for j in 0..m {
                let (a, b) = (j as f32 / m as f32, (j + 1) as f32 / m as f32);
                let (p, q) = (self.between(&near, a), self.between(&near, b));
                out.quad(
                    Kind::Trail,
                    Quad {
                        at: [p.hilt, q.hilt, q.tip, p.tip],
                        uv: [[p.age, 0.0], [q.age, 0.0], [q.age, 1.0], [p.age, 1.0]],
                        seed: [way + step * a, way + step * b],
                        color: [self.color(&p), self.color(&q)],
                    },
                );
            }
            way += step;
        }
    }
    /// Zwischen der zweiten und dritten von vier Lagen, `k` von 0 bis 1. Alter danach als Anteil der Lebenszeit
    fn between(&self, [z, a, b, c]: &[Edge; 4], k: f32) -> Edge {
        let age = (a.age + (b.age - a.age) * k) / self.d.life;
        // Heiße Luft steigt: ältere Teile der Spur heben sich
        let rise = Vec3::Y * age * age * 0.25;
        Edge {
            hilt: curve([z.hilt, a.hilt, b.hilt, c.hilt], k) + rise,
            tip: curve([z.tip, a.tip, b.tip, c.tip], k) + rise,
            age: age.min(1.0),
            speed: a.speed + (b.speed - a.speed) * k,
        }
    }
    /// Eine langsame Klinge leuchtet nicht
    fn color(&self, e: &Edge) -> [f32; 4] {
        let mut c = self.d.color;
        c[3] *= ((e.speed - 3.0) / 9.0).clamp(0.0, 1.0);
        c
    }
}
/// Weiche Kurve durch vier Punkte, zwischen dem zweiten und dritten
fn curve([p, q, r, s]: [Vec3; 4], k: f32) -> Vec3 {
    0.5 * (2.0 * q + (r - p) * k + (2.0 * p - 5.0 * q + 4.0 * r - s) * k * k + (3.0 * q - p - 3.0 * r + s) * k * k * k)
}
