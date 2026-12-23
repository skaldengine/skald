//! Figuren: ihre Datei in `characters/`, ihr Zustand in der Welt und das Laden ihrer Animationen.
use super::{Stance, World};
use crate::{
    anim::{Animator, BeastDesc, Clip, ClipSet, DollPlan, RagdollDesc, Rig, motion::Moves, parse_beast},
    assets::Assets,
    face::{Controls, Face, FaceDesc, FaceKind},
    traverse::{Marks, Travel},
};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde::Deserialize;
use skald_asset::MeshInfo;
use std::sync::Arc;

/// Figur aus `characters/<name>.toml`
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct CharDesc {
    pub model: String,
    /// Datei in `anims/`, bei Körpern mit `body` überflüssig
    #[serde(default)]
    pub anims: String,
    /// Datei in `moves/`: wie sie sich mit aufgenommenen Bewegungen fortbewegt. Ohne sie läuft der errechnete Gang
    pub moves: Option<String>,
    /// Grundhaltung
    #[serde(default)]
    pub idle: String,
    /// Datei in `faces/`. Ohne Angabe bekommt ein Modell mit Formzielen das eingebaute Gesicht
    pub face: Option<String>,
    /// Kein Mensch: Name der Knochenkette vom Hals zum Schwanz. Der Körper folgt dann der Linie aus `e:body(punkte)`
    pub body: Option<String>,
    /// Ketten, die von selbst nachwehen, z. B. ["whisker_l", "mane"]
    #[serde(default)]
    pub hair: Vec<String>,
    /// Tier mit Beinen: läuft in Gangarten, `anims` enthält dann Haltungen für Tiere
    pub beast: Option<BeastDesc>,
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
    /// So hohe Stufen steigt sie im Gehen, Meter bei Größe 1
    #[serde(default = "step")]
    pub step: f32,
    /// Steiler als so viele Grad ist kein Boden, sondern eine Wand, von der sie abrutscht
    #[serde(default = "slope")]
    pub slope: f32,
    /// So stark stemmt sie sich gegen lose Dinge, N
    #[serde(default = "push")]
    pub push: f32,
    pub weapon: Option<WeaponDesc>,
    /// Treffbare Stellen: von Knochen, bis Knochen, Radius
    #[serde(default)]
    pub hurt: Vec<(String, String, f32)>,
    /// Wie sie fällt und wieder aufsteht
    #[serde(default)]
    pub ragdoll: RagdollDesc,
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
fn step() -> f32 {
    0.35
}
fn push() -> f32 {
    450.0
}
fn slope() -> f32 {
    50.0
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
    /// Blickrichtung, zu der ein Skript sie in diesem Bild dreht
    pub heading: Option<f32>,
    pub grounded: bool,
    pub stance: Stance,
    pub look: Look,
    pub root_scale: f32,
    pub attack: Option<Attack>,
    pub solid: bool,
    pub hurtable: bool,
    pub frozen: bool,
    pub hurt: Vec<(usize, usize, f32)>,
    /// Nur solange sie fällt, liegt oder ein Glied nachgibt
    pub doll: Option<Box<super::Doll>>,
    /// Klettern, springen, schwimmen: nur wenn ein Skript es verlangt
    pub travel: Option<Box<Travel>>,
    pub marks: Marks,
    /// Waffe auf dem Rücken statt in der Hand, 0..1
    pub stow: f32,
    /// Sitzt auf einem Tier
    pub mount: Option<Mount>,
    pub face: Option<Box<Face>>,
}
/// Aufsteigen, reiten, absteigen
#[derive(Clone, Copy, Debug)]
pub struct Mount {
    /// Das Tier
    pub on: u32,
    /// 0 = steht daneben, 1 = sitzt. `rate`: Änderung je Sekunde, beim Absteigen negativ
    pub k: f32,
    pub rate: f32,
    /// Auf- und Absteigen: −1 links, 1 rechts
    pub side: f32,
    /// Standort neben dem Tier in dessen Achsen und die Drehung gegen das Tier in Grad
    pub from: Vec3,
    pub turn: f32,
    /// Beim Absteigen: wo er landet
    pub place: Option<Vec3>,
}

impl Char {
    /// Nach einem nahtlosen Szenenwechsel: alles Gemerkte an den neuen Ort. Nummern anderer Dinge gelten dort nicht mehr.
    pub(super) fn shift(&mut self, by: Vec3) {
        self.anim.shift(by);
        self.stance.shift(by);
        self.stance.on = 0;
        self.attack = None;
        // Die Körper ihrer Glieder bleiben in der alten Welt
        self.doll = None;
        self.anim.worn = false;
        if let Some(t) = &mut self.travel {
            t.release();
        }
        if let Some(p) = self.mount.as_mut().and_then(|m| m.place.as_mut()) {
            *p += by;
        }
        self.look = match self.look {
            Look::At(p) => Look::At(p + by),
            _ => Look::None,
        };
    }
}

/// Geladene Figur: Beschreibung, Animationen, Skelett
#[derive(Clone)]
pub(super) struct Kind {
    pub desc: Arc<CharDesc>,
    pub clips: Arc<ClipSet>,
    pub rig: Arc<Rig>,
    /// Bauplan zum Umfallen
    pub doll: Arc<DollPlan>,
    pub moves: Option<Arc<Moves>>,
    pub face: Option<Arc<FaceKind>>,
}
impl CharDesc {
    /// Suchtabellen aller Figuren bauen, die noch fehlen. Danach liegen sie im Cache
    pub fn cook_moves(a: &Assets) -> Result<()> {
        for n in a.list("characters", "toml") {
            let f = format!("characters/{n}.toml");
            let d: Self = a.toml(&f)?;
            if let Some(m) = &d.moves {
                Moves::load(a, m, &d.clips(a, &f)?).with_context(|| f.clone())?;
            }
        }
        Ok(())
    }
    /// Gesicht dieser Figur, falls ihr Modell oder ihre Datei eines verlangt
    fn face(&self, a: &Assets, m: &MeshInfo) -> Result<Option<Arc<FaceKind>>> {
        if self.face.is_none() && m.morph.is_none() {
            return Ok(None);
        }
        let file = self.face.as_ref().map(|n| format!("faces/{n}.toml"));
        let own = file.as_ref().map(|f| a.text(f)).transpose()?.unwrap_or_default();
        let names = m.morph.iter().flat_map(|m| &m.targets).map(|t| t.name.as_str());
        let kind = FaceDesc::parse(&own).and_then(|d| FaceKind::new(d, Controls::new(names)));
        let at = || file.unwrap_or_else(|| "the built-in face".into());
        Ok(Some(Arc::new(kind.with_context(at)?)))
    }
    /// Animationen dieser Figur. `f` ist ihre Datei, für Meldungen.
    fn clips(&self, a: &Assets, f: &str) -> Result<ClipSet> {
        if self.body.is_some() {
            return Ok(ClipSet([(self.idle.clone(), Arc::new(Clip::empty()))].into()));
        }
        let file = format!("anims/{}.toml", self.anims);
        if self.beast.is_some() && self.anims.is_empty() {
            return Ok(ClipSet([(self.idle.clone(), Arc::new(Clip::empty()))].into()));
        }
        let text = a.text(&file)?;
        let clips =
            if self.beast.is_some() { parse_beast(&text, &file)? } else { ClipSet::parse(&text, &file, &a.libs)? };
        ensure!(
            clips.0.contains_key(&self.idle),
            "{f}: the idle clip '{}' is missing in {file}. Available: {:?}",
            self.idle,
            clips.0.keys().collect::<Vec<_>>()
        );
        Ok(clips)
    }
}

impl World {
    pub(super) fn load_char(&mut self, a: &Assets, n: &str) -> Result<()> {
        let f = format!("characters/{n}.toml");
        let d: CharDesc = a.toml(&f)?;
        ensure!((0.0..=89.0).contains(&d.slope), "{f}: slope is an angle from 0 to 89 degrees");
        let clips = d.clips(a, &f)?;
        let m = self.models.get(&d.model).with_context(|| format!("{f}: model '{}' is not loaded", d.model))?;
        ensure!(d.body.is_none() || d.beast.is_none(), "{f}: a character has either body or [beast], not both");
        let rig = match (&d.body, &d.beast) {
            (Some(body), _) => Rig::creature(&m.bones, body, &d.hair),
            (_, Some(b)) => Rig::beast(&m.bones, b, &d.hair),
            _ => Rig::new(&m.bones),
        }
        .with_context(|| format!("{f}: model '{}'", d.model))?;
        let girth = a.girth(&d.model, &rig)?;
        let doll = Arc::new(DollPlan::new(&rig, &d.ragdoll, &girth).with_context(|| f.clone())?);
        let moves = d.moves.as_ref().map(|m| Moves::load(a, m, &clips).with_context(|| f.clone())).transpose()?;
        ensure!(moves.is_none() || rig.free.is_none(), "{f}: moves needs a human skeleton");
        let (face, moves) = (d.face(a, m)?, moves.map(Arc::new));
        let kind = Kind { desc: Arc::new(d), clips: Arc::new(clips), rig: Arc::new(rig), moves, face, doll };
        self.chars.insert(n.into(), kind);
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
    /// Animationen und Figuren aus den Dateien neu lesen, ohne das Spiel anzuhalten.
    pub fn reload_anims(&mut self, a: &Assets) -> Result<()> {
        a.libs.forget();
        let old = std::mem::take(&mut self.chars);
        for n in old.keys() {
            if let Err(e) = self.load_char(a, n) {
                self.chars = old;
                return Err(e);
            }
        }
        for e in &mut self.entities {
            if let Some(c) = &mut e.char
                && let Some(k) = self.chars.get(&c.name)
            {
                c.clips = k.clips.clone();
                c.anim.base = k.clips.0[&k.desc.idle].clone();
                c.desc = k.desc.clone();
                if let Some(m) = &k.moves {
                    c.anim.set_source(Some(m.start()), 0.2);
                }
                c.face.iter_mut().zip(&k.face).for_each(|(f, k)| f.renew(k.clone()));
            }
        }
        Ok(())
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
}
