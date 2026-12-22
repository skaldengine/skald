//! Szenen als Text. Alles, was in der Welt steht, lässt sich in einer `.toml` lesen und ändern.
use crate::assets::{Assets, Height};
use anyhow::{Result, ensure};
use glam::{EulerRot, Mat4, Quat, Vec2, Vec3, Vec3Swizzles};
use serde::{Deserialize, Serialize};
use skald_render::{Env, WaterDesc};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct SceneDesc {
    pub env: Env,
    pub camera: CamDesc,
    pub entity: Vec<EntityDesc>,
    pub scatter: Vec<ScatterDesc>,
    pub light: Vec<LightDesc>,
    pub fire: Option<FireDesc>,
    pub water: Vec<WaterDesc>,
    pub mist: Vec<MistDesc>,
    /// Luau-Datei, die diese Szene steuert
    pub script: Option<String>,
    /// Eigene Höhenkarte statt der aus game.toml
    pub height: Option<String>,
    /// Modelle, Figuren und Materialien, die nur das Skript dieser Szene benutzt. Zählt bei `load = "scene"`
    pub preload: Vec<String>,
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct CamDesc {
    pub pos: Vec3,
    pub target: Vec3,
    pub fov: f32,
    pub focus: f32,
    pub aperture: f32,
}
impl Default for CamDesc {
    fn default() -> Self {
        Self { pos: Vec3::new(0.0, 2.0, 6.0), target: Vec3::Y, fov: 50.0, focus: 0.0, aperture: 0.0 }
    }
}

/// Größe: eine Zahl oder drei.
#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(untagged)]
pub enum Scale {
    One(f32),
    Each([f32; 3]),
}
impl Scale {
    pub fn vec(self) -> Vec3 {
        match self {
            Scale::One(s) => Vec3::splat(s),
            Scale::Each(s) => s.into(),
        }
    }
}

/// Festkörper: "box" (halbe Kanten), "capsule"/"cylinder" (Radius, halbe Höhe), "sphere" (Radius), "mesh" (die Dreiecke des Modells), "none"
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ColliderDesc {
    pub shape: String,
    #[serde(default)]
    pub size: Vec<f32>,
    #[serde(default)]
    pub offset: Vec3,
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct EntityDesc {
    pub name: String,
    pub model: String,
    /// Figur aus `characters/<name>.toml`
    pub character: Option<String>,
    pub pos: Vec3,
    /// Drehung in Grad: um y (Blickrichtung), x (nicken), z (rollen)
    pub rot: [f32; 3],
    pub scale: Scale,
    /// true: pos.y zählt ab dem Boden
    pub ground: bool,
    /// Automatische Schneeauflage, -1 = Wert der Szene
    pub snow: f32,
    pub glow: f32,
    pub tint: [f32; 4],
    /// Andere Materialien nur für dieses Ding: `{ w_tunic = "tuch_rot" }`
    pub paint: BTreeMap<String, String>,
    pub visible: bool,
    pub wind: bool,
    /// Wirft Schatten und erscheint in Spiegelungen. Für kleinen Kram abschalten
    pub rt: bool,
    /// Ab dieser Entfernung in Metern unsichtbar, 0 = nie
    pub far: f32,
    pub collider: Option<ColliderDesc>,
    /// Bewegliche Masse in kg, 0 = fest
    pub mass: f32,
    pub tags: Vec<String>,
    pub light: Option<LightDesc>,
    /// Feuer, das am Ding hängt, pos relativ zu ihm
    pub fire: Option<FireDesc>,
}
impl Default for EntityDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            model: String::new(),
            character: None,
            pos: Vec3::ZERO,
            rot: [0.0; 3],
            scale: Scale::One(1.0),
            ground: false,
            snow: -1.0,
            glow: 0.0,
            tint: [1.0, 1.0, 1.0, 0.0],
            paint: BTreeMap::new(),
            visible: true,
            wind: false,
            rt: true,
            far: 0.0,
            collider: None,
            mass: 0.0,
            tags: vec![],
            light: None,
            fire: None,
        }
    }
}
impl EntityDesc {
    pub fn quat(&self) -> Quat {
        quat_deg(self.rot)
    }
}
pub fn quat_deg(r: [f32; 3]) -> Quat {
    Quat::from_euler(EulerRot::YXZ, r[0].to_radians(), r[1].to_radians(), r[2].to_radians())
}

/// Viele Kopien zufällig, aber immer gleich verteilen: Gras, Steine, Bäume.
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct ScatterDesc {
    pub models: Vec<String>,
    pub count: u32,
    pub seed: u64,
    pub center: Vec2,
    /// Namen, Tags oder Modelle: wächst auf deren Oberfläche statt auf dem Boden. `radius` gilt dann nur, wenn `center` gesetzt ist
    pub on: Vec<String>,
    /// Entlang dieser Strecke verteilen, `radius` ist dann der Abstand zu ihr
    pub along: Vec<Vec2>,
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
    /// Bis zu dieser Entfernung in Metern lichtet sich der Bestand nach und nach, dahinter ist nichts mehr. 0 = überall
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

#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LightDesc {
    pub pos: Vec3,
    pub color: [f32; 3],
    pub power: f32,
    /// Größe der Lichtquelle in Metern: größer = weichere Schatten
    pub radius: f32,
    pub range: f32,
    pub flicker: f32,
}
impl Default for LightDesc {
    fn default() -> Self {
        Self { pos: Vec3::Y, color: [1.0, 0.45, 0.14], power: 10.0, radius: 0.15, range: 18.0, flicker: 0.0 }
    }
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct FireDesc {
    pub pos: Vec3,
    pub scale: f32,
    /// Leuchtkraft, 0 = aus
    pub power: f32,
    /// [1,1,1] = echte Flammenfarbe, sonst Geisterfeuer in dieser Farbe
    pub tint: [f32; 3],
}
impl Default for FireDesc {
    fn default() -> Self {
        Self { pos: Vec3::ZERO, scale: 1.0, power: 14.0, tint: [1.0; 3] }
    }
}

/// Dunstschwaden in einem Ellipsoid, z. B. Gischt unter einem Wasserfall
#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct MistDesc {
    pub pos: Vec3,
    /// Halbe Ausdehnung in x, y, z
    pub size: Vec3,
    /// Dichte in der Mitte, 0.1 = Schleier, 1 = dichte Wolke
    pub density: f32,
    /// So schnell steigen die Schwaden, m/s
    pub rise: f32,
}
impl Default for MistDesc {
    fn default() -> Self {
        Self { pos: Vec3::ZERO, size: Vec3::splat(5.0), density: 0.15, rise: 0.2 }
    }
}

/// Kleiner, überall gleicher Zufallsgenerator.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    pub fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}
fn cell(x: f32, z: f32, seed: u64) -> f32 {
    let h = |i: i32, j: i32| Rng((i as u32 as u64) << 32 | (j as u32 as u64) ^ seed.wrapping_mul(977)).f();
    let (i, j) = (x.floor(), z.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (a, b) = (s(x - i), s(z - j));
    let (i, j) = (i as i32, j as i32);
    (h(i, j) * (1.0 - a) + h(i + 1, j) * a) * (1.0 - b) + (h(i, j + 1) * (1.0 - a) + h(i + 1, j + 1) * a) * b
}

pub struct Placed {
    pub model: usize,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: f32,
    pub variation: f32,
}
/// Flächen von Modellen in der Welt, auf denen etwas stehen kann
#[derive(Default)]
pub struct Surface {
    tris: Vec<[Vec3; 3]>,
    /// Aufsummierte Fläche bis einschließlich dieses Dreiecks
    area: Vec<f32>,
}
impl Surface {
    pub fn add(&mut self, tris: &[[Vec3; 3]], m: Mat4, max_slope: f32) {
        let min = max_slope.to_radians().cos();
        for t in tris {
            let t = t.map(|p| m.transform_point3(p));
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            let a = n.length();
            if a > 1e-9 && n.y / a >= min {
                self.area.push(self.area.last().unwrap_or(&0.0) + a * 0.5);
                self.tris.push(t);
            }
        }
    }
    fn pick(&self, r: &mut Rng) -> Option<(Vec3, Vec3)> {
        let x = r.f() * self.area.last()?;
        let t = self.tris[self.area.partition_point(|a| *a < x).min(self.tris.len() - 1)];
        let (u, v) = (r.f().sqrt(), r.f());
        Some((
            t[0] * (1.0 - u) + t[1] * (u * (1.0 - v)) + t[2] * (u * v),
            (t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y),
        ))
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

impl ScatterDesc {
    /// `on` sind die Flächen zu `ScatterDesc::on`
    pub fn place(&self, h: Option<&Height>, on: Option<&Surface>) -> Vec<Placed> {
        let mut r = Rng(self.seed.wrapping_mul(0x5851F42D4C957F2D));
        let mut out: Vec<Placed> = vec![];
        if self.models.is_empty() {
            return out;
        }
        let mut tries = 0;
        let mut run = vec![0.0];
        for w in self.along.windows(2) {
            run.push(run[run.len() - 1] + w[0].distance(w[1]));
        }
        // Nachbarn über ein Raster finden, sonst dauern tausende Halme ewig
        let near = (self.spacing * self.scale[0].max(self.scale[1])).max(0.01);
        let grid = |p: Vec2| ((p.x / near).floor() as i32, (p.y / near).floor() as i32);
        let mut cells: std::collections::HashMap<(i32, i32), Vec<u32>> = Default::default();
        while (out.len() as u32) < self.count && tries < self.count * 30 {
            tries += 1;
            let (a, u) = (r.f() * std::f32::consts::TAU, r.f());
            let rad = (self.radius[0].powi(2) * (1.0 - u) + self.radius[1].powi(2) * u).sqrt();
            let mut p = self.center + Vec2::new(a.cos(), a.sin()) * rad;
            let mut spot = None;
            if let Some(s) = on {
                let Some((q, n)) = s.pick(&mut r) else { break };
                if self.center != Vec2::ZERO
                    && !(self.radius[0]..=self.radius[1]).contains(&q.xz().distance(self.center))
                {
                    continue;
                }
                (p, spot) = (q.xz(), Some((q.y, n)));
            } else if self.along.len() > 1 {
                // Gleichmäßig in einem Band um die Strecke: Punkt würfeln, zu nahe oder zu ferne verwerfen
                let x = r.f() * run[run.len() - 1];
                let k = run.partition_point(|l| *l < x).clamp(1, self.along.len() - 1);
                let (a, b) = (self.along[k - 1], self.along[k]);
                let side = (b - a).normalize_or(Vec2::X).perp();
                p = a.lerp(b, (x - run[k - 1]) / (run[k] - run[k - 1]).max(1e-6))
                    + side * (r.f() * 2.0 - 1.0) * self.radius[1];
                if !(self.radius[0]..=self.radius[1]).contains(&to_line(&self.along, p)) {
                    continue;
                }
            }
            let (pick, sc, yaw, tx, tz, var) = (r.f(), r.f(), r.f(), r.f(), r.f(), r.f());
            if self.avoid.iter().any(|c| p.distance(Vec2::new(c[0], c[1])) < c[2]) {
                continue;
            }
            if self.paths.iter().chain([&self.path]).any(|l| to_line(l, p) < self.path_width) {
                continue;
            }
            if self.clump > 0.0 && cell(p.x * 0.45, p.y * 0.45, self.seed) < self.clump * 0.62 {
                continue;
            }
            let scale = self.scale[0] + (self.scale[1] - self.scale[0]) * sc * sc;
            let g = grid(p);
            if self.spacing > 0.0
                && (-1..=1).any(|i| {
                    (-1..=1).any(|j| {
                        cells.get(&(g.0 + i, g.1 + j)).is_some_and(|c| {
                            c.iter().any(|q| {
                                out[*q as usize].pos.xz().distance(p)
                                    < self.spacing * 0.5 * (scale + out[*q as usize].scale)
                            })
                        })
                    })
                })
            {
                continue;
            }
            let ground = h.map_or((0.0, Vec3::Y), |h| (h.at(p.x, p.y), h.normal(p.x, p.y)));
            let (y, n) = spot.unwrap_or(ground);
            // Unter dem Gelände liegt nichts. Jenseits seines Randes gibt es keins
            if spot.is_some() && h.is_some_and(|h| h.covers(p.x, p.y)) && y < ground.0 {
                continue;
            }
            if n.y < self.max_slope.to_radians().cos() || y < self.height[0] || y > self.height[1] {
                continue;
            }
            let lean = Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(n, self.align).normalize());
            let t = self.tilt.to_radians();
            let rot = lean
                * Quat::from_euler(
                    EulerRot::YXZ,
                    yaw * std::f32::consts::TAU,
                    (tx - 0.5) * 2.0 * t,
                    (tz - 0.5) * 2.0 * t,
                );
            if self.spacing > 0.0 {
                cells.entry(g).or_default().push(out.len() as u32);
            }
            out.push(Placed {
                model: ((pick * self.models.len() as f32) as usize).min(self.models.len() - 1),
                pos: Vec3::new(p.x, y - self.sink * scale, p.y),
                rot,
                scale,
                variation: var,
            });
        }
        out
    }
}

impl SceneDesc {
    pub fn load(a: &Assets, name: &str) -> Result<Self> {
        let s: Self = a.toml(&format!("scenes/{name}.toml"))?;
        let mut seen = std::collections::BTreeSet::new();
        for (i, w) in s.water.iter().enumerate() {
            ensure!(
                w.path.len() >= 2 || (w.path.is_empty() && w.size[0] > 0.0 && w.size[1] > 0.0),
                "scenes/{name}.toml: [[water]] no. {} needs either a path with at least two points [x, y, z, width] or a size",
                i + 1
            );
        }
        for (i, e) in s.entity.iter().enumerate() {
            ensure!(
                !e.model.is_empty()
                    || e.character.is_some()
                    || e.collider.is_some()
                    || e.light.is_some()
                    || e.fire.is_some(),
                "scenes/{name}.toml: [[entity]] no. {} ('{}') needs model, character, light, fire or collider",
                i + 1,
                e.name
            );
            ensure!(
                e.name.is_empty() || seen.insert(&e.name),
                "scenes/{name}.toml: the name '{}' is used twice",
                e.name
            );
        }
        Ok(s)
    }
    pub fn models(&self) -> impl Iterator<Item = &String> {
        self.entity
            .iter()
            .map(|e| &e.model)
            .filter(|m| !m.is_empty())
            .chain(self.scatter.iter().flat_map(|s| &s.models))
    }
}

/// Zwischenszene aus `cutscenes/*.toml`. Abgespielt wird sie in `skald/story`, hier wird sie geprüft.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutDesc {
    /// Schwarze Balken oben und unten, Vorgabe ja
    pub bars: Option<bool>,
    /// Bahnen für Wesen, die neben der Kamera durchs Bild ziehen: name = [[sekunde, x, y, z], …]. Skripte lesen sie mit data().
    #[serde(default)]
    pub path: std::collections::BTreeMap<String, Vec<[f32; 4]>>,
    pub shot: Vec<ShotDesc>,
}
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Point {
    /// "name" oder "name:knochen"
    Thing(String),
    At([f32; 3]),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShotDesc {
    /// Ohne Angabe bei Flügen: Zeit des letzten Punkts
    pub time: Option<f32>,
    pub from: Option<[f32; 3]>,
    pub to: Option<[f32; 3]>,
    pub look: Option<Point>,
    /// Flug durch viele Punkte statt from/to/look
    #[serde(default)]
    pub key: Vec<FlyKey>,
    pub look_off: Option<[f32; 3]>,
    pub look_to: Option<Point>,
    pub look_to_off: Option<[f32; 3]>,
    pub fov: Option<f32>,
    pub fov_to: Option<f32>,
    pub roll: Option<f32>,
    pub aperture: Option<f32>,
    pub focus: Option<Point>,
    pub cut: Option<bool>,
    pub linear: Option<bool>,
    pub clear: Option<bool>,
    pub fade_in: Option<f32>,
    pub fade_out: Option<f32>,
    pub event: Option<String>,
    #[serde(default)]
    pub anim: Vec<CutAnim>,
    #[serde(default)]
    pub sound: Vec<CutSound>,
    #[serde(default)]
    pub line: Vec<CutLine>,
}
/// Punkt eines Kameraflugs. Nur `t` ist Pflicht (und mindestens zwei Punkte mit `pos`), alles andere läuft weich zwischen den Punkten, die es nennen.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlyKey {
    pub t: f32,
    pub pos: Option<[f32; 3]>,
    pub look: Option<[f32; 3]>,
    pub fov: Option<f32>,
    pub roll: Option<f32>,
    pub aperture: Option<f32>,
    pub focus: Option<f32>,
    pub event: Option<String>,
    /// Stimmung ab hier, z. B. `{ fog = 0.01 }`
    #[serde(default)]
    pub env: BTreeMap<String, toml::Value>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutAnim {
    pub who: String,
    pub clip: Option<String>,
    pub look: Option<String>,
    pub fade: Option<f32>,
    pub hold: Option<bool>,
    pub speed: Option<f32>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutSound {
    pub name: String,
    pub t: Option<f32>,
    pub vol: Option<f32>,
    pub pitch: Option<f32>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutLine {
    pub who: Option<String>,
    pub text: String,
    pub t: Option<f32>,
    pub secs: Option<f32>,
    pub voice: Option<String>,
}
