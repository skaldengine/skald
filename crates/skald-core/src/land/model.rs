//! Körper eines Landes als fertige Modelle in `cache/cooked`. Ihr Name enthält die Prüfsumme des Inhalts: Gibt es die
//! Datei, stimmt sie.
use super::material;
use crate::{assets::Cooker, files};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use rayon::prelude::*;
use skald_asset::{MESH_VERSION, RawMesh, Vertex, pack_normal};
use skald_land::{
    Land, Shell,
    sheet::{PLAIN, Point},
};
use std::{
    collections::HashSet,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    time::Duration,
};

/// Ein Körper und wo er steht
#[derive(Clone, Debug)]
pub struct Part {
    pub model: String,
    pub at: Vec3,
    /// Hält auf und trägt
    pub solid: bool,
    /// Nur zum Anstoßen da: Gezeichnet wird er mit dem Boden oder als einzelne Steine
    pub hidden: bool,
}
/// Alte Stände bleiben noch so lange liegen, damit ein laufendes Spiel sie findet
const AGE: Duration = Duration::from_secs(2 * 24 * 3600);

struct Body<'a> {
    part: Part,
    points: Vec<Point>,
    tris: &'a [[u32; 3]],
    material: String,
}

/// `lands`: alle Länder des Spiels
pub(super) fn write(c: &Cooker, name: &str, lands: &[String], land: &Land, shells: &[Shell]) -> Result<Vec<Part>> {
    let sheets = land.sheets();
    let g = &land.desc.ground;
    let rock = g.iter().find(|g| g.sides).or(g.first()).map_or("rock".into(), |g| material(name, &g.name));
    let mut all: Vec<Body> = sheets
        .iter()
        .map(|s| Body {
            part: Part { model: s.name.clone(), at: s.origin, solid: s.solid, hidden: s.hidden },
            points: s.points.clone(),
            tris: &s.tris,
            material: if s.material.is_empty() { rock.clone() } else { s.material.clone() },
        })
        .collect();
    for (k, s) in shells.iter().enumerate().filter(|s| !s.1.tris.is_empty()) {
        let points = s.points.iter().zip(&s.normals);
        all.push(Body {
            part: Part { model: format!("volume_{k}"), at: Vec3::ZERO, solid: true, hidden: true },
            points: points.map(|(p, n)| Point { pos: *p, normal: *n, uv: Default::default(), ink: PLAIN }).collect(),
            tris: &s.tris,
            material: rock.clone(),
        });
    }
    let packed = packed(c, name);
    let made: Vec<Result<bool>> = all.par_iter_mut().map(|b| b.save(c, name, &packed)).collect();
    let mut fresh = false;
    for m in made {
        fresh |= m?;
    }
    let parts: Vec<Part> = all.into_iter().map(|b| b.part).collect();
    if fresh {
        tidy(c, name, lands, &parts);
    }
    Ok(parts)
}
impl Body<'_> {
    /// Rückgabe: Die Datei gab es noch nicht
    fn save(&mut self, c: &Cooker, land: &str, packed: &[String]) -> Result<bool> {
        let mut h = DefaultHasher::new();
        (MESH_VERSION, &self.material, self.tris).hash(&mut h);
        for p in &self.points {
            let v = [p.pos.to_array(), p.normal.to_array(), [p.uv.x, p.uv.y, 0.0]];
            bytemuck::bytes_of(&v).hash(&mut h);
            if p.ink != PLAIN {
                p.ink.hash(&mut h);
            }
        }
        let first = format!("land_{land}_{}_", self.part.model);
        self.part.model = format!("{first}{:08x}", h.finish() as u32);
        if c.has_mesh(&self.part.model) {
            return Ok(false);
        }
        // Ein anderer Prozessor rundet Winkel anders, die Prüfsumme passt dann nicht. Im Paket liegt nur ein Stand
        if let Some(m) = packed.iter().find(|m| m.strip_prefix(&first).is_some_and(|r| r.len() == 8)) {
            self.part.model = m.clone();
            return Ok(false);
        }
        let model = &self.part.model;
        ensure!(
            !files::finished(),
            "the game has no model '{first}…' of this landscape: its files are incomplete or belong to another build. \
             Install it again"
        );
        let vertex = |p: &Point| Vertex {
            pos: p.pos.into(),
            normal: pack_normal(p.normal),
            uv: p.uv.into(),
            color: [p.ink[0], 255, p.ink[1], 0],
            ..Default::default()
        };
        let raw = RawMesh {
            vertices: self.points.iter().map(vertex).collect(),
            indices: self.tris.iter().flatten().copied().collect(),
            tri_material: vec![0; self.tris.len()],
            materials: vec![self.material.clone()],
            ..Default::default()
        };
        let m = raw.cook(&[], &[]).with_context(|| format!("model '{model}'"))?;
        let out = c.mesh_files(model).1;
        fs::create_dir_all(out.parent().context("no folder")?)?;
        let part = out.with_extension(format!("part{}", std::process::id()));
        m.save(&part)?;
        fs::rename(&part, &out)?;
        Ok(true)
    }
}
/// Modelle dieses Landes, die ein fertiges Spiel mitbringt
fn packed(c: &Cooker, land: &str) -> Vec<String> {
    let dir = c.mesh_files(&format!("land_{land}")).1;
    let (Some(dir), true) = (dir.parent(), files::finished()) else { return vec![] };
    let all = files::list(dir).into_iter().filter(|p| p.extension().is_some_and(|x| x == "skm"));
    let names = all.filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()));
    names.filter(|n| n.starts_with(&format!("land_{land}_"))).collect()
}
fn tidy(c: &Cooker, land: &str, lands: &[String], now: &[Part]) {
    let dir = c.mesh_files(&format!("land_{land}")).1;
    let Some(dir) = dir.parent().and_then(|d| fs::read_dir(d).ok()) else { return };
    let used: HashSet<&str> = now.iter().map(|p| p.model.as_str()).collect();
    let first = format!("land_{land}_");
    // "valley" räumt nicht bei "valley_north" auf
    let longer: Vec<String> = lands.iter().map(|l| format!("land_{l}_")).filter(|l| l.len() > first.len()).collect();
    let mine = |stem: &str| stem.starts_with(&first) && !longer.iter().any(|l| stem.starts_with(l));
    for f in dir.flatten() {
        let p = f.path();
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        let old = || f.metadata().ok()?.modified().ok()?.elapsed().ok();
        let is = p.extension().is_some_and(|x| x == "skm") && mine(stem) && !used.contains(stem);
        if is && old().is_some_and(|a| a > AGE) {
            let _ = fs::remove_file(&p);
        }
    }
}
