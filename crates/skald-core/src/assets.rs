//! Dateien finden, bei Bedarf aufbereiten und auf die Grafikkarte laden.
//! Quellen liegen im Spiel (`games/<spiel>/models`, `textures`, `sounds`) oder in `cache/art` (aus Skripten erzeugt),
//! Schrift und Rauschen in `assets`. Aufbereitetes landet in `cache/cooked`.
use anyhow::{Context, Result, bail};
use glam::Vec3;
use rayon::prelude::*;
use serde::Deserialize;
use skald_asset::{Format, Mesh, MeshInfo, RawMesh, Texture, cook_set, cook_single, make, volume};
use skald_render::{LOAD, MaterialDesc, Renderer};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Instant, UNIX_EPOCH},
};

/// `game.toml`
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct GameInfo {
    pub title: String,
    /// Szene beim Start
    pub start: String,
    #[serde(default = "sixty")]
    pub fps: u32,
    /// Zeit pro Bild auf der Grafikkarte, ab der der Dev-Modus warnt. 0 = aus `fps` berechnet
    #[serde(default)]
    pub gpu_budget_ms: f32,
    /// Modelle, die nur Skripte erzeugen und die deshalb in keiner Szene stehen
    #[serde(default)]
    pub preload: Vec<String>,
    /// "all": alles beim Start laden. "scene": nur, was die jetzige Szene braucht, der Rest beim Szenenwechsel
    #[serde(default)]
    pub load: Load,
    /// Höhenkarte des Geländes
    #[serde(default = "terrain")]
    pub height: String,
}
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Load {
    #[default]
    All,
    Scene,
}
/// Was auf der Grafikkarte liegen muss
#[derive(Default, Debug, PartialEq, Clone)]
pub struct Needs {
    pub models: BTreeSet<String>,
    pub sets: BTreeSet<String>,
}
fn terrain() -> String {
    "terrain.hgt".into()
}
fn sixty() -> u32 {
    60
}

pub struct Assets {
    pub root: PathBuf,
    pub game: PathBuf,
    /// Aufbereiter für Modelle und Texturen, auch auf anderen Threads benutzbar
    pub cook: Cooker,
    pub info: GameInfo,
    pub models: HashMap<String, Arc<MeshInfo>>,
    pub height: Option<Arc<Height>>,
    pub font: crate::ui::Font,
    /// Grobe Dreiecke von Modellen, auf denen etwas wächst
    surfaces: Mutex<HashMap<String, (String, Arc<Vec<[Vec3; 3]>>)>>,
}

/// Welche Materialien des Spiels schneidet ihre Textur aus?
fn cutouts(game: &Path) -> Vec<String> {
    let t: toml::Table =
        std::fs::read_to_string(game.join("materials.toml")).ok().and_then(|s| s.parse().ok()).unwrap_or_default();
    t.iter().filter(|(_, m)| m.get("cutout").and_then(|c| c.as_bool()) == Some(true)).map(|(n, _)| n.clone()).collect()
}

/// Macht aus Rohdateien fertige Engine-Dateien. Merkt sich, was schon aktuell ist.
#[derive(Clone)]
pub struct Cooker {
    /// Ordner des Spiels, seine Dateien gehen vor
    pub game: PathBuf,
    pub art: PathBuf,
    /// Was jedes Spiel braucht: Schrift, blaues Rauschen
    pub basic: PathBuf,
    /// Selbst erzeugte Grundtexturen, falls es keine besseren gibt
    pub made: PathBuf,
    pub cooked: PathBuf,
    /// Aufbereitetes aus dem Ordner des Spiels. Getrennt, weil zwei Spiele gleiche Namen benutzen dürfen
    own: PathBuf,
}

/// Höhenkarte des Geländes für Physik und Platzierung.
pub struct Height {
    pub n: usize,
    pub min: f32,
    pub step: f32,
    pub y: Vec<f32>,
}
impl Height {
    fn load(p: &Path) -> Result<Self> {
        let b = std::fs::read(p)?;
        let f = |i: usize| f32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        anyhow::ensure!(b.len() > 16 && &b[..4] == b"SKHF", "{}: not a height map", p.display());
        let n = u32::from_le_bytes(b[4..8].try_into()?) as usize;
        anyhow::ensure!(n > 1 && (b.len() - 16) / 4 / n >= n, "{}: the file is incomplete", p.display());
        Ok(Self { n, min: f(8), step: f(12), y: (0..n * n).map(|i| f(16 + i * 4)).collect() })
    }
    pub fn covers(&self, x: f32, z: f32) -> bool {
        let hi = self.min + self.step * (self.n - 1) as f32;
        (self.min..=hi).contains(&x) && (self.min..=hi).contains(&z)
    }
    pub fn at(&self, x: f32, z: f32) -> f32 {
        let m = (self.n - 1) as f32 - 0.001;
        let (u, v) = (((x - self.min) / self.step).clamp(0.0, m), ((z - self.min) / self.step).clamp(0.0, m));
        let (i, j) = (u as usize, v as usize);
        let (a, b) = (u - i as f32, v - j as f32);
        let g = |i: usize, j: usize| self.y[i * self.n + j];
        (g(i, j) * (1.0 - a) + g(i + 1, j) * a) * (1.0 - b) + (g(i, j + 1) * (1.0 - a) + g(i + 1, j + 1) * a) * b
    }
    pub fn normal(&self, x: f32, z: f32) -> glam::Vec3 {
        let e = self.step;
        glam::Vec3::new(self.at(x - e, z) - self.at(x + e, z), 2.0 * e, self.at(x, z - e) - self.at(x, z + e))
            .normalize()
    }
}

/// Kennung einer Quelldatei: ändert sich, sobald die Datei neu geschrieben wird.
fn stamp(p: &Path) -> Option<String> {
    let m = std::fs::metadata(p).ok()?;
    Some(format!("{}-{}", m.len(), m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_micros()))
}

impl Cooker {
    fn fresh(&self, out: &Path, key: &str) -> bool {
        out.exists() && std::fs::read_to_string(out.with_extension("key")).is_ok_and(|k| k == key)
    }
    fn done(&self, out: &Path, key: &str) -> Result<()> {
        // Erst daneben schreiben: der Cache kann über Hardlinks mit einem anderen Ordner geteilt sein
        let (k, tmp) = (out.with_extension("key"), out.with_extension("key.tmp"));
        std::fs::write(&tmp, key)?;
        Ok(std::fs::rename(tmp, k)?)
    }

    /// Eine Quelldatei: erst im Spiel, dann in `cache/art`, dann in `assets`. Ohne Treffer der Ort in `cache/art`.
    pub fn source(&self, rel: &str) -> PathBuf {
        let art = self.art.join(rel);
        [&self.game, &self.art, &self.basic, &self.made]
            .map(|d| d.join(rel))
            .into_iter()
            .find(|p| p.exists())
            .unwrap_or(art)
    }
    /// Wohin Aufbereitetes aus dieser Quelle gehört
    fn target(&self, src: &Path) -> &Path {
        if src.starts_with(&self.game) { &self.own } else { &self.cooked }
    }
    pub fn mesh_files(&self, name: &str) -> (PathBuf, PathBuf) {
        let raw = self.source(&format!("models/{name}.skraw"));
        let out = self.target(&raw).join(format!("{name}.skm"));
        (raw, out)
    }
    /// Ordner der Rohbilder und die drei aufbereiteten Dateien
    pub fn set_files(&self, name: &str) -> (PathBuf, [PathBuf; 3]) {
        let base = self.source(&format!("textures/{name}_base.png"));
        let out = self.target(&base);
        (base.parent().unwrap().into(), [0, 1, 2].map(|i| out.join(format!("{name}.{i}.skt"))))
    }
    pub fn has_mesh(&self, name: &str) -> bool {
        let (a, b) = self.mesh_files(name);
        a.exists() || b.exists()
    }
    pub fn has_set(&self, name: &str) -> bool {
        let (a, b) = self.set_files(name);
        a.join(format!("{name}_base.png")).exists() || b[0].exists() || make::BASIC.contains(&name)
    }

    pub fn mesh(&self, name: &str) -> Result<Mesh> {
        let (raw, out) = self.mesh_files(name);
        let Some(st) = stamp(&raw) else {
            anyhow::ensure!(out.exists(), "Model '{name}' does not exist. Expected: {}", raw.display());
            return Mesh::load(&out).with_context(|| format!("model '{name}'"));
        };
        let mut key = format!("{}-{st}", skald_asset::MESH_VERSION);
        let all = cutouts(&self.game);
        let cut: Vec<String> =
            RawMesh::materials(&raw).unwrap_or_default().into_iter().filter(|m| all.contains(m)).collect();
        if !cut.is_empty() {
            key += &format!("-{}", cut.join(","));
        }
        if self.fresh(&out, &key) {
            return Mesh::load(&out);
        }
        let t = Instant::now();
        std::fs::create_dir_all(out.parent().unwrap())?;
        let m = RawMesh::load(&raw)?.cook(&cut).with_context(|| format!("model '{name}'"))?;
        m.save(&out)?;
        self.done(&out, &key)?;
        log::info!(
            "Model {name}: {} triangles, {} clusters, ray tracing {} (±{:.1} mm), {:.1} s",
            m.info.source_tris,
            m.clusters.len(),
            m.rt_indices.len() / 3,
            m.info.rt_error * 1000.0,
            t.elapsed().as_secs_f32()
        );
        Ok(m)
    }

    /// Kopfdaten eines Modells. Liegt es noch nicht aufbereitet vor, wird es das jetzt
    pub fn mesh_info(&self, name: &str) -> Result<MeshInfo> {
        let (raw, out) = self.mesh_files(name);
        let old = stamp(&raw).is_some_and(|st| {
            !std::fs::read_to_string(out.with_extension("key"))
                .is_ok_and(|k| k.starts_with(&format!("{}-{st}", skald_asset::MESH_VERSION)))
        });
        if old { Ok(self.mesh(name)?.info) } else { Mesh::info(&out).or_else(|_| Ok(self.mesh(name)?.info)) }
    }

    /// Himmel: Rohbild `skies/<name>.hdr` und aufbereitete Datei
    pub fn sky_files(&self, name: &str) -> (PathBuf, PathBuf) {
        let raw = self.source(&format!("skies/{name}.hdr"));
        let out = self.target(&raw).join(format!("{name}.sky.skt"));
        (raw, out)
    }
    pub fn sky(&self, name: &str) -> Result<Texture> {
        let (raw, out) = self.sky_files(name);
        let Some(st) = stamp(&raw) else {
            anyhow::ensure!(out.exists(), "Sky '{name}' does not exist. Expected: {}", raw.display());
            return Texture::load(&out);
        };
        let key = format!("{}-{}-{st}", skald_asset::TEX_VERSION, skald_asset::SKY_VERSION);
        if self.fresh(&out, &key) {
            return Texture::load(&out);
        }
        std::fs::create_dir_all(out.parent().unwrap())?;
        let t = skald_asset::cook_sky(&raw)?;
        t.save(&out)?;
        self.done(&out, &key)?;
        Ok(t)
    }

    pub fn set(&self, name: &str) -> Result<[Texture; 3]> {
        let (dir, outs) = self.set_files(name);
        let st: Vec<_> = ["base", "norm", "orm", "height", "mask", "alpha"]
            .iter()
            .filter_map(|k| stamp(&dir.join(format!("{name}_{k}.png"))))
            .collect();
        if st.is_empty() && !outs[0].exists() {
            if make::basic_set(&self.made.join("textures"), name)? {
                return self.set(name);
            }
            bail!("Texture set '{name}' does not exist. Expected: {}", dir.join(format!("{name}_base.png")).display());
        }
        let key = format!("{}-{}", skald_asset::TEX_VERSION, st.join("-"));
        if st.is_empty() || (self.fresh(&outs[0], &key) && outs[2].exists()) {
            return Ok([Texture::load(&outs[0])?, Texture::load(&outs[1])?, Texture::load(&outs[2])?]);
        }
        let t = Instant::now();
        std::fs::create_dir_all(outs[0].parent().unwrap())?;
        let s = cook_set(&dir, name)?;
        s.par_iter().zip(&outs).try_for_each(|(s, o)| s.save(o))?;
        self.done(&outs[0], &key)?;
        log::info!("Texture {name}: {}×{}, {:.1} s", s[0].size[0], s[0].size[1], t.elapsed().as_secs_f32());
        Ok(s)
    }
}

impl Assets {
    /// `root` enthält `games/`, `shaders/` und `cache/`.
    pub fn open(root: &Path, game: &str) -> Result<Self> {
        let dir = root.join("games").join(game);
        let f = dir.join("game.toml");
        let t = std::fs::read_to_string(&f).with_context(|| {
            let have: Vec<_> = std::fs::read_dir(root.join("games"))
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            format!("{} is missing. Available games: {have:?}", f.display())
        })?;
        let info: GameInfo = toml::from_str(&t).with_context(|| f.display().to_string())?;
        let cooked = root.join("cache/cooked");
        let cook = Cooker {
            game: dir.clone(),
            art: root.join("cache/art"),
            basic: root.join("assets"),
            made: root.join("cache/basis"),
            own: cooked.join(game),
            cooked,
        };
        std::fs::create_dir_all(&cook.cooked)?;
        // Im fertigen Spiel gibt es keine Rohdateien, dort liegt alles aufbereitet
        let either = |n: &str| Some(cook.source(n)).filter(|p| p.exists()).unwrap_or_else(|| cook.cooked.join(n));
        let h = either(&info.height);
        let height = if h.is_file() { Some(Arc::new(Height::load(&h)?)) } else { None };
        let f = either("font.json");
        let font = crate::ui::Font::parse(
            &std::fs::read_to_string(&f).with_context(|| format!("{} is missing", f.display()))?,
        )?;
        Ok(Self {
            root: root.into(),
            game: dir,
            cook,
            info,
            models: HashMap::new(),
            height,
            font,
            surfaces: Default::default(),
        })
    }

    /// Eigene Höhenkarte einer Szene
    pub fn height_map(&self, n: &str) -> Result<Arc<Height>> {
        let p = Some(self.cook.source(n)).filter(|p| p.is_file()).unwrap_or_else(|| self.cook.cooked.join(n));
        anyhow::ensure!(p.is_file(), "the height map {n} is missing in {}", self.game.display());
        Ok(Arc::new(Height::load(&p)?))
    }

    /// Text aus dem Spielordner, Fehler nennen die Datei.
    pub fn text(&self, rel: &str) -> Result<String> {
        let p = self.game.join(rel);
        match std::fs::read_to_string(&p) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => bail!("{} is missing", p.display()),
            t => t.with_context(|| format!("cannot read {}", p.display())),
        }
    }
    pub fn toml<T: serde::de::DeserializeOwned>(&self, rel: &str) -> Result<T> {
        toml::from_str(&self.text(rel)?).with_context(|| format!("error in {}", self.game.join(rel).display()))
    }

    /// Namen aller Dateien mit dieser Endung in einem Ordner des Spiels.
    pub fn list(&self, dir: &str, ext: &str) -> Vec<String> {
        let mut v: Vec<_> = std::fs::read_dir(self.game.join(dir))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == ext))
            .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
            .collect();
        v.sort();
        v
    }
    pub fn characters(&self) -> Result<Vec<String>> {
        Ok(self.list("characters", "toml"))
    }
    /// Alle Modelle, die das Spiel irgendwo benutzt: Szenen, Figuren, Waffen, preload.
    pub fn all_models(&self) -> Result<BTreeSet<String>> {
        let mut m: BTreeSet<String> = self.info.preload.iter().cloned().collect();
        for s in self.list("scenes", "toml") {
            let d = crate::scene::SceneDesc::load(self, &s)?;
            m.extend(d.models().cloned());
            // Figuren kommen unten dazu, Materialien sind keine Modelle
            m.extend(d.preload.into_iter().filter(|n| self.cook.has_mesh(n)));
        }
        for c in self.characters()? {
            let d: crate::world::CharDesc = self.toml(&format!("characters/{c}.toml"))?;
            m.insert(d.model);
            m.extend(d.weapon.map(|w| w.model).filter(|w| !w.is_empty()));
        }
        Ok(m)
    }

    pub fn mesh(&self, name: &str) -> Result<Mesh> {
        self.cook.mesh(name)
    }
    /// Oberfläche eines Modells als Dreiecke, für Bewuchs
    pub fn surface(&self, name: &str) -> Result<Arc<Vec<[Vec3; 3]>>> {
        let key = stamp(&self.cook.mesh_files(name).0).unwrap_or_default();
        if let Some((k, t)) = self.surfaces.lock().unwrap().get(name)
            && *k == key
        {
            return Ok(t.clone());
        }
        let m = self.mesh(name)?;
        let t: Arc<Vec<_>> = Arc::new(
            m.rt_indices
                .chunks_exact(3)
                .map(|t| [0, 1, 2].map(|i| Vec3::from(m.vertices[t[i] as usize].pos)))
                .collect(),
        );
        self.surfaces.lock().unwrap().insert(name.into(), (key, t.clone()));
        Ok(t)
    }
    pub fn set(&self, name: &str) -> Result<[Texture; 3]> {
        self.cook.set(name)
    }
    /// Klänge: roh oder aus dem fertigen Spiel
    pub fn sounds(&self) -> [PathBuf; 3] {
        [&self.game, &self.cook.art, &self.cook.cooked].map(|d| d.join("sounds"))
    }

    pub fn materials(&self) -> Result<Vec<(String, MaterialDesc)>> {
        Ok(self.toml::<BTreeMap<String, MaterialDesc>>("materials.toml")?.into_iter().collect())
    }

    /// Was fehlt, bevor es ans Laden geht: eine Meldung statt vieler einzelner Fehler.
    pub fn ready(&self, models: &BTreeSet<String>) -> Result<()> {
        let mats = self.materials()?;
        let mut miss: Vec<String> =
            models.iter().filter(|m| !self.cook.has_mesh(m)).map(|m| format!("model '{m}'")).collect();
        let sets: BTreeMap<_, _> = mats
            .iter()
            .flat_map(|(n, m)| std::iter::once(&m.a).chain(&m.b).chain(&m.c).map(move |l| (&l.set, n)))
            .collect();
        miss.extend(
            sets.into_iter()
                .filter(|(s, _)| !self.cook.has_set(s))
                .map(|(s, m)| format!("texture set '{s}' (material '{m}')")),
        );
        if miss.is_empty() {
            return Ok(());
        }
        let (n, name) = (miss.len(), self.game.file_name().unwrap_or_default().to_string_lossy());
        let mut t = format!(
            "The game '{name}' is missing {n} files: {}{}",
            miss[..n.min(5)].join(", "),
            if n > 5 { format!(" and {} more", n - 5) } else { String::new() }
        );
        t += &format!("\nSearched in games/{name}/models and textures, then in cache/art/models and textures.");
        if n > 5 && !self.cook.art.join("models").read_dir().is_ok_and(|mut d| d.next().is_some()) {
            t += "\nThe models and textures of the demo games are not in the repository. docs/en/getting-started.md says where to get them.\nTo start without them:  skald new mygame  and then  skald --game mygame play";
        }
        bail!(t)
    }

    /// Was diese Szene braucht. Ohne Szene, oder wenn das Spiel alles auf einmal lädt: das ganze Spiel.
    pub fn needs(&self, scene: Option<&str>) -> Result<Needs> {
        let mats = self.materials()?;
        let layers = |m: &MaterialDesc| -> Vec<String> {
            std::iter::once(&m.a).chain(&m.b).chain(&m.c).map(|l| l.set.clone()).collect()
        };
        let base = ["snow_fresh", "snow_packed"]
            .map(String::from)
            .into_iter()
            .chain(mats.iter().any(|(_, m)| m.moss > 0.0).then(|| "moss".to_string()));
        let Some(scene) = scene.filter(|_| self.info.load == Load::Scene) else {
            return Ok(Needs {
                models: self.all_models()?,
                sets: base.chain(mats.iter().flat_map(|(_, m)| layers(m))).collect(),
            });
        };
        let d = crate::scene::SceneDesc::load(self, scene)?;
        let mut models: BTreeSet<String> = d.models().cloned().collect();
        let mut used: BTreeSet<String> = d.entity.iter().flat_map(|e| e.paint.values().cloned()).collect();
        let chars = self.characters()?;
        for n in d.entity.iter().filter_map(|e| e.character.as_ref()).chain(&d.preload).chain(&self.info.preload) {
            if chars.contains(n) {
                let c: crate::world::CharDesc = self.toml(&format!("characters/{n}.toml"))?;
                models.insert(c.model);
                models.extend(c.weapon.map(|w| w.model).filter(|w| !w.is_empty()));
            } else if self.cook.has_mesh(n) {
                models.insert(n.clone());
            } else {
                anyhow::ensure!(
                    mats.iter().any(|m| m.0 == *n),
                    "preload: '{n}' is neither a character nor a model nor a material"
                );
                used.insert(n.clone());
            }
        }
        for m in &models {
            match self.models.get(m) {
                Some(i) => used.extend(i.materials.iter().cloned()),
                None => used.extend(self.cook.mesh_info(m)?.materials),
            }
        }
        Ok(Needs {
            sets: base.chain(mats.iter().filter(|m| used.contains(&m.0)).flat_map(|(_, m)| layers(m))).collect(),
            models,
        })
    }
    /// Von der Grafikkarte nehmen, was nicht mehr gebraucht wird.
    pub fn evict(&self, r: &mut Renderer, n: &Needs) {
        let sets: Vec<_> = r.res.sets.keys().filter(|s| !n.sets.contains(*s)).cloned().collect();
        sets.iter().for_each(|s| r.res.drop_set(s));
        let models: Vec<_> = r.res.mesh_ids.keys().filter(|m| !n.models.contains(*m)).cloned().collect();
        models.iter().for_each(|m| r.res.drop_mesh(m));
    }

    /// Alles Genannte laden: Netze, Materialien, Texturen, Schrift, Feuer.
    pub fn upload(&mut self, r: &mut Renderer, need: &Needs) -> Result<()> {
        self.upload_tables(r)?;
        let (mats, models) = (self.materials()?, &need.models);
        let todo: Vec<_> = need.sets.iter().filter(|s| !r.res.sets.contains_key(*s)).cloned().collect();
        LOAD.begin(2, todo.len());
        // Texturen sind groß: vier gleichzeitig reichen, um alle Kerne auszulasten
        for c in todo.chunks(4) {
            let t: Vec<_> = c.par_iter().map(|n| self.set(n).inspect(|_| LOAD.step())).collect::<Result<_>>()?;
            for (n, t) in c.iter().zip(&t) {
                r.res.set(n, t)?;
            }
        }
        r.res.partial = self.info.load == Load::Scene;
        r.res.set_materials(&mats)?;
        self.upload_skies(r)?;
        let new: Vec<_> = models.iter().filter(|m| !r.res.mesh_ids.contains_key(*m)).collect();
        LOAD.begin(3, new.len());
        for c in new.chunks(6) {
            let t: Vec<_> = c.par_iter().map(|n| self.mesh(n).inspect(|_| LOAD.step())).collect::<Result<_>>()?;
            for (n, m) in c.iter().zip(&t) {
                r.res.mesh(n, m)?;
                self.models.insert((*n).clone(), Arc::new(m.info.clone()));
            }
        }
        if self.info.load == Load::Scene {
            // Der Rest wird erst später gezeichnet, aber Skripte und Figuren brauchen die Maße
            let all = self.all_models()?;
            self.load_infos(&all)?;
        }
        r.res.commit()
    }

    /// Himmelsbilder aller Szenen dieses Spiels
    pub fn skies(&self) -> Result<BTreeSet<String>> {
        Ok(self
            .list("scenes", "toml")
            .iter()
            .map(|s| Ok(crate::scene::SceneDesc::load(self, s)?.env.sky_image))
            .collect::<Result<BTreeSet<_>>>()?
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect())
    }
    pub fn upload_skies(&self, r: &mut Renderer) -> Result<()> {
        for s in self.skies()? {
            if !r.skies.contains_key(&s) {
                let t = self.cook.sky(&s)?;
                let id = r.res.texture(&format!("sky {s}"), &t)?;
                r.skies.insert(s, (id, [t.mean[0], t.mean[1], t.mean[2]]));
            }
        }
        Ok(())
    }

    /// Nur die Kopfdaten laden, für Läufe ohne Grafikkarte.
    pub fn load_infos(&mut self, models: &BTreeSet<String>) -> Result<()> {
        let new: Vec<_> = models.iter().filter(|m| !self.models.contains_key(*m)).cloned().collect();
        let t: Vec<_> = new.par_iter().map(|n| self.cook.mesh_info(n)).collect::<Result<_>>()?;
        for (n, i) in new.into_iter().zip(t) {
            self.models.insert(n, Arc::new(i));
        }
        Ok(())
    }

    fn upload_tables(&self, r: &mut Renderer) -> Result<()> {
        if r.blue_noise != 0 {
            return Ok(());
        }
        let mut one = |n: &str, f: Format| -> Result<u32> {
            let out = self.cook.cooked.join(format!("{n}.skt"));
            let src = self.cook.source(&format!("{n}.png"));
            let t = if src.exists() {
                let mut t = cook_single(&src, f)?;
                t.offsets.truncate(1);
                t.save(&out)?;
                t
            } else {
                Texture::load(&out)?
            };
            r.res.texture(n, &t)
        };
        r.blue_noise = one("blue", Format::Rg8)?;
        r.font = one("font", Format::R8)?;
        let p = [self.cook.source("fire.vol"), self.cook.cooked.join("fire.vol")];
        if let Some(b) = p.iter().find_map(|p| std::fs::read(p).ok()) {
            #[derive(Deserialize)]
            struct Head {
                size: [u32; 3],
                frames: u32,
            }
            let n = u32::from_le_bytes(b[4..8].try_into()?) as usize;
            let h: Head = serde_json::from_slice(&b[8..8 + n])?;
            let len = (h.size[0] * h.size[1] * h.size[2] * 2) as usize;
            let all = (0..h.frames as usize)
                .map(|i| volume(h.size, Format::Rg8, b[8 + n + i * len..8 + n + (i + 1) * len].to_vec()));
            r.fire_tex = (r.res.sequence("fire", all)?, h.frames);
        }
        Ok(())
    }
}
