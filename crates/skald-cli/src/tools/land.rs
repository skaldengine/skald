use anyhow::{Context, Result, ensure};
use clap::{Subcommand, ValueEnum};
use glam::Vec2;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use skald_core::{assets::Assets, files::Workspace, land::Country};
use skald_land::tools::{self, MapDesc, Show};
use std::sync::Arc;

mod sketch;
mod start;

#[derive(Subcommand, Deserialize, Debug)]
#[command(about = "The command line and MCP read the same description")]
#[serde(tag = "do", rename_all = "lowercase", deny_unknown_fields)]
pub enum Cmd {
    #[command(about = "Heights, rivers, lakes, roads, ground and plants in numbers, and everything that looks wrong")]
    Describe {
        #[arg(help = "Same as --land")]
        #[serde(default)]
        name: Option<String>,
    },
    #[command(about = "A picture with contour lines, water, roads, woods and names: cache/land/<name>.png")]
    Map {
        #[arg(help = "Same as --land")]
        #[serde(default)]
        name: Option<String>,
        #[arg(long, allow_hyphen_values = true, help = "Middle of the picture: x,z")]
        #[serde(default)]
        at: Option<String>,
        #[arg(long, help = "Edge in metres, default is the whole land")]
        size: Option<f32>,
        #[arg(long, value_enum, default_value = "map")]
        #[serde(default)]
        show: What,
        #[arg(long, default_value_t = 1200, help = "Edge of the picture in pixels")]
        #[serde(default = "pixels")]
        pixels: u32,
    },
    #[command(about = "Everything about one place, and why the ground and the plants there are what they are")]
    At {
        #[arg(allow_hyphen_values = true)]
        x: f32,
        #[arg(allow_hyphen_values = true)]
        z: f32,
    },
    #[command(about = "A cut through the land from one place to another, as a picture and in numbers")]
    Section {
        #[arg(allow_hyphen_values = true, help = "x,z")]
        from: String,
        #[arg(allow_hyphen_values = true, help = "x,z")]
        to: String,
    },
    #[command(about = "Where flat ground of this size is, best first")]
    Flat {
        #[arg(help = "Metres")]
        width: f32,
        depth: f32,
        #[arg(long, default_value_t = 6)]
        #[serde(default = "six")]
        limit: usize,
    },
    #[command(
        about = "Write a land file from a sentence: \"river from the north, village on the plateau, forest in the west\""
    )]
    Sketch {
        sentence: String,
        #[arg(long, default_value_t = 2048.0, help = "Edge in metres")]
        #[serde(default = "size")]
        size: f32,
        #[arg(long, default_value_t = 1)]
        #[serde(default = "one")]
        seed: u32,
        #[arg(long, help = "Replace a land of this name that is already there")]
        #[serde(default)]
        replace: bool,
        #[arg(
            long,
            help = "Also write a scene and a script of this name, with a character that walks there. Existing ones stay"
        )]
        #[serde(default)]
        scene: bool,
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
    #[arg(long, global = true, help = "Name of the land, default is that of the start scene, or the only one")]
    land: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

pub fn run(root: &Workspace, game: &str, o: Opts) -> Result<Value> {
    act(root, game, o.land, o.cmd)
}
pub fn call(root: &Workspace, game: &str, mut args: Map<String, Value>) -> Result<Value> {
    let land = args.remove("land").and_then(|s| s.as_str().map(String::from));
    act(root, game, land, serde_json::from_value(args.into())?)
}
fn point(s: &str) -> Result<Vec2> {
    let v: Vec<f32> = s.split([',', ';']).filter_map(|x| x.trim().parse().ok()).collect();
    ensure!(v.len() == 2, "'{s}': expected a place as x,z, for example -120,40");
    Ok(Vec2::new(v[0], v[1]))
}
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
fn act(root: &Workspace, game: &str, name: Option<String>, c: Cmd) -> Result<Value> {
    let a = Assets::open(root, game)?;
    if let Cmd::Sketch { sentence, size, seed, replace, scene } = &c {
        let name = name.as_deref().unwrap_or("sketch");
        let (size, seed, replace, scene) = (*size, *seed, *replace, *scene);
        return sketch::sketch(&a, &sketch::Wish { name, words: sentence, size, seed, replace, scene });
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
