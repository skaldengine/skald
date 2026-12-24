//! Figuren: ihre Datei in `characters/`, ihr Zustand in der Welt. Geladen werden sie in `kind.rs`.
mod act;
pub use act::{Chosen, Task};

use super::{HitDesc, Mount, Stance, Tie, Tied, World};
use crate::{
    anim::{ActDesc, Acts, Animator, BeastDesc, Clip, ClipSet, LifeDesc, RagdollDesc, SeatDesc},
    face::Face,
    traverse::{Marks, Travel},
};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde::Deserialize;
use skald_body::{cloth::ClothDesc, spring::SpringDesc};
use std::{collections::BTreeMap, sync::Arc};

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
    /// Sattel auf einem Körper mit `body`, etwa einem Drachen. Tiere mit Beinen haben ihn in `[beast.seat]`
    pub seat: Option<SeatDesc>,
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
    /// Treffbare Stellen
    #[serde(default)]
    pub hurt: Vec<Spot>,
    /// So viel weiter weg als andere wird sie noch genau gerechnet
    #[serde(default = "one")]
    pub detail: f32,
    /// Wie Umhang, Rock und Haare fallen: `[cloth.cape]` für die Knochen `cape_…`
    #[serde(default)]
    pub cloth: BTreeMap<String, ClothDesc>,
    /// Knochen, die nachfedern: `[spring.hair]`
    #[serde(default)]
    pub spring: BTreeMap<String, SpringDesc>,
    /// Wie tief sie nach dem Rennen keucht, 0 = atmet nicht
    #[serde(default = "one")]
    pub breath: f32,
    /// Gewicht, Blick voraus, wie man ihr Müdigkeit und Wunden ansieht
    #[serde(default)]
    pub life: LifeDesc,
    /// Wie sie auf Treffer reagiert
    #[serde(default)]
    pub hit: HitDesc,
    /// Was sie zerbricht, mit einem Angriff und im Rennen
    #[serde(default)]
    pub smash: crate::tick::SmashDesc,
    /// Was sie auf mehrere Arten kann, und mit welchen Animationen: `[act.dodge]`
    #[serde(default)]
    pub act: BTreeMap<String, ActDesc>,
    /// Wie sie fällt und wieder aufsteht
    #[serde(default)]
    pub ragdoll: RagdollDesc,
    /// Fußabdruck: Länge, Breite, Tiefe in Metern
    #[serde(default = "print")]
    pub print: [f32; 3],
}
/// Treffbare Stelle: von Knochen, bis Knochen, Radius, Name der Zone (leer: folgt aus dem zweiten Knochen)
#[derive(Clone, Deserialize, Debug)]
pub struct Spot(pub String, pub String, pub f32, #[serde(default)] pub String);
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
    /// So weit schließen sich die Finger um den Griff, 0,35 = locker, 1 = Faust. Fehlt es, wird der Griff gemessen.
    /// Nur für Hände mit einzelnen Fingern
    #[serde(default)]
    pub fist: Option<f32>,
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
#[derive(Clone)]
pub struct Char {
    /// Name der Datei in `characters/`
    pub name: String,
    pub desc: Arc<CharDesc>,
    pub clips: Arc<ClipSet>,
    pub acts: Arc<Acts>,
    pub last_act: Option<Chosen>,
    pub anim: Animator,
    /// Gewünschte Geschwindigkeit
    pub want: Vec3,
    pub vel: Vec3,
    pub vy: f32,
    /// Fallbeschleunigung, m/s²
    pub gravity: f32,
    /// Höhe des Umrisses als Anteil: Wer sich duckt, passt unter mehr hindurch
    pub low: f32,
    /// Wie schnell sie zu `want` kommt, m/s². Zuerst der Wert aus der Datei
    pub accel: f32,
    pub yaw: f32,
    /// Blickrichtung, zu der ein Skript sie in diesem Bild dreht
    pub heading: Option<f32>,
    pub grounded: bool,
    pub stance: Stance,
    pub look: Look,
    /// Hände und Waffe, die einem Ding folgen
    pub ties: Vec<Tie>,
    /// So lange taumelt sie noch, Sekunden
    pub reel: f32,
    /// Mit dieser Figur tut sie gerade etwas zusammen, 0 = mit keiner
    pub pair: u32,
    pub root_scale: f32,
    pub attack: Option<Attack>,
    /// Stößt an Wände und an andere
    pub solid: bool,
    /// Nur ohne `solid`: Auch was unter ihren Füßen liegt, trägt sie nicht, nur das Gelände
    pub sinks: bool,
    pub hurtable: bool,
    pub frozen: bool,
    pub hurt: Vec<(usize, usize, f32)>,
    /// Nur solange sie fällt, liegt oder ein Glied nachgibt
    pub doll: Option<Box<super::Doll>>,
    /// Fehlende Kraft je Teil des Körpers, leer = alle gesund
    pub slack: Vec<f32>,
    /// Klettern, springen, schwimmen: nur wenn ein Skript es verlangt
    pub travel: Option<Box<Travel>>,
    pub marks: Marks,
    /// Waffe auf dem Rücken statt in der Hand, 0..1
    pub stow: f32,
    /// Sitzt auf einem Tier oder in einem Ding
    pub mount: Option<Mount>,
    pub face: Option<Box<Face>>,
    /// Weg dieses Bildes, wenn ihn das Netz bestimmt
    pub led: Option<crate::tick::Led>,
    /// So weit neben `pos` ist der Körper zu sehen, solange eine Berichtigung des Servers ausklingt
    pub slip: Vec3,
}

impl Char {
    pub const GRAVITY: f32 = 19.0;
    /// Nichts mehr halten und auf nichts mehr zielen, was sich bewegt
    pub(super) fn let_go(&mut self) {
        self.pair = 0;
        for t in std::mem::take(&mut self.ties) {
            match t.what {
                Tied::Hand(k) => self.anim.motion().reach(k, None, 0.2),
                Tied::Aim => self.anim.drop_aim(0.2),
            }
        }
    }
    /// Nach einem nahtlosen Szenenwechsel: alles Gemerkte an den neuen Ort. Nummern anderer Dinge gelten dort nicht mehr.
    pub(super) fn shift(&mut self, by: Vec3) {
        self.anim.shift(by);
        self.stance.shift(by);
        self.stance.on = 0;
        self.attack = None;
        self.let_go();
        // Die Körper ihrer Glieder bleiben in der alten Welt
        self.doll = None;
        self.anim.worn = false;
        if let Some(t) = &mut self.travel {
            t.shift(by);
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

impl World {
    /// Anderes Netz für ein Ding, etwa die zweite Gestalt eines Gegners. Eine Figur behält Haltung und Bewegung.
    pub fn set_model(&mut self, id: u32, name: &str) -> Result<()> {
        let new = self.models.get(name).with_context(|| {
            format!("The model '{name}' is not loaded. List it under preload in the scene or in game.toml.")
        })?;
        let Some(i) = self.index(id) else { return Ok(()) };
        let e = &mut self.entities[i];
        if e.char.is_some() {
            let old = self.models.get(&e.model).with_context(|| format!("The model '{}' is not loaded.", e.model))?;
            ensure!(
                old.bones.iter().map(|b| (&b.name, b.parent)).eq(new.bones.iter().map(|b| (&b.name, b.parent))),
                "The model '{name}' has a different skeleton than '{}'. A character can only change to a model with the same bones.",
                e.model
            );
        }
        if e.model != name {
            // Die Risse gehören zu den Bindungen des alten, und sein Umhang zu seinem Netz. Hat das neue einen, zieht die
            // Figur ihn noch in diesem Bild an
            self.wrecks.dents.remove(&id);
            if e.char.is_some() {
                self.cloths.list.remove(&id);
            }
        }
        e.model = name.into();
        // Hülle und Dreiecke gehören zum Modell
        if let Some(b) = e.body.as_ref().filter(|b| b.on && b.mass <= 0.0)
            && matches!(&b.desc.shape[..], "hull" | "mesh")
        {
            self.phys.place(id, &b.desc, name, b.at.0, b.at.1, b.at.2);
        }
        Ok(())
    }
    pub fn clip(&self, id: u32, name: &str) -> Result<Arc<Clip>> {
        let c = self.get(id).and_then(|e| e.char.as_ref()).context("only characters can play animations")?;
        // Ein Mitspieler klettert mit den eingebauten Haltungen
        crate::traverse::pose(&c.clips, name).with_context(|| {
            format!(
                "Animation '{name}' is missing in anims/{}.toml. Available: {:?}",
                c.desc.anims,
                c.clips.0.keys().collect::<Vec<_>>()
            )
        })
    }
}
