//! `skald land`: Landschaften beschreiben, zeichnen und aus einem Satz anfangen. Ohne Grafikkarte und Dev-Modus.
use anyhow::{Context, Result, ensure};
use clap::{Subcommand, ValueEnum};
use glam::Vec2;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use skald_core::{assets::Assets, land::Country};
use skald_land::tools::{self, MapDesc, Show};
use std::{path::Path, sync::Arc};

/// Kommandozeile und MCP lesen dieselbe Beschreibung.
#[derive(Subcommand, Deserialize, Debug)]
#[serde(tag = "do", rename_all = "lowercase", deny_unknown_fields)]
pub enum Cmd {
    /// Heights, rivers, lakes, roads, ground and plants in numbers, and everything that looks wrong
    Describe {
        /// Same as --land
        #[serde(default)]
        name: Option<String>,
    },
    /// A picture with contour lines, water, roads, woods and names: cache/land/<name>.png
    Map {
        /// Same as --land
        #[serde(default)]
        name: Option<String>,
        /// Middle of the picture: x,z
        #[arg(long, allow_hyphen_values = true)]
        #[serde(default)]
        at: Option<String>,
        /// Edge in metres, default is the whole land
        #[arg(long)]
        size: Option<f32>,
        #[arg(long, value_enum, default_value = "map")]
        #[serde(default)]
        show: What,
        /// Edge of the picture in pixels
        #[arg(long, default_value_t = 1200)]
        #[serde(default = "pixels")]
        pixels: u32,
    },
    /// Everything about one place, and why the ground and the plants there are what they are
    At {
        #[arg(allow_hyphen_values = true)]
        x: f32,
        #[arg(allow_hyphen_values = true)]
        z: f32,
    },
    /// A cut through the land from one place to another, as a picture and in numbers
    Section {
        /// x,z
        #[arg(allow_hyphen_values = true)]
        from: String,
        /// x,z
        #[arg(allow_hyphen_values = true)]
        to: String,
    },
    /// Where flat ground of this size is, best first
    Flat {
        /// Metres
        width: f32,
        depth: f32,
        #[arg(long, default_value_t = 6)]
        #[serde(default = "six")]
        limit: usize,
    },
    /// Write a land file from a sentence: "river from the north, village on the plateau, forest in the west"
    Sketch {
        sentence: String,
        /// Edge in metres
        #[arg(long, default_value_t = 2048.0)]
        #[serde(default = "size")]
        size: f32,
        #[arg(long, default_value_t = 1)]
        #[serde(default = "one")]
        seed: u32,
        /// Replace a land of this name that is already there
        #[arg(long)]
        #[serde(default)]
        replace: bool,
    },
}
#[derive(Clone, Copy, ValueEnum, Deserialize, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum What {
    #[default]
    Map,
    Slope,
    Moist,
    Light,
    Ground,
    Plants,
}
fn pixels() -> u32 {
    1200
}
fn six() -> usize {
    6
}
fn size() -> f32 {
    2048.0
}
fn one() -> u32 {
    1
}
#[derive(clap::Args)]
pub struct Opts {
    /// Name of the land, default is that of the start scene, or the only one
    #[arg(long, global = true)]
    land: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

pub fn run(root: &Path, game: &str, o: Opts) -> Result<Value> {
    act(root, game, o.land, o.cmd)
}
/// Aufruf über MCP: `{"do": "map", "land": "valley", …}`
pub fn call(root: &Path, game: &str, mut args: Map<String, Value>) -> Result<Value> {
    let land = args.remove("land").and_then(|s| s.as_str().map(String::from));
    act(root, game, land, serde_json::from_value(args.into())?)
}
fn point(s: &str) -> Result<Vec2> {
    let v: Vec<f32> = s.split([',', ';']).filter_map(|x| x.trim().parse().ok()).collect();
    ensure!(v.len() == 2, "'{s}': expected a place as x,z, for example -120,40");
    Ok(Vec2::new(v[0], v[1]))
}
/// Das Land, das gemeint ist
fn which(a: &Assets, name: Option<String>) -> Result<String> {
    if let Some(n) = name {
        return Ok(n);
    }
    let start = skald_core::scene::SceneDesc::load(a, &a.info.start).ok().and_then(|s| s.land);
    let mut all = a.list("lands", "toml");
    ensure!(!all.is_empty(), "this game has no land yet. Try: skald land sketch \"river from the north, hills\"");
    match start {
        Some(n) => Ok(n),
        None if all.len() == 1 => Ok(all.remove(0)),
        None => anyhow::bail!("which land? Name one with --land: {}", all.join(", ")),
    }
}
fn act(root: &Path, game: &str, name: Option<String>, c: Cmd) -> Result<Value> {
    let a = Assets::open(root, game)?;
    if let Cmd::Sketch { sentence, size, seed, replace } = &c {
        return sketch(&a, &name.unwrap_or_else(|| "sketch".into()), sentence, *size, *seed, *replace);
    }
    let own = match &c {
        Cmd::Describe { name } | Cmd::Map { name, .. } => name.clone(),
        _ => None,
    };
    let name = which(&a, own.or(name))?;
    let c_ = a.land(&name)?;
    let (land, flora) = (&c_.land, Some(&*c_.flora));
    let save = |i: &image::RgbImage, what: &str| -> Result<Value> {
        let dir = root.join("cache/land");
        std::fs::create_dir_all(&dir)?;
        let f = dir.join(format!("{name}{what}.png"));
        i.save(&f)?;
        Ok(json!(f.to_string_lossy().replace('\\', "/")))
    };
    Ok(match c {
        Cmd::Describe { .. } => describe(&name, &c_)?,
        Cmd::Map { at, size, show, pixels, .. } => {
            let at = at.map_or(Ok(Vec2::ZERO), |p| point(&p))?;
            let size = size.unwrap_or(land.desc.size).max(16.0);
            let (show, what) = match show {
                What::Map => (Show::Map, ""),
                What::Slope => (Show::Slope, "_slope"),
                What::Moist => (Show::Moist, "_moist"),
                What::Light => (Show::Light, "_light"),
                What::Ground => (Show::Ground, "_ground"),
                What::Plants => (Show::Plants, "_plants"),
            };
            let i = tools::map(land, flora, &MapDesc { at, size, pixels, show });
            json!({"land": name, "at": at.to_array(), "size": size, "images": [save(&i, what)?]})
        }
        Cmd::At { x, z } => serde_json::to_value(tools::about(land, flora, Vec2::new(x, z)))?,
        Cmd::Section { from, to } => {
            let (a, b) = (point(&from)?, point(&to)?);
            let (i, all) = tools::section(land, a, b, 1400);
            let step = (all.len() / 24).max(1);
            let tidy = |v: f32| (v * 100.0).round() / 100.0;
            let row = |p: &(f32, f32, Option<f32>)| json!([tidy(p.0), tidy(p.1), p.2.map(tidy)]);
            let rows: Vec<Value> = all.iter().step_by(step).map(row).collect();
            json!({"columns": "metres height water", "rows": rows, "images": [save(&i, "_section")?]})
        }
        Cmd::Flat { width, depth, limit } => json!({"places": tools::flat(land, width, depth, limit)}),
        Cmd::Sketch { .. } => unreachable!(),
    })
}
fn describe(name: &str, c: &Arc<Country>) -> Result<Value> {
    let mut v = serde_json::to_value(tools::describe(&c.land, Some(&c.flora)))?;
    let parts = json!({
        "models": c.parts.len(),
        "triangles_of_volumes": c.shells.iter().map(|s| s.tris.len()).sum::<usize>(),
    });
    let m = v.as_object_mut().context("describe")?;
    m.insert("land".into(), json!(name));
    m.insert("parts".into(), parts);
    Ok(v)
}
fn sketch(a: &Assets, name: &str, sentence: &str, size: f32, seed: u32, replace: bool) -> Result<Value> {
    ensure!(
        name.chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c)),
        "'{name}': only letters, digits, _ and - in the name of a land"
    );
    let f = a.game.join("lands").join(format!("{name}.toml"));
    ensure!(replace || !f.exists(), "lands/{name}.toml exists already. Take another --land, or --replace it");
    let s = tools::sketch::sketch(sentence, size, seed, None)?;
    std::fs::create_dir_all(f.parent().context("lands")?)?;
    std::fs::write(&f, &s.text)?;
    Ok(json!({
        "saved": f.to_string_lossy().replace('\\', "/"),
        "notes": s.notes,
        "next": format!("skald land map --land {name}, then land = \"{name}\" in a scene"),
    }))
}
