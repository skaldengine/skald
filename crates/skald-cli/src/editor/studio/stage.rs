//! Die Bühne des Studios als Szene: Boden, Licht, Kamera und das eine Ding, um das es geht.
use super::air::THING;
use anyhow::Result;
use glam::Vec3;
use skald_asset::{RawMesh, Vertex, pack_normal};
use skald_core::{assets::Assets, world::World};
use skald_editor::{asset::AssetKind, preview::Want};
use std::{
    collections::{BTreeMap, BTreeSet},
    f32::consts::{PI, TAU},
    path::Path,
    sync::{Arc, Mutex},
};

pub const SCENE: &str = "editor_studio";
const BALL: &str = "editor_studio_ball";
const FLOOR: &str = "editor_studio_floor";
/// Namen der Figur und der zweiten daneben
pub const IT: &str = "it";
pub const BESIDE: &str = "beside";

/// Mitte, Halbmesser und tiefster Punkt dessen, was gezeigt wird
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub mid: Vec3,
    pub r: f32,
    pub low: f32,
}
impl Default for Size {
    fn default() -> Self {
        Self { mid: Vec3::Y, r: 1.0, low: 0.0 }
    }
}
impl Size {
    /// Alles in der Welt außer dem Boden
    pub fn of(w: &World, models: &std::collections::HashMap<String, Arc<skald_asset::MeshInfo>>) -> Self {
        let (mut min, mut max) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for e in w.entities.iter().filter(|e| e.model != FLOOR) {
            let Some(m) = models.get(&e.model) else { continue };
            let x = e.xform();
            for i in 0..8 {
                let pick = |k: usize| if i >> k & 1 == 0 { m.min[k] } else { m.max[k] };
                let p = x.transform_point3(Vec3::new(pick(0), pick(1), pick(2)));
                (min, max) = (min.min(p), max.max(p));
            }
        }
        if min.x > max.x {
            return Self::default();
        }
        Self { mid: (min + max) / 2.0, r: ((max - min).length() / 2.0).max(1e-3), low: min.y }
    }
    /// Auge und Ziel. Die Kugel um das Ding füllt gerade das Bild
    pub fn eye(&self, w: &Want) -> (Vec3, Vec3) {
        let (yaw, pitch) = (w.yaw.to_radians(), w.pitch.to_radians());
        let back = Vec3::new(-yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
        let tight = if w.asset.kind == AssetKind::Material { 0.86 } else { 0.98 };
        let dist = self.r / (FOV.to_radians() / 2.0).sin() * tight * w.zoom;
        (self.mid + back * dist, self.mid)
    }
}
pub const FOV: f32 = 28.0;
const GREY: &str = "a = { set = \"snow_packed\", size = 1.0, tint = [0.4, 0.4, 0.4] }\nsnow = 0\nwear = 0\n";

/// Texte der Bühne, sie liegen nur im Speicher
/// `thing`: Ein Effekt bekommt eine Kugel, von deren Oberfläche er kommt
pub fn texts(w: &Want, s: &Size, thing: bool) -> BTreeMap<String, Arc<str>> {
    let name = serde_json::Value::from(w.asset.name.as_str());
    let ball = if thing { format!("model = \"{BALL}\"\nscale = {THING}\n") } else { String::new() };
    let thing = match w.asset.kind {
        AssetKind::Material => format!("[[entity]]\nmodel = \"{BALL}\"\npaint = {{ {BALL} = {name} }}\n"),
        AssetKind::Prefab => format!("[[prefab]]\nprefab = {name}\n"),
        AssetKind::Character => {
            let one = |n: &str, x: f32| format!("[[entity]]\nname = \"{n}\"\ncharacter = {name}\npos = [{x}, 0, 0]\n");
            one(IT, 0.0) + &w.beside.as_ref().map(|b| one(BESIDE, b.1)).unwrap_or_default()
        }
        AssetKind::Effect => format!("[[entity]]\nname = \"it\"\neffect = {name}\n{ball}"),
        _ => format!("[[entity]]\nmodel = {name}\n"),
    };
    let (m, r) = (s.mid, s.r);
    let at = |x: f32, y: f32, z: f32| format!("[{}, {}, {}]", m.x + x * r, m.y + y * r, m.z + z * r);
    // Hauptlicht ist der Mond der Szene, dazu ein kühler Streif von hinten und ein warmer Schein von links
    let scene = format!(
        "[camera]\npos = {}\ntarget = {}\nfov = {FOV}\n\n\
         [env]\nsun_angle = 318\nsun_height = 46\nsun_color = [1.0, 0.95, 0.88]\nsun_strength = 3.2\nsun_size = 4.0\n\
         zenith = [0.36, 0.40, 0.47]\nhorizon = [0.15, 0.165, 0.19]\nsky = 1.0\nclouds = 0.0\naurora = 0.0\nmoon = false\n\
         fog = 0.0\nsnowfall = 0.0\nsnow_cover = 0.0\nwind = 0.0\nvignette = 0.25\nsaturation = 1.0\n\n\
         [[light]]\npos = {}\ncolor = [0.62, 0.78, 1.0]\npower = {}\nrange = {}\nradius = {}\n\n\
         [[light]]\npos = {}\ncolor = [1.0, 0.72, 0.42]\npower = {}\nrange = {}\nradius = {}\n\n\
         [[entity]]\nmodel = \"{FLOOR}\"\npos = [{}, {}, {}]\nscale = {}\n\n{thing}",
        at(0.0, 0.4, 4.0),
        at(0.0, 0.0, 0.0),
        at(1.7, 1.5, -2.0),
        9.0 * r * r,
        r * 9.0,
        r * 0.4,
        at(-2.4, 0.5, 1.3),
        2.2 * r * r,
        r * 9.0,
        r * 0.5,
        m.x,
        s.low - r * 0.002,
        m.z,
        r,
    );
    let dark = "a = { set = \"snow_packed\", size = 0.7, tint = [0.045, 0.05, 0.058], rough = 1.1, bump = 0.12 }\n\
                snow = 0\nwear = 0\n";
    let own = format!("[{FLOOR}]\n{dark}\n[{BALL}]\n{GREY}");
    [
        (format!("scenes/{SCENE}.toml"), scene.into()),
        (format!("scripts/{SCENE}.luau"), "".into()),
        (format!("materials/{SCENE}.toml"), own.into()),
    ]
    .into()
}
pub type Lent = Arc<Mutex<BTreeSet<String>>>;
/// Modelle anderer Spiele bringen Materialien mit, die es hier nicht gibt: Grau statt gar nichts
pub fn lend(a: &mut Assets, lent: &Lent) -> Result<()> {
    let have: BTreeSet<String> = a.materials()?.into_iter().map(|m| m.0).collect();
    let mut all = lent.lock().unwrap();
    all.extend(a.models.values().flat_map(|m| &m.materials).cloned());
    all.retain(|m| !have.contains(m));
    if all.is_empty() {
        return Ok(());
    }
    let file = format!("materials/{SCENE}.toml");
    let mut texts = a.unsaved.all();
    let mut t = texts.get(&file).map_or_else(String::new, |t| t.to_string());
    all.iter().for_each(|n| t += &format!("\n[{}]\n{GREY}", serde_json::Value::from(n.as_str())));
    texts.insert(file, t.into());
    a.unsaved.replace(texts);
    Ok(())
}

/// Kugel und Boden, einmal geschrieben. Sie liegen bei den Grundtexturen, wo jedes Spiel sie findet
pub fn models(made: &Path) -> Result<()> {
    for (n, make) in [(BALL, ball as fn() -> RawMesh), (FLOOR, floor)] {
        let p = made.join("models").join(format!("{n}.skraw"));
        if !p.is_file() {
            std::fs::create_dir_all(p.parent().unwrap())?;
            make().save(&p)?;
        }
    }
    Ok(())
}
/// Drehkörper aus einem Umriss: Halbmesser und Höhe von oben nach unten
fn lathe(name: &str, line: &[(f32, f32)], sides: u32, mask: impl Fn(f32) -> f32) -> RawMesh {
    let mut m = RawMesh::default();
    let mat = m.material(name);
    let mut down = 0.0;
    for (k, (r, y)) in line.iter().enumerate() {
        if k > 0 {
            down += ((r - line[k - 1].0).powi(2) + (y - line[k - 1].1).powi(2)).sqrt();
        }
        for i in 0..=sides {
            let a = i as f32 / sides as f32 * TAU;
            m.vertices.push(Vertex {
                pos: [a.sin() * r, *y, a.cos() * r],
                normal: pack_normal(Vec3::Y),
                tangent: 0,
                uv: [a, down],
                color: [255, 128, 128, (mask(*y).clamp(0.0, 1.0) * 255.0) as u8],
            });
        }
    }
    let row = sides + 1;
    for k in 0..line.len() as u32 - 1 {
        for i in 0..sides {
            let (a, b) = (k * row + i, (k + 1) * row + i);
            for t in [[a, b, a + 1], [a + 1, b, b + 1]] {
                let p = t.map(|v| Vec3::from(m.vertices[v as usize].pos));
                if (p[1] - p[0]).cross(p[2] - p[0]).length() > 1e-9 {
                    m.indices.extend(t);
                    m.tri_material.push(mat);
                }
            }
        }
    }
    m.smooth(0);
    m
}
/// Kugel mit einer Kehle: Dort zeigen sich Kanten, Schmutz und Schatten. Oben liegt die zweite Lage
fn ball() -> RawMesh {
    let line: Vec<(f32, f32)> = (0..=96)
        .map(|i| {
            let a = i as f32 / 96.0 * PI;
            let groove = 0.055 * (-((a - PI * 0.68) / 0.055).powi(2)).exp();
            let r = 1.0 - groove;
            (a.sin() * r, 1.0 + a.cos() * r)
        })
        .collect();
    lathe(BALL, &line, 144, |y| (y - 1.45) / 0.35)
}
fn floor() -> RawMesh {
    let line: Vec<(f32, f32)> = [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 40.0].map(|r| (r, 0.0)).to_vec();
    lathe(FLOOR, &line, 64, |_| 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_editor::asset::Asset;

    #[test]
    fn the_ball_faces_outwards() {
        let m = ball();
        for t in m.indices.chunks_exact(3).step_by(97) {
            let p = t.iter().map(|v| Vec3::from(m.vertices[*v as usize].pos)).collect::<Vec<_>>();
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            assert!(n.dot(p[0] - Vec3::Y) > 0.0);
        }
        let f = floor();
        let p = [0, 1, 2].map(|k| Vec3::from(f.vertices[f.indices[k] as usize].pos));
        assert!((p[1] - p[0]).cross(p[2] - p[0]).y > 0.0);
    }
    #[test]
    fn odd_names_are_quoted() {
        for kind in [AssetKind::Model, AssetKind::Material, AssetKind::Prefab, AssetKind::Character, AssetKind::Effect]
        {
            let asset = Asset { kind, name: "a\"b".into() };
            let w = Want {
                asset,
                pose: None,
                beside: None,
                run: Default::default(),
                yaw: 0.0,
                pitch: 0.0,
                zoom: 1.0,
                size: 128,
            };
            let t = texts(&w, &Size::default(), true);
            let s = &t[&format!("scenes/{SCENE}.toml")];
            assert!(toml::from_str::<toml::Table>(s).unwrap().contains_key("entity"), "{s}");
        }
    }
}
