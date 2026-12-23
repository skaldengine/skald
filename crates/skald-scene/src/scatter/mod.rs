//! `[[scatter]]`: viele Kopien zufällig, aber immer gleich verteilen, auf dem Boden, an Strecken oder auf Dingen.
mod area;
use super::{Rng, Surface, random::noise};
use crate::Height;
use area::Areas;
use glam::{EulerRot, Quat, Vec2, Vec3, Vec3Swizzles};
use serde::{Deserialize, Serialize};
use skald_drive::track::Road;
use std::{collections::HashMap, f32::consts::TAU};

/// Viele Kopien zufällig, aber immer gleich verteilen: Gras, Steine, Bäume.
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct ScatterDesc {
    pub models: Vec<String>,
    pub count: u32,
    pub seed: u64,
    pub center: Vec2,
    /// Namen, Tags oder Modelle: wächst auf deren Oberfläche statt auf dem Boden. `radius` gilt dann nur,
    /// wenn `center` gesetzt ist
    pub on: Vec<String>,
    /// Entlang dieser Strecke verteilen, `radius` ist dann der Abstand zu ihr
    pub along: Vec<Vec2>,
    /// Nur in diesen Umrissen. Ohne `on`, `along`, `road` und `verge` füllen sie sich gleichmäßig
    pub areas: Vec<Vec<Vec2>>,
    /// In `areas` in Reihen mit diesem Abstand, sie laufen entlang der längsten Kante. 0 = verstreut
    pub row: f32,
    /// In `areas` nur so weit vom Rand entfernt. 0 = überall
    pub margin: f32,
    /// Neben der Rennstrecke der Szene verteilen: kleinster und größter Abstand vom Rand ihres Banketts
    pub road: [f32; 2],
    /// Auf ihrem Bankett verteilen: kleinster und größter Abstand vom Asphalt
    pub verge: [f32; 2],
    /// Ring: innerer und äußerer Radius
    pub radius: [f32; 2],
    pub scale: [f32; 2],
    /// Tief einsinken, in Metern je Größe
    pub sink: f32,
    /// 0 = senkrecht, 1 = an den Hang angelehnt
    pub align: f32,
    /// Zufällige Neigung in Grad
    pub tilt: f32,
    /// Freizuhalten: [x, z, Radius]
    pub avoid: Vec<[f32; 3]>,
    /// Freizuhaltende Strecke: Punkte und Breite
    pub path: Vec<Vec2>,
    /// Mehrere freizuhaltende Strecken
    pub paths: Vec<Vec<Vec2>>,
    /// Nur wo der Boden zwischen diesen Höhen liegt
    pub height: [f32; 2],
    pub path_width: f32,
    /// Mindestabstand zueinander
    pub spacing: f32,
    /// Klumpen bilden: 0 = gleichmäßig, 1 = nur in Gruppen
    pub clump: f32,
    pub max_slope: f32,
    pub snow: f32,
    pub wind: bool,
    /// Kugel- oder Zylinder-Radius für Kollisionen je Größe 1, 0 = keine
    pub collide: f32,
    pub rt: bool,
    /// Bis zu dieser Entfernung in Metern lichtet sich der Bestand nach und nach, dahinter ist nichts mehr.
    /// 0 = überall
    pub far: f32,
}
impl Default for ScatterDesc {
    fn default() -> Self {
        Self {
            models: vec![],
            count: 0,
            seed: 1,
            center: Vec2::ZERO,
            on: vec![],
            along: vec![],
            areas: vec![],
            row: 0.0,
            margin: 0.0,
            road: [0.0; 2],
            verge: [0.0; 2],
            radius: [0.0, 10.0],
            scale: [0.8, 1.2],
            sink: 0.0,
            align: 0.5,
            tilt: 5.0,
            avoid: vec![],
            path: vec![],
            paths: vec![],
            height: [-1e9, 1e9],
            path_width: 0.0,
            spacing: 0.0,
            clump: 0.0,
            max_slope: 90.0,
            snow: -1.0,
            wind: false,
            collide: 0.0,
            rt: true,
            far: 0.0,
        }
    }
}

/// Eine Kopie: welches Modell und wo
pub struct Placed {
    pub model: usize,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: f32,
    pub variation: f32,
}
/// Vorgeschlagener Platz, auf Dingen mit Höhe und Normale
struct Spot {
    p: Vec2,
    on: Option<(f32, Vec3)>,
}
/// Eine Ziehung aus dem Zufall
enum Draw {
    Spot(Spot),
    /// Liegt außerhalb, neu würfeln
    Miss,
    /// Es gibt keine Fläche zum Bewachsen
    Never,
}
/// Die Strecke aus `along` mit ihrer aufsummierten Länge
struct Band<'a> {
    line: &'a [Vec2],
    run: Vec<f32>,
}
/// Nachbarn über ein Raster finden, sonst dauern tausende Halme ewig
struct Grid {
    size: f32,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

impl ScatterDesc {
    /// `on` sind die Flächen zu `ScatterDesc::on`. Auf der Rennstrecke `road` wächst nie etwas
    pub fn place(&self, h: Option<&Height>, on: Option<&Surface>, road: Option<&Road>) -> Vec<Placed> {
        let mut r = Rng(self.seed.wrapping_mul(0x5851F42D4C957F2D));
        let mut out: Vec<Placed> = vec![];
        if self.models.is_empty() {
            return out;
        }
        let band = Band::new(&self.along);
        let areas = Areas::new(&self.areas, self.row, self.margin);
        let mut grid = Grid::new(self.spacing * self.scale[0].max(self.scale[1]));
        // Wer anders verteilt, muss trotzdem in den Umrissen liegen
        let other = on.is_some() || self.verge[1] > 0.0 || self.road[1] > 0.0 || self.along.len() > 1;
        let other = other && !self.areas.is_empty();
        let mut tries = 0;
        while (out.len() as u32) < self.count && tries < self.count * 30 {
            tries += 1;
            let spot = match self.draw(&mut r, on, (&band, &areas), road) {
                Draw::Spot(s) => s,
                Draw::Miss => continue,
                Draw::Never => break,
            };
            // Immer gleich viele Zahlen ziehen, damit ein verworfener Platz die folgenden nicht verschiebt
            let dice: [f32; 6] = std::array::from_fn(|_| r.f());
            let scale = self.scale[0] + (self.scale[1] - self.scale[0]) * dice[1] * dice[1];
            let verge = self.verge[1] > 0.0;
            if other && !areas.holds(spot.p) {
                continue;
            }
            if !verge && road.is_some_and(|r| r.outside(spot.p.x, spot.p.y) < self.road[0].max(0.2)) {
                continue;
            }
            if self.kept_free(spot.p) || (self.spacing > 0.0 && grid.crowded(&out, spot.p, scale, self.spacing)) {
                continue;
            }
            let Some((y, n)) = self.stand(h, &spot) else { continue };
            if self.spacing > 0.0 {
                grid.add(spot.p, out.len() as u32);
            }
            out.push(self.settle(Vec3::new(spot.p.x, y, spot.p.y), n, scale, dice));
        }
        out
    }
    /// Platz vorschlagen: im Ring, auf einer Oberfläche oder in einem Band um die Strecke
    fn draw(&self, r: &mut Rng, on: Option<&Surface>, (band, areas): (&Band, &Areas), road: Option<&Road>) -> Draw {
        let ring = self.radius[0]..=self.radius[1];
        let (a, u) = (r.f() * TAU, r.f());
        if let Some(s) = on {
            let Some((q, n)) = s.pick(r) else { return Draw::Never };
            if self.center != Vec2::ZERO && !ring.contains(&q.xz().distance(self.center)) {
                return Draw::Miss;
            }
            return Draw::Spot(Spot { p: q.xz(), on: Some((q.y, n)) });
        }
        if self.verge[1] > 0.0 {
            let Some(road) = road else { return Draw::Never };
            let at = road.bank(a / TAU, u * 2.0 - 1.0, self.verge);
            return at.map_or(Draw::Miss, |(p, on)| Draw::Spot(Spot { p, on }));
        }
        if self.road[1] > 0.0 {
            let Some(road) = road else { return Draw::Never };
            // Außen in Kurven ist mehr Platz als innen, das gleicht sich aus
            let p = road.verge(a / TAU, u * 2.0 - 1.0, self.road[1]);
            return if road.outside(p.x, p.y) <= self.road[1] { Draw::Spot(Spot { p, on: None }) } else { Draw::Miss };
        }
        if self.along.len() > 1 {
            let p = band.pick(r, self.radius[1]);
            return if ring.contains(&to_line(&self.along, p)) { Draw::Spot(Spot { p, on: None }) } else { Draw::Miss };
        }
        if !self.areas.is_empty() {
            return areas.pick(r).map_or(Draw::Miss, |p| Draw::Spot(Spot { p, on: None }));
        }
        let rad = (self.radius[0].powi(2) * (1.0 - u) + self.radius[1].powi(2) * u).sqrt();
        Draw::Spot(Spot { p: self.center + Vec2::new(a.cos(), a.sin()) * rad, on: None })
    }
    /// Freigehaltene Kreise und Wege, Lücken zwischen Klumpen
    fn kept_free(&self, p: Vec2) -> bool {
        self.avoid.iter().any(|c| p.distance(Vec2::new(c[0], c[1])) < c[2])
            || self.paths.iter().chain([&self.path]).any(|l| to_line(l, p) < self.path_width)
            || (self.clump > 0.0 && noise(p.x * 0.45, p.y * 0.45, self.seed) < self.clump * 0.62)
    }
    /// Höhe und Normale, wenn hier etwas stehen darf
    fn stand(&self, h: Option<&Height>, spot: &Spot) -> Option<(f32, Vec3)> {
        let p = spot.p;
        let ground = h.map_or((0.0, Vec3::Y), |h| (h.at(p.x, p.y), h.normal(p.x, p.y)));
        let (y, n) = spot.on.unwrap_or(ground);
        // Unter dem Gelände liegt nichts. Jenseits seines Randes gibt es keins
        if spot.on.is_some() && h.is_some_and(|h| h.covers(p.x, p.y)) && y < ground.0 {
            return None;
        }
        let flat = n.y >= self.max_slope.to_radians().cos();
        (flat && (self.height[0]..=self.height[1]).contains(&y)).then_some((y, n))
    }
    /// Modell, Drehung und Neigung auswürfeln und in den Boden setzen
    fn settle(&self, p: Vec3, n: Vec3, scale: f32, [pick, _, yaw, tx, tz, variation]: [f32; 6]) -> Placed {
        let lean = Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(n, self.align).normalize());
        let t = self.tilt.to_radians();
        let turn = Quat::from_euler(EulerRot::YXZ, yaw * TAU, (tx - 0.5) * 2.0 * t, (tz - 0.5) * 2.0 * t);
        Placed {
            model: ((pick * self.models.len() as f32) as usize).min(self.models.len() - 1),
            pos: Vec3::new(p.x, p.y - self.sink * scale, p.z),
            rot: lean * turn,
            scale,
            variation,
        }
    }
}
impl<'a> Band<'a> {
    fn new(line: &'a [Vec2]) -> Self {
        let mut run = vec![0.0];
        for w in line.windows(2) {
            run.push(run[run.len() - 1] + w[0].distance(w[1]));
        }
        Self { line, run }
    }
    /// Gleichmäßig in einem Band um die Strecke: Punkt würfeln, zu nahe oder zu ferne verwirft der Aufrufer
    fn pick(&self, r: &mut Rng, wide: f32) -> Vec2 {
        let run = &self.run;
        let x = r.f() * run[run.len() - 1];
        let k = run.partition_point(|l| *l < x).clamp(1, self.line.len() - 1);
        let (a, b) = (self.line[k - 1], self.line[k]);
        let side = (b - a).normalize_or(Vec2::X).perp();
        a.lerp(b, (x - run[k - 1]) / (run[k] - run[k - 1]).max(1e-6)) + side * (r.f() * 2.0 - 1.0) * wide
    }
}
impl Grid {
    fn new(size: f32) -> Self {
        Self { size: size.max(0.01), cells: HashMap::new() }
    }
    fn cell(&self, p: Vec2) -> (i32, i32) {
        ((p.x / self.size).floor() as i32, (p.y / self.size).floor() as i32)
    }
    fn add(&mut self, p: Vec2, nr: u32) {
        self.cells.entry(self.cell(p)).or_default().push(nr);
    }
    /// Steht schon etwas zu nah?
    fn crowded(&self, all: &[Placed], p: Vec2, scale: f32, spacing: f32) -> bool {
        let g = self.cell(p);
        let close = |q: &u32| {
            let q = &all[*q as usize];
            q.pos.xz().distance(p) < spacing * 0.5 * (scale + q.scale)
        };
        let near = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (g.0 + i, g.1 + j)));
        near.filter_map(|c| self.cells.get(&c)).any(|c| c.iter().any(close))
    }
}
/// Abstand eines Punkts zu einer Strecke aus mehreren Stücken
fn to_line(line: &[Vec2], p: Vec2) -> f32 {
    line.windows(2)
        .map(|w| {
            let (ab, ap) = (w[1] - w[0], p - w[0]);
            (ap - ab * (ap.dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0)).length()
        })
        .fold(f32::MAX, f32::min)
}
