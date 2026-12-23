//! Kleiner Leser für glTF 2.0 (`.gltf` und `.glb`): JSON, Puffer, Zahlenfelder, Bilder und die Knoten der Szene.
//! Was daraus im Spiel wird, entscheidet `skald import`.
mod accessor;
mod build;
mod cameras;
mod container;
mod draco;
mod instances;
mod lamps;
#[cfg(test)]
mod limit_tests;
pub(crate) mod limits;
mod nodes;
mod only;
#[cfg(test)]
mod pack_tests;
#[cfg(test)]
mod scene_tests;
mod squeeze;
#[cfg(test)]
mod tests;
use anyhow::{Context, Result, bail, ensure};
pub use cameras::Camera;
use container::{base64, chunks, unescape};
use image::RgbaImage;
pub use lamps::{Lamp, Shape};
pub use nodes::{Node, local, place};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

pub struct Doc {
    pub j: Value,
    buffers: Vec<Arc<Vec<u8>>>,
    dir: PathBuf,
    /// Gewählte Szene, sonst gilt die Startszene
    scene: Option<usize>,
    /// Bilder, die beim Übersetzen aus einem anderen Format entstanden: `{"made": 0}` in `images`
    pub(crate) made: Vec<Arc<RgbaImage>>,
    /// Was dabei verloren ging, ein Satz je Sache
    pub notes: BTreeSet<String>,
}

/// Nötige Erweiterungen, mit denen der Import etwas anfangen kann
const KNOWN: [&str; 12] = [
    "KHR_mesh_quantization",
    "KHR_texture_transform",
    "KHR_lights_punctual",
    "KHR_materials_",
    "KHR_node_visibility",
    "EXT_mesh_gpu_instancing",
    "KHR_texture_basisu",
    "EXT_texture_webp",
    "MSFT_texture_dds",
    "EXT_meshopt_compression",
    "KHR_meshopt_compression",
    "KHR_draco_mesh_compression",
];

pub fn index(v: &Value) -> Option<usize> {
    v.as_u64().map(|x| x as usize)
}
pub fn floats<const N: usize>(v: &Value, or: [f32; N]) -> [f32; N] {
    let mut o = or;
    if let Some(a) = v.as_array().filter(|a| a.len() >= N) {
        o.iter_mut().zip(a).for_each(|(o, x)| *o = float(x, *o));
    }
    o
}
pub fn float(v: &Value, or: f32) -> f32 {
    // 1e39 ist eine gültige Zahl in der Datei, aber keine für die Grafikkarte
    v.as_f64().map(|x| x as f32).filter(|x| x.is_finite()).unwrap_or(or)
}

impl Doc {
    pub fn open(path: &Path) -> Result<Self> {
        let b = crate::load(path)?;
        Self::parse(&b, path.parent().unwrap_or(Path::new("."))).with_context(|| path.display().to_string())
    }
    pub fn parse(b: &[u8], dir: &Path) -> Result<Self> {
        let (json, mut bin) = if b.starts_with(b"glTF") { chunks(b)? } else { (b, None) };
        let j: Value = serde_json::from_slice(json).context("neither .glb nor .gltf (the JSON cannot be read)")?;
        ensure!(j["asset"]["version"].as_str().is_some_and(|v| v.starts_with("2.")), "only glTF 2.0 is supported");
        let mut d = Self::new(j, dir);
        let need: Vec<&str> = d
            .list("extensionsRequired")
            .iter()
            .filter_map(Value::as_str)
            .filter(|e| !KNOWN.iter().any(|k| e.starts_with(k)))
            .collect();
        ensure!(
            need.is_empty(),
            "the file requires {}, which the import does not support. Export it without",
            need.join(", ")
        );
        let mut all = 0;
        for i in 0..d.list("buffers").len() {
            let x = &d.j["buffers"][i];
            let v = match x["uri"].as_str() {
                Some(u) => d.uri(u)?,
                None if i == 0 && bin.is_some() => bin.take().unwrap_or_default().to_vec(),
                // Ein leerer Puffer steht für das, was es nur gepackt gibt
                None if squeeze::hollow(x) => {
                    d.buffers.push(Arc::default());
                    continue;
                }
                None => bail!("buffer {i} has no data"),
            };
            ensure!(v.len() >= index(&x["byteLength"]).unwrap_or(0), "buffer {i} is too short");
            // Tausend Einträge dürfen dieselbe große Datei nennen
            all += v.len();
            ensure!(all <= crate::LARGEST as usize, "its data has more than 4 GB. Split the file");
            d.buffers.push(v.into());
        }
        d.guard()?;
        d.unsqueeze()?;
        d.undraco()?;
        Ok(d)
    }
    fn new(j: Value, dir: &Path) -> Self {
        Self { j, buffers: vec![], dir: dir.into(), scene: None, made: vec![], notes: BTreeSet::new() }
    }
    /// Namen aller Szenen. Namenlose heißen nach ihrer Nummer
    pub fn scenes(&self) -> Vec<String> {
        let name = |(i, s): (usize, &Value)| s["name"].as_str().map_or(format!("scene_{i}"), String::from);
        self.list("scenes").iter().enumerate().map(name).collect()
    }
    /// Welche Szene gilt
    pub fn scene(&self) -> usize {
        self.scene.or(index(&self.j["scene"])).unwrap_or(0)
    }
    /// Eine andere als die Startszene nehmen
    pub fn choose(&mut self, name: &str) -> Result<()> {
        let all = self.scenes();
        let i = all.iter().position(|n| n == name);
        self.scene = Some(i.with_context(|| format!("There is no scene '{name}'. Available: {}", all.join(", ")))?);
        Ok(())
    }
    pub fn list(&self, k: &str) -> &[Value] {
        self.j[k].as_array().map_or(&[], |a| a)
    }
    fn at(&self, k: &str, i: usize) -> Result<&Value> {
        self.list(k).get(i).with_context(|| format!("{k}[{i}] does not exist"))
    }
    /// Eingebettete Daten oder eine Datei neben dem Modell
    fn uri(&self, u: &str) -> Result<Vec<u8>> {
        if let Some(d) = u.strip_prefix("data:") {
            return base64(d.split_once(";base64,").context("embedded data is not base64")?.1);
        }
        ensure!(!u.contains("://"), "'{u}' is a web address. Save the file next to the model");
        let u = unescape(u)?;
        // Ein ganzer Pfad zeigt auf den Rechner, auf dem die Datei entstand, oder gar ins Netz
        let whole = |c: Component| matches!(c, Component::Prefix(_) | Component::RootDir);
        ensure!(!Path::new(&u).components().any(whole), "'{u}' is a full path. Export again with relative paths");
        let p = self.dir.join(u);
        crate::load(&p)
    }
    /// Bild hinter einer Textur
    pub fn image(&self, texture: usize) -> Result<RgbaImage> {
        let t = self.at("textures", texture)?;
        // Das gewöhnliche Bild zuerst: Es hat am wenigsten verloren
        let other = |k: &str| index(&t["extensions"][k]["source"]);
        let i = index(&t["source"])
            .or_else(|| ["EXT_texture_webp", "MSFT_texture_dds", "KHR_texture_basisu"].into_iter().find_map(other))
            .with_context(|| format!("texture {texture} names no picture"))?;
        let x = self.at("images", i)?;
        if let Some(k) = index(&x["made"]) {
            return self.made.get(k).map(|m| RgbaImage::clone(m)).with_context(|| format!("picture {i} has no data"));
        }
        let b = match x["uri"].as_str() {
            Some(u) => self.uri(u)?,
            None => self.view(index(&x["bufferView"]).with_context(|| format!("image {i} has no data"))?)?.0.to_vec(),
        };
        let name = x["uri"].as_str().filter(|u| !u.starts_with("data:")).or(x["name"].as_str()).unwrap_or_default();
        crate::picture::read(&b, name).with_context(|| match name {
            "" => format!("picture {i} cannot be read"),
            n => format!("the picture '{n}' cannot be read"),
        })
    }
}
