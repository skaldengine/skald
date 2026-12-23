//! `playtest.toml` im Spielordner: was der Testspieler wissen darf und wohin er soll. Alles darin ist freiwillig.
use super::finding::{Finding, Kind};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde::Deserialize;
use skald_core::{assets::Assets, script::Script};
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Plan {
    /// Name der Figur des Spielers. Ohne Angabe wird sie erraten
    pub hero: Option<String>,
    /// Namen oder Tags der Gegner. Dazu kommt von selbst, wer den Helden getroffen hat
    pub enemies: Vec<String>,
    /// So nah muss er für einen Hieb heran, Meter
    pub reach: Option<f32>,
    pub aim: Aiming,
    pub probe: Probe,
    pub limits: Limits,
    pub goal: Vec<Goal>,
    pub known: Vec<Known>,
    /// Luau: das Spiel ist gewonnen
    pub won: Option<String>,
    /// Name → Luau mit `x`, für `--vary`. Gibt es `true` zurück, hat es gewirkt, sonst kommt es später noch einmal dran
    pub vary: BTreeMap<String, String>,
}
/// Womit gezielt wird: mit der Kamera, oder mit Zeiger und rechtem Stick auf dem Bild
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Aiming {
    #[default]
    Camera,
    Pointer,
}
/// Luau-Ausdrücke, die der Testspieler abliest wie ein Mensch die Anzeige
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Probe {
    /// Leben des Helden, und wie viel er höchstens hat
    pub hp: Option<String>,
    pub max: Option<String>,
    /// Leben des Gegners
    pub foe: Option<String>,
    /// Wird gerade gekämpft? Ohne Angabe: sobald ein Gegner nah ist
    pub fight: Option<String>,
    /// Ausdauer, 0 bis 1. Wer sie sieht, hebt sich etwas zum Ausweichen auf
    pub stamina: Option<String>,
    /// Steht der Held in etwas, das nur das Skript kennt? Die Richtung hinaus, `true` zum Ausweichen oder nil
    pub danger: Option<String>,
}
/// Ab wann etwas ein Befund ist
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    /// Meter Sturz
    pub fall: f32,
    /// Sekunden ohne Fortkommen, obwohl er laufen will
    pub stuck: f32,
    /// Sekunden, in denen keine Taste etwas bewirkt
    pub numb: f32,
    /// Sekunden, in denen nichts geschieht
    pub quiet: f32,
    /// Sekunden mit der Kamera in der Wand
    pub camera: f32,
    /// Sekunden, die der Angreifer vor seinem Treffer nicht zu sehen war
    pub unseen: f32,
    /// Tode an derselben Stelle in einem Lauf
    pub deaths: u32,
}
impl Default for Limits {
    fn default() -> Self {
        Self { fall: 6.0, stuck: 5.0, numb: 45.0, quiet: 90.0, camera: 0.6, unseen: 0.7, deaths: 5 }
    }
}
/// Ein Befund, der so sein darf. Er steht im Bericht, zählt aber nicht als Fehler
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Known {
    pub kind: Kind,
    pub scene: String,
    pub at: [f32; 3],
    #[serde(default = "around")]
    pub radius: f32,
    pub why: String,
    /// Muss gefunden werden: so prüft eine Szene mit absichtlichen Fehlern den Testspieler selbst
    #[serde(default)]
    pub must: bool,
}
fn around() -> f32 {
    6.0
}
impl Known {
    pub fn is(&self, f: &Finding) -> bool {
        self.kind == f.kind && self.scene == f.scene && f.at.distance(self.at.into()) < self.radius
    }
}
/// Ein Ziel. Sie gelten der Reihe nach, jede Szene hat ihre eigenen
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Goal {
    pub name: String,
    /// Szene, ohne Angabe die erste des Spiels
    pub scene: Option<String>,
    /// Stelle, Name eines Dings oder Luau, das einen Vektor, ein Ding oder nil ergibt
    pub at: Option<[f32; 3]>,
    pub entity: Option<String>,
    pub code: Option<String>,
    pub radius: Option<f32>,
    /// Handlung, die er dort ausführt
    #[serde(rename = "do")]
    pub act: Option<String>,
    /// Luau: erreicht. Ohne Angabe genügt es, dort gewesen zu sein
    pub done: Option<String>,
    /// So viele Sekunden darf es höchstens dauern
    pub within: Option<f32>,
    /// Nur neugierige Spieler gehen hin
    pub optional: bool,
    /// Der Weg geht nicht zu Fuß: klettern, schwimmen, reiten. Dann wird nicht gemeldet, dass keiner hinführt
    pub feet: Option<bool>,
}

impl Plan {
    pub fn load(a: &Assets) -> Result<Self> {
        let p: Self = if a.has("playtest.toml") { a.toml("playtest.toml")? } else { Self::default() };
        for (i, g) in p.goal.iter().enumerate() {
            let ways = [g.at.is_some(), g.entity.is_some(), g.code.is_some()].iter().filter(|x| **x).count();
            ensure!(!g.name.is_empty(), "playtest.toml: [[goal]] number {} has no name", i + 1);
            ensure!(ways == 1, "playtest.toml: goal '{}' needs exactly one of at, entity and code", g.name);
            if let Some(s) = &g.scene {
                ensure!(a.has(&format!("scenes/{s}.toml")), "playtest.toml: goal '{}': no scene '{s}'", g.name);
            }
        }
        Ok(p)
    }
}
impl Goal {
    /// Wo es gerade liegt. `None`: noch nicht da
    pub fn place(&self, s: &Script) -> Result<Option<Vec3>> {
        if let Some(p) = self.at {
            return Ok(Some(p.into()));
        }
        let code = match (&self.entity, &self.code) {
            (Some(n), _) => format!("return world:find({n:?})"),
            (_, Some(c)) => c.clone(),
            _ => return Ok(None),
        };
        let v = s.ask(&code).with_context(|| format!("playtest.toml: goal '{}'", self.name))?;
        Ok(serde_json::from_value::<[f32; 3]>(v).ok().map(Vec3::from))
    }
    pub fn radius(&self) -> f32 {
        self.radius.unwrap_or(1.4)
    }
}
