//! Die Welt: alle Dinge, die gerade existieren.
use crate::{
    anim::{Animator, Clip, ClipSet, Rig},
    assets::{Assets, Height},
    fx::Fx,
    input::Input,
    phys::Phys,
    scene::{ColliderDesc, EntityDesc, FireDesc, LightDesc, Rng, SceneDesc, quat_deg},
    ui::Ui,
};
use anyhow::{Context, Result, ensure};
use glam::{Mat4, Quat, Vec3};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use skald_render::{Camera, I_WIND, Instance, LightGpu, MistGpu, Stamp, Tread, View, WaterSet};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Arc,
};

/// Figur aus `characters/<name>.toml`
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct CharDesc {
    pub model: String,
    /// Datei in `anims/`, bei Körpern mit `body` überflüssig
    #[serde(default)]
    pub anims: String,
    /// Grundhaltung
    #[serde(default)]
    pub idle: String,
    /// Kein Mensch: Name der Knochenkette vom Hals zum Schwanz. Der Körper folgt dann der Linie aus `e:body(punkte)`
    pub body: Option<String>,
    /// Ketten, die von selbst nachwehen, z. B. ["whisker_l", "mane"]
    #[serde(default)]
    pub hair: Vec<String>,
    #[serde(default = "one")]
    pub scale: f32,
    pub radius: f32,
    pub height: f32,
    /// kg, entscheidet, wer wen wegschiebt
    #[serde(default = "eighty")]
    pub weight: f32,
    /// Beschleunigung in m/s²
    #[serde(default = "accel")]
    pub accel: f32,
    /// So viel Platz lassen Ausfallschritte zum Gegner, Meter bei Größe 1
    #[serde(default = "gap")]
    pub gap: f32,
    pub weapon: Option<WeaponDesc>,
    /// Treffbare Stellen: von Knochen, bis Knochen, Radius
    #[serde(default)]
    pub hurt: Vec<(String, String, f32)>,
    /// Fußabdruck: Länge, Breite, Tiefe in Metern
    #[serde(default = "print")]
    pub print: [f32; 3],
}
fn second() -> f32 {
    0.115
}
fn one() -> f32 {
    1.0
}
fn eighty() -> f32 {
    80.0
}
fn accel() -> f32 {
    16.0
}
fn gap() -> f32 {
    0.15
}
fn print() -> [f32; 3] {
    [0.15, 0.062, 0.05]
}
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct WeaponDesc {
    /// Leer: Figur beginnt ohne Waffe
    #[serde(default)]
    pub model: String,
    /// Verschiebung und Drehung in der Hand
    #[serde(default)]
    pub offset: Vec3,
    #[serde(default)]
    pub rot: [f32; 3],
    #[serde(default = "one")]
    pub scale: f32,
    /// Wo die linke Hand bei `two = 1` greift: Abstand zur rechten entlang der Waffe
    #[serde(default = "second")]
    pub second: f32,
    /// Schneide: Anfang und Ende entlang x, Radius
    pub blade: [f32; 3],
}

#[derive(Clone, Debug)]
pub enum Look {
    None,
    At(Vec3),
    Entity(u32),
}
#[derive(Clone, Debug)]
pub struct Attack {
    pub key: u32,
    pub from: Vec3,
    pub to: Vec3,
    pub radius: f32,
    /// Knochen statt Waffe, z. B. für Tritte
    pub bone: Option<usize>,
    pub last: Option<(Vec3, Vec3)>,
    pub done: Vec<u32>,
}
pub struct Char {
    /// Name der Datei in `characters/`
    pub name: String,
    pub desc: Arc<CharDesc>,
    pub clips: Arc<ClipSet>,
    pub anim: Animator,
    /// Gewünschte Geschwindigkeit
    pub want: Vec3,
    pub vel: Vec3,
    pub vy: f32,
    pub yaw: f32,
    pub grounded: bool,
    pub look: Look,
    pub root_scale: f32,
    pub attack: Option<Attack>,
    pub solid: bool,
    pub hurtable: bool,
    pub frozen: bool,
    pub hurt: Vec<(usize, usize, f32)>,
}

pub struct Entity {
    pub id: u32,
    pub name: String,
    pub model: String,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: Vec3,
    pub prev: Mat4,
    pub snow: f32,
    pub glow: f32,
    pub tint: [f32; 4],
    pub paint: Option<Arc<BTreeMap<String, String>>>,
    pub variation: f32,
    pub dissolve: f32,
    pub visible: bool,
    pub wind: bool,
    pub rt: bool,
    /// Ab hier unsichtbar, 0 = nie
    pub far: f32,
    pub tags: Vec<String>,
    pub light: Option<LightDesc>,
    pub fire: Option<FireDesc>,
    pub char: Option<Box<Char>>,
    pub attach: Option<Attach>,
    pub body: Option<Body>,
}
/// Festkörper eines Dings: zieht mit ihm um und lässt sich aus- und wieder einschalten
pub struct Body {
    pub desc: Arc<ColliderDesc>,
    pub mass: f32,
    pub on: bool,
    /// Lage und Größe, für die er gerade steht
    pub at: (Vec3, Quat, Vec3),
}
#[derive(Clone, Debug)]
pub struct Attach {
    pub parent: u32,
    pub to: AttachTo,
    pub local: Mat4,
}
#[derive(Clone, Copy, Debug)]
pub enum AttachTo {
    Root,
    Hand(usize),
    Bone(usize),
}
impl Entity {
    pub fn xform(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rot, self.pos)
    }
}

/// Was in einem Schritt passiert ist. Skripte reagieren darauf.
#[derive(Clone, Debug)]
pub enum Event {
    Anim { entity: u32, name: String, value: f32 },
    Done { entity: u32, clip: String },
    Hit { entity: u32, target: u32, key: u32, pos: Vec3, dir: Vec3 },
    Step { entity: u32, pos: Vec3, force: f32 },
}

#[derive(Clone, Debug, Serialize)]
pub enum AudioCmd {
    Play {
        name: String,
        pos: Option<Vec3>,
        vol: f32,
        pitch: f32,
        range: f32,
    },
    /// Dauerklang unter einem Schlüssel. `vol` = 0 blendet aus.
    Loop {
        key: String,
        name: String,
        vol: f32,
        fade: f32,
        pos: Option<Vec3>,
        range: f32,
    },
    StopAll {
        fade: f32,
    },
}

pub struct World {
    pub entities: Vec<Entity>,
    pub scene: SceneDesc,
    pub scene_name: String,
    pub time: f32,
    pub dt: f32,
    pub cam: Camera,
    pub cut: bool,
    pub shake: f32,
    pub fade: f32,
    pub rng: Rng,
    pub height: Option<Arc<Height>>,
    pub phys: Phys,
    pub fx: Fx,
    pub ui: Ui,
    pub audio: Vec<AudioCmd>,
    pub stamps: Vec<Stamp>,
    pub water: Arc<WaterSet>,
    /// Störungen des Wassers: x, z, Radius, Stärke
    pub drops: Vec<[f32; 4]>,
    pub events: Vec<Event>,
    pub input: Input,
    pub last_down: u16,
    pub time_scale: f32,
    pub hitstop: f32,
    /// Szenenwechsel, den ein Skript angefordert hat
    pub goto: Option<String>,
    pub quit: bool,
    pub store: serde_json::Map<String, serde_json::Value>,
    pub store_dirty: bool,
    pub log: Vec<String>,
    models: HashMap<String, Arc<skald_asset::MeshInfo>>,
    materials: BTreeSet<String>,
    chars: HashMap<String, (Arc<CharDesc>, Arc<ClipSet>, Arc<Rig>)>,
    next: u32,
}

impl World {
    pub fn new(a: &Assets, name: &str, scene: SceneDesc, seed: u64) -> Result<Self> {
        let height = match scene.height.as_deref() {
            Some("") => None,
            Some(n) => Some(a.height_map(n).with_context(|| format!("scenes/{name}.toml, height"))?),
            None => a.height.clone(),
        };
        let c = &scene.camera;
        let cam = Camera {
            pos: c.pos,
            target: c.target,
            fov: c.fov,
            roll: 0.0,
            focus: if c.focus > 0.0 { c.focus } else { c.pos.distance(c.target) },
            aperture: c.aperture,
            see_through: 0.0,
        };
        let mut w = Self {
            entities: vec![],
            scene_name: name.into(),
            time: 0.0,
            dt: 1.0 / 60.0,
            cam,
            cut: true,
            shake: 0.0,
            fade: 1.0,
            rng: Rng(seed),
            height: height.clone(),
            phys: Phys::default(),
            fx: Fx::default(),
            ui: Ui::new(a.font.clone()),
            audio: vec![],
            stamps: vec![],
            water: Arc::new(WaterSet::new(&scene.water)),
            drops: vec![],
            events: vec![],
            input: Input::default(),
            last_down: 0,
            time_scale: 1.0,
            hitstop: 0.0,
            goto: None,
            quit: false,
            store: Default::default(),
            store_dirty: false,
            log: vec![],
            models: a.models.clone(),
            materials: a.materials()?.into_iter().map(|m| m.0).collect(),
            chars: HashMap::new(),
            next: 1,
            scene,
        };
        for n in a.characters()? {
            w.load_char(a, &n)?;
        }
        let h = height;
        if let Some(h) = &h {
            w.phys.terrain(h, 60.0);
        }
        // Dreiecke für Wände, an denen Sehstrahlen und Figuren hängen bleiben, gleichzeitig laden
        let solid: BTreeSet<String> = w
            .scene
            .entity
            .iter()
            .filter(|e| e.collider.as_ref().is_some_and(|c| c.shape == "mesh"))
            .map(|e| e.model.clone())
            .collect();
        solid.par_iter().try_for_each(|m| a.surface(m).map(|_| ()))?;
        for m in &solid {
            w.phys.add_mesh(m, &a.surface(m)?)?;
        }
        for d in w.scene.entity.clone() {
            w.spawn(&d).with_context(|| format!("scenes/{name}.toml, entity '{}'", d.name))?;
        }
        for s in w.scene.scatter.clone() {
            let body = (s.collide > 0.0).then(|| {
                Arc::new(ColliderDesc { shape: "capsule".into(), size: vec![s.collide, 1.2], offset: Vec3::ZERO })
            });
            let mut on = None;
            if !s.on.is_empty() {
                let mut f = crate::scene::Surface::default();
                for e in &w.entities {
                    if !e.model.is_empty()
                        && e.char.is_none()
                        && s.on.iter().any(|n| *n == e.name || *n == e.model || e.tags.contains(n))
                    {
                        f.add(&a.surface(&e.model)?, e.xform(), s.max_slope);
                    }
                }
                on = Some(f);
            }
            for p in s.place(h.as_deref(), on.as_ref()) {
                let id = w.add("", &s.models[p.model]);
                let e = w.entities.last_mut().unwrap();
                (e.pos, e.rot, e.scale, e.snow, e.wind, e.variation, e.rt, e.far) = (
                    p.pos,
                    p.rot,
                    Vec3::splat(p.scale),
                    s.snow * (0.55 + 0.6 * p.variation),
                    s.wind,
                    p.variation,
                    s.rt,
                    s.far * (0.4 + 0.6 * p.variation),
                );
                e.prev = e.xform();
                if let Some(d) = &body {
                    // Steht senkrecht, auch wenn das Ding geneigt ist
                    e.body = Some(Body { desc: d.clone(), mass: 0.0, on: true, at: (e.pos, e.rot, e.scale) });
                    w.phys.fixed(id, d, "", p.pos, Quat::IDENTITY, Vec3::splat(p.scale))?;
                }
            }
        }
        w.phys.step(1.0 / 60.0, |_, _, _| {});
        Ok(w)
    }
    fn load_char(&mut self, a: &Assets, n: &str) -> Result<()> {
        let f = format!("characters/{n}.toml");
        let d: CharDesc = a.toml(&f)?;
        if let Some(body) = &d.body {
            let m = self.models.get(&d.model).with_context(|| format!("{f}: model '{}' is not loaded", d.model))?;
            let rig =
                Arc::new(Rig::creature(&m.bones, body, &d.hair).with_context(|| format!("{f}: model '{}'", d.model))?);
            let clips = Arc::new(ClipSet([(d.idle.clone(), Arc::new(crate::anim::Clip::empty()))].into()));
            self.chars.insert(n.into(), (Arc::new(d), clips, rig));
            return Ok(());
        }
        let file = format!("anims/{}.toml", d.anims);
        let clips = Arc::new(ClipSet::parse(&a.text(&file)?, &file)?);
        ensure!(
            clips.0.contains_key(&d.idle),
            "{f}: the idle clip '{}' is missing in {file}. Available: {:?}",
            d.idle,
            clips.0.keys().collect::<Vec<_>>()
        );
        let m = self.models.get(&d.model).with_context(|| format!("{f}: model '{}' is not loaded", d.model))?;
        let rig = Arc::new(Rig::new(&m.bones).with_context(|| format!("{f}: model '{}'", d.model))?);
        self.chars.insert(n.into(), (Arc::new(d), clips, rig));
        Ok(())
    }
    /// Anderes Netz für ein Ding, etwa die zweite Gestalt eines Gegners. Eine Figur behält Haltung und Bewegung.
    pub fn set_model(&mut self, id: u32, name: &str) -> Result<()> {
        let new = self.models.get(name).with_context(|| {
            format!("The model '{name}' is not loaded. List it under preload in the scene or in game.toml.")
        })?;
        let Some(e) = self.entities.iter_mut().find(|e| e.id == id) else { return Ok(()) };
        if e.char.is_some() {
            let old = self.models.get(&e.model).with_context(|| format!("The model '{}' is not loaded.", e.model))?;
            ensure!(
                old.bones.iter().map(|b| (&b.name, b.parent)).eq(new.bones.iter().map(|b| (&b.name, b.parent))),
                "The model '{name}' has a different skeleton than '{}'. A character can only change to a model with the same bones.",
                e.model
            );
        }
        e.model = name.into();
        Ok(())
    }
    pub fn ground(&self, x: f32, z: f32) -> f32 {
        self.height.as_ref().map_or(0.0, |h| h.at(x, z))
    }
    /// Boden oder Wasserspiegel, was höher liegt
    pub fn surface(&self, x: f32, z: f32) -> f32 {
        self.ground(x, z) + self.depth(x, z)
    }
    /// Wassertiefe über dem Boden, 0 = trocken
    pub fn depth(&self, x: f32, z: f32) -> f32 {
        self.water.at(x, z).map_or(0.0, |w| (w.y - self.ground(x, z)).max(0.0))
    }
    fn add(&mut self, name: &str, model: &str) -> u32 {
        let id = self.new_id();
        self.entities.push(Entity {
            id,
            name: name.into(),
            model: model.into(),
            pos: Vec3::ZERO,
            rot: Quat::IDENTITY,
            scale: Vec3::ONE,
            prev: Mat4::IDENTITY,
            snow: -1.0,
            glow: 0.0,
            tint: [1.0, 1.0, 1.0, 0.0],
            paint: None,
            variation: 0.5,
            dissolve: 0.0,
            visible: true,
            wind: false,
            rt: true,
            far: 0.0,
            tags: vec![],
            light: None,
            fire: None,
            char: None,
            attach: None,
            body: None,
        });
        id
    }
    pub fn spawn(&mut self, d: &EntityDesc) -> Result<u32> {
        let mut pos = d.pos;
        if d.ground {
            pos.y += self.ground(pos.x, pos.z);
        }
        ensure!(
            d.model.is_empty() || self.models.contains_key(&d.model),
            "Model '{}' is not loaded. Add it to preload in game.toml.",
            d.model
        );
        let id = self.add(&d.name, &d.model);
        let i = self.entities.len() - 1;
        if !d.paint.is_empty() {
            let model = d
                .character
                .as_ref()
                .and_then(|c| self.chars.get(c))
                .map_or(&d.model, |c| if d.model.is_empty() { &c.0.model } else { &d.model });
            if let Some(m) = self.models.get(model) {
                for (from, to) in &d.paint {
                    ensure!(
                        m.materials.contains(from),
                        "paint: model '{model}' has no material '{from}'. Available: {:?}",
                        m.materials
                    );
                    ensure!(self.materials.contains(to), "paint: material '{to}' is missing in materials.toml");
                }
            }
            self.entities[i].paint = Some(Arc::new(d.paint.clone()));
        }
        let e = &mut self.entities[i];
        (e.pos, e.rot, e.scale, e.snow, e.glow, e.tint, e.visible, e.wind, e.rt, e.far, e.tags, e.light, e.fire) = (
            pos,
            d.quat(),
            d.scale.vec(),
            d.snow,
            d.glow,
            d.tint,
            d.visible,
            d.wind,
            d.rt,
            d.far,
            d.tags.clone(),
            d.light,
            d.fire,
        );
        if let Some(n) = &d.character {
            let (desc, clips, rig) = self
                .chars
                .get(n)
                .with_context(|| {
                    format!("characters/{n}.toml is missing. Available: {:?}", self.chars.keys().collect::<Vec<_>>())
                })?
                .clone();
            let bone = |b: &str| rig.bone(b).with_context(|| format!("characters/{n}.toml: there is no bone '{b}'"));
            let hurt = desc.hurt.iter().map(|(a, b, r)| Ok((bone(a)?, bone(b)?, *r))).collect::<Result<_>>()?;
            let anim = Animator::new(rig.clone(), clips.0[&desc.idle].clone());
            if e.model.is_empty() {
                e.model = desc.model.clone();
            }
            e.scale *= desc.scale;
            e.char = Some(Box::new(Char {
                name: n.clone(),
                clips,
                anim,
                want: Vec3::ZERO,
                vel: Vec3::ZERO,
                vy: 0.0,
                yaw: d.rot[0],
                grounded: true,
                look: Look::None,
                root_scale: 1.0,
                attack: None,
                solid: true,
                hurtable: true,
                frozen: false,
                hurt,
                desc: desc.clone(),
            }));
            if let Some(w) = &desc.weapon
                && !w.model.is_empty()
            {
                let name = if d.name.is_empty() { String::new() } else { format!("{}_waffe", d.name) };
                let wid = self.spawn(&EntityDesc {
                    name,
                    model: w.model.clone(),
                    glow: 1.0,
                    snow: 0.0,
                    ..Default::default()
                })?;
                self.wield(id, wid);
            }
        }
        let e = &mut self.entities[i];
        e.prev = e.xform();
        if let Some(c) = &d.collider {
            e.body = Some(Body { desc: Arc::new(c.clone()), mass: d.mass, on: false, at: Default::default() });
            self.collider(id, true)?;
        }
        Ok(id)
    }
    /// Festkörper aus- oder einschalten. Er entsteht dort, wo das Ding jetzt ist.
    pub fn collider(&mut self, id: u32, on: bool) -> Result<()> {
        let Some(i) = self.index(id) else { return Ok(()) };
        let e = &mut self.entities[i];
        let Some(b) = &mut e.body else {
            ensure!(!on, "'{}' has no collider", if e.name.is_empty() { &e.model } else { &e.name });
            return Ok(());
        };
        if b.on == on {
            return Ok(());
        }
        (b.on, b.at) = (on, (e.pos, e.rot, e.scale));
        match on {
            false => self.phys.remove(id),
            true if b.mass > 0.0 => self.phys.dynamic(id, &b.desc, e.pos, e.rot, e.scale, b.mass)?,
            true => self.phys.fixed(id, &b.desc, &e.model, e.pos, e.rot, e.scale)?,
        }
        Ok(())
    }
    /// Feste Körper dorthin setzen, wo ihr Ding jetzt steht.
    pub fn place_colliders(&mut self) {
        for e in &mut self.entities {
            let at = (e.pos, e.rot, e.scale);
            if let Some(b) = &mut e.body
                && b.on
                && b.mass <= 0.0
                && b.at != at
            {
                b.at = at;
                self.phys.place(e.id, &b.desc, &e.model, at.0, at.1, at.2);
            }
        }
    }
    /// Gegenstand in die rechte Hand geben.
    pub fn wield(&mut self, who: u32, item: u32) {
        let Some(w) = self.get(who).and_then(|e| e.char.as_ref()).and_then(|c| c.desc.weapon.clone()) else { return };
        let local = Mat4::from_scale_rotation_translation(Vec3::splat(w.scale), quat_deg(w.rot), w.offset);
        if let Some(e) = self.get_mut(item) {
            e.attach = Some(Attach { parent: who, to: AttachTo::Hand(1), local });
        }
    }
    pub fn remove(&mut self, id: u32) {
        self.phys.remove(id);
        self.fx.emitters.retain(|e| e.follow != Some(id) && e.id != id);
        self.entities.retain(|e| e.id != id && e.attach.as_ref().is_none_or(|a| a.parent != id));
    }
    pub fn new_id(&mut self) -> u32 {
        self.next += 1;
        self.next - 1
    }
    pub fn index(&self, id: u32) -> Option<usize> {
        self.entities.binary_search_by_key(&id, |e| e.id).ok()
    }
    pub fn get(&self, id: u32) -> Option<&Entity> {
        self.index(id).map(|i| &self.entities[i])
    }
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Entity> {
        self.index(id).map(|i| &mut self.entities[i])
    }
    pub fn find(&self, name: &str) -> Option<u32> {
        self.entities.iter().find(|e| e.name == name).map(|e| e.id)
    }
    pub fn clip(&self, id: u32, name: &str) -> Result<Arc<Clip>> {
        let c = self.get(id).and_then(|e| e.char.as_ref()).context("only characters can play animations")?;
        c.clips.0.get(name).cloned().with_context(|| {
            format!(
                "Animation '{name}' is missing in anims/{}.toml. Available: {:?}",
                c.desc.anims,
                c.clips.0.keys().collect::<Vec<_>>()
            )
        })
    }
    /// Animationen und Figuren aus den Dateien neu lesen, ohne das Spiel anzuhalten.
    pub fn reload_anims(&mut self, a: &Assets) -> Result<()> {
        let old = std::mem::take(&mut self.chars);
        for n in old.keys() {
            if let Err(e) = self.load_char(a, n) {
                self.chars = old;
                return Err(e);
            }
        }
        for e in &mut self.entities {
            if let Some(c) = &mut e.char
                && let Some((d, s, _)) = self.chars.get(&c.name)
            {
                c.clips = s.clone();
                c.anim.base = s.0[&d.idle].clone();
                c.desc = d.clone();
            }
        }
        Ok(())
    }
    pub fn start_attack(&mut self, id: u32, radius: Option<f32>, bone: Option<&str>) -> Result<u32> {
        let key = self.new_id();
        let e = self.get_mut(id).context("the character no longer exists")?;
        let s = e.scale.x;
        let c = e.char.as_mut().context("only characters can attack")?;
        let (from, to, r, b) = match bone {
            Some(b) => (
                Vec3::ZERO,
                Vec3::ZERO,
                radius.unwrap_or(0.4),
                Some(c.anim.rig.bone(b).with_context(|| format!("there is no bone '{b}'"))?),
            ),
            None => {
                let w = c.desc.weapon.as_ref().context("the character has no weapon")?;
                (
                    w.offset + Vec3::X * w.blade[0] * w.scale,
                    w.offset + Vec3::X * w.blade[1] * w.scale,
                    radius.unwrap_or(w.blade[2]) * s,
                    None,
                )
            }
        };
        c.attack = Some(Attack { key, from, to, radius: r, bone: b, last: None, done: vec![id] });
        Ok(key)
    }
    pub fn shake(&mut self, a: f32) {
        self.shake = (self.shake + a).min(1.4);
    }
    pub fn pressed(&self, bit: u16) -> bool {
        self.input.down & bit != 0 && self.last_down & bit == 0
    }
    /// Klinge einer Figur in der Welt: Anfang und Spitze
    pub fn blade(&self, id: u32) -> Option<(Vec3, Vec3)> {
        let e = self.get(id)?;
        let c = e.char.as_ref()?;
        let w = c.desc.weapon.as_ref()?;
        let m = c.anim.weapon[1] * Mat4::from_scale(e.scale);
        Some((
            m.transform_point3(w.offset + Vec3::X * w.blade[0] * w.scale),
            m.transform_point3(w.offset + Vec3::X * w.blade[1] * w.scale),
        ))
    }

    /// Bild beschreiben. `slot` liefert zu Figuren die Nummer ihres verformbaren Netzes.
    pub fn view(&self, mesh: &HashMap<String, u32>, slot: &HashMap<u32, u32>) -> View {
        let env = self.scene.env.clone();
        let mut cam = self.cam;
        if self.shake > 0.0 {
            let (t, a) = (self.time * 31.0 + self.shake * 9.0, self.shake * self.shake);
            let n = |k: f32| (t * k).sin() * 0.6 + (t * k * 1.73 + k).sin() * 0.4;
            cam.target += Vec3::new(n(1.0), n(1.31), n(0.83)) * a * 0.10;
            cam.pos += Vec3::new(n(0.7), n(1.17), n(1.05)) * a * 0.035;
            cam.roll += n(0.9) * a * 1.1;
        }
        let mut v = View {
            cam,
            time: self.time,
            dt: self.dt.max(1e-4),
            fade: self.fade,
            cut: self.cut,
            particles: self.fx.view(),
            ribbons: self.fx.ribbons(cam.pos, &|x, z| self.surface(x, z)),
            stamps: self.stamps.clone(),
            ui: self.ui.items.clone(),
            water: self.water.clone(),
            drops: self.drops.clone(),
            mists: self
                .scene
                .mist
                .iter()
                .map(|m| MistGpu {
                    pos: m.pos.into(),
                    density: m.density,
                    size: m.size.max(Vec3::splat(0.1)).into(),
                    rise: m.rise,
                })
                .collect(),
            ..Default::default()
        };
        let mut light = |p: Vec3, c: [f32; 3], pw: f32, r: f32, range: f32| {
            v.lights.push(LightGpu {
                pos: p.into(),
                radius: r,
                color: c.map(|k| k * pw),
                range,
                dir: [0.0; 3],
                cone: 0.0,
            })
        };
        let on = self
            .entities
            .iter()
            .filter(|e| e.visible)
            .filter_map(|e| e.fire.map(|f| (FireDesc { pos: e.pos + e.rot * f.pos, ..f }, e.id as f32)));
        for (f, k) in self.scene.fire.iter().map(|f| (*f, 0.0)).chain(on) {
            if f.power <= 0.0 || f.scale <= 0.0 {
                continue;
            }
            let t = self.time + k * 1.7;
            let fl = 0.86 + 0.09 * (t * 11.3).sin() * (t * 7.1).cos() + 0.05 * (t * 23.7 + (t * 3.1).sin() * 2.0).sin();
            let w = Vec3::new((t * 5.3).sin() * 0.03, (t * 6.7).sin() * 0.04, (t * 4.9).cos() * 0.03);
            light(
                f.pos + Vec3::new(0.0, 0.42, 0.0) * f.scale + w,
                if f.tint == [1.0; 3] { [1.0, 0.42, 0.12] } else { f.tint },
                f.power * fl,
                0.20 * f.scale,
                24.0,
            );
            v.fires.push([
                f.pos.x,
                f.pos.y,
                f.pos.z,
                f.scale,
                f.tint[0],
                f.tint[1],
                f.tint[2],
                (f.power / 6.0).min(1.0),
            ]);
        }
        let flicker = |l: &LightDesc, k: f32| {
            1.0 + l.flicker * ((self.time * 11.0 + k).sin() * 0.6 + (self.time * 23.0 + k * 2.0).sin() * 0.4)
        };
        for l in &self.scene.light {
            light(l.pos, l.color, l.power * flicker(l, l.pos.x), l.radius, l.range);
        }
        for (p, c, pw, range) in self.fx.lights() {
            light(p, c, pw, 0.15, range);
        }
        for e in &self.entities {
            if let Some(l) = &e.light
                && e.visible
                && l.power > 0.0
            {
                light(e.pos + e.rot * l.pos, l.color, l.power * flicker(l, e.id as f32), l.radius, l.range);
            }
        }
        for e in &self.entities {
            let Some(&m) = mesh.get(&e.model) else { continue };
            let gone = if e.far > 0.0 { e.pos.distance(self.cam.pos) / e.far } else { 0.0 };
            if gone >= 1.0 {
                continue;
            }
            if !e.visible
                || e.dissolve >= 1.0
                || e.attach.as_ref().is_some_and(|a| self.get(a.parent).is_none_or(|p| !p.visible))
            {
                continue;
            }
            let skinned = if e.char.is_some() {
                let Some(s) = slot.get(&e.id) else { continue };
                Some(*s)
            } else {
                None
            };
            let mut i = Instance::new(m, if skinned.is_some() { Mat4::IDENTITY } else { e.xform() });
            (i.snow, i.glow, i.tint, i.variation, i.dissolve, i.rt) =
                (if e.snow < 0.0 { env.snow_cover } else { e.snow }, e.glow, e.tint, e.variation, e.dissolve, e.rt);
            i.skinned = skinned;
            if gone > 0.8 && !e.rt {
                // Kurz vor der Grenze schrumpfen, sonst springt es ins Bild
                i.xform *= Mat4::from_scale(Vec3::splat((1.0 - gone) * 5.0));
            }
            i.paint = e.paint.clone();
            if skinned.is_none() {
                i.prev = e.prev;
            } else {
                i.origin = Some((e.pos, e.scale.x));
                if let Some(c) = e.char.as_ref().filter(|c| c.anim.rig.free.is_some()) {
                    i.body = c.anim.global.iter().map(|g| g.1).collect();
                    i.lod_bias = 1.6;
                }
            }
            if e.wind {
                i.flags |= I_WIND;
                if self.models.get(&e.model).is_some_and(|m| m.cards) {
                    i.lod_bias = 0.45; // Laub verzeiht grobe Stufen, und es ist überall
                }
            }
            if self.models.get(&e.model).is_some_and(|m| m.materials.first().is_some_and(|m| m == "terrain")) {
                i.flags |= skald_render::I_TERRAIN;
                i.lod_bias = 2.0;
            }
            v.instances.push(i);
        }
        for e in self.entities.iter().filter(|e| e.visible) {
            let Some(c) = &e.char else { continue };
            if c.anim.rig.free.is_none() {
                v.treads.push(Tread {
                    pos: e.pos.into(),
                    radius: 0.30 + c.desc.radius * 1.4 * e.scale.x,
                    vel: c.vel.into(),
                    gust: 0.0,
                });
            } else if c.anim.line.at.len() > 3 {
                // Große Leiber ziehen Luft mit: drei Stellen vom Hals zum Schwanz
                let (at, v0) = (&c.anim.line.at, c.vel.length());
                for k in [1, at.len() / 3, at.len() * 2 / 3] {
                    v.treads.push(Tread {
                        pos: at[k].into(),
                        radius: 9.0 + 3.0 * c.desc.radius * e.scale.x,
                        vel: ((at[k - 1] - at[k]).normalize_or_zero() * v0).into(),
                        gust: (v0 / 25.0).min(2.5),
                    });
                }
            }
        }
        v.env = env;
        v
    }

    /// Zustand als JSON, für `skald query` und Tests.
    pub fn query(&self, filter: &str) -> serde_json::Value {
        let r = |v: Vec3| [v.x, v.y, v.z].map(|x| (x as f64 * 1000.0).round() / 1000.0);
        let e: Vec<_> = self
            .entities
            .iter()
            .filter(|e| !e.name.is_empty() && (filter.is_empty() || e.name.contains(filter) || e.model.contains(filter) || e.tags.iter().any(|t| t == filter)))
            .map(|e| {
                let mut j = serde_json::json!({"id": e.id, "name": e.name, "model": e.model, "pos": r(e.pos), "visible": e.visible, "distance": (e.pos.distance(self.cam.pos) as f64 * 100.0).round() / 100.0});
                if let Some(c) = &e.char {
                    j["yaw"] = c.yaw.rem_euclid(360.0).round().into();
                    j["velocity"] = serde_json::json!(r(c.vel));
                    j["animation"] = c.anim.current().map(|(n, t, l)| serde_json::json!({"name": n, "t": t, "length": l})).unwrap_or("idle".into());
                    j["attacking"] = c.attack.is_some().into();
                }
                if e.dissolve > 0.0 {
                    j["dissolve"] = e.dissolve.into();
                }
                j
            })
            .collect();
        let (b, c) = self.phys.count();
        serde_json::json!({
            "scene": self.scene_name, "time": self.time, "camera": {"pos": r(self.cam.pos), "target": r(self.cam.target), "fov": self.cam.fov}, "fade": self.fade,
            "entities": e, "counts": {"entities": self.entities.len(), "particles": self.fx.count(), "bodies": b, "colliders": c}, "store": self.store,
        })
    }
}
