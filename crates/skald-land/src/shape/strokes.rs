//! Was von Hand gemalt wurde: Höhe, Boden, Pflanzen. Ein Gitter weiß, welche Striche eine Stelle treffen.
use crate::desc::{LayerDesc, Stroke, StrokeMode};
use anyhow::Result;
use glam::Vec2;
use std::collections::HashMap;

const CELL: f32 = 32.0;

pub(crate) struct Strokes {
    all: Vec<Stroke>,
    grid: HashMap<(i32, i32), Vec<u32>>,
    pub mode: StrokeMode,
}
impl Strokes {
    pub fn new(d: &LayerDesc) -> Result<Self> {
        let all = d.strokes()?;
        let mut grid: HashMap<_, Vec<u32>> = HashMap::new();
        for (i, s) in all.iter().enumerate() {
            let c = |v: f32| (v / CELL).floor() as i32;
            for z in c(s.z - s.radius)..=c(s.z + s.radius) {
                for x in c(s.x - s.radius)..=c(s.x + s.radius) {
                    grid.entry((x, z)).or_default().push(i as u32);
                }
            }
        }
        Ok(Self { all, grid, mode: d.mode })
    }
    pub fn shapes(&self) -> bool {
        matches!(self.mode, StrokeMode::Raise | StrokeMode::Flatten | StrokeMode::Smooth)
    }
    /// Striche an dieser Stelle in ihrer Reihenfolge, mit 1 in der Mitte und 0 am Rand
    fn hits(&self, p: Vec2) -> impl Iterator<Item = (&Stroke, f32)> {
        let c = (p / CELL).floor();
        let list = self.grid.get(&(c.x as i32, c.y as i32)).map_or(&[][..], |v| v);
        list.iter().filter_map(move |i| {
            let s = &self.all[*i as usize];
            let t = 1.0 - Vec2::new(s.x, s.z).distance_squared(p) / (s.radius * s.radius);
            (t > 0.0).then_some((s, t * t))
        })
    }
    /// `calm`: mittlere Höhe der Umgebung
    pub fn apply(&self, p: Vec2, mut h: f32, calm: impl Fn() -> f32) -> f32 {
        for (s, k) in self.hits(p) {
            h = match self.mode {
                StrokeMode::Raise => h + s.amount * k,
                StrokeMode::Flatten => h + (s.level.unwrap_or(h) - h) * (s.amount * k * 1.6).clamp(0.0, 1.0),
                _ => h + (calm() - h) * (s.amount * k).clamp(0.0, 1.0),
            };
        }
        h
    }
    /// Wie deckend hier Farbe liegt, 0 bis 1
    pub fn cover(&self, p: Vec2) -> f32 {
        self.hits(p).fold(0.0, |c, (s, k)| {
            // Negativ nimmt wieder weg
            let a = (s.amount.abs() * k * 2.0).min(1.0);
            if s.amount >= 0.0 { c + (1.0 - c) * a } else { c * (1.0 - a) }
        })
    }
    /// Womit die Menge der Pflanzen malgenommen wird
    pub fn factor(&self, p: Vec2) -> f32 {
        self.hits(p).fold(1.0, |c, (s, k)| c + (s.amount.max(0.0) - c) * (k * 2.0).min(1.0))
    }
}
