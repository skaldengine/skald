//! `[sound]`: wie eine Szene klingt. Raumklang aus der Geometrie, Klangquellen, Grundgeräusche, Durchgänge.
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Nur solange jeder dieser Werte (`audio:set`) zwischen seinen Grenzen liegt. [20, 6] geht über Mitternacht
pub type When = BTreeMap<String, [f32; 2]>;

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SceneSound {
    /// Hall, Echos und Hindernisse aus den Kollisionskörpern der Szene berechnen
    pub space: bool,
    /// Stärke des Halls und der einzelnen Echos, 1 = wie berechnet
    pub reverb: f32,
    pub echo: f32,
    /// Oberfläche des Geländes
    pub ground: String,
    /// Oberfläche von Dingen, deren Material keiner bekannten Oberfläche gleicht
    pub walls: String,
    /// Wege, die je Bild verfolgt werden
    pub rays: usize,
    /// Bewegliche Dinge schlagen auf, rollen und rutschen hörbar
    pub bodies: bool,
    pub emitter: Vec<EmitterDesc>,
    pub ambience: Vec<AmbienceDesc>,
    pub portal: Vec<PortalDesc>,
}
impl Default for SceneSound {
    fn default() -> Self {
        Self {
            space: false,
            reverb: 1.0,
            echo: 1.0,
            ground: "earth".into(),
            walls: "stone".into(),
            rays: 12,
            bodies: false,
            emitter: vec![],
            ambience: vec![],
            portal: vec![],
        }
    }
}
/// Eine Quelle: ein Punkt, eine Kugel, eine Linie (Fluss) oder ein Quader (Wasserfall, Baumkronen)
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct EmitterDesc {
    pub name: String,
    pub sound: String,
    pub pos: Vec3,
    /// An jedem Ding mit diesem Namen, Modell oder Tag, `pos` ist dann der Abstand zu ihm
    pub on: String,
    pub path: Vec<Vec3>,
    /// Kanten eines Quaders um `pos`
    #[serde(rename = "box")]
    pub cube: Vec3,
    /// Drehung des Quaders um y in Grad
    pub yaw: f32,
    pub vol: f32,
    pub pitch: f32,
    pub range: Option<f32>,
    pub size: Option<f32>,
    pub values: Option<[f32; 4]>,
    /// Einzeln in zufälligen Abständen statt ohne Pause: kürzester und längster in Sekunden
    pub every: Option<[f32; 2]>,
    pub when: When,
    pub fade: f32,
}
impl Default for EmitterDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            sound: String::new(),
            pos: Vec3::ZERO,
            on: String::new(),
            path: vec![],
            cube: Vec3::ZERO,
            yaw: 0.0,
            vol: 1.0,
            pitch: 1.0,
            range: None,
            size: None,
            values: None,
            every: None,
            when: When::new(),
            fade: 1.0,
        }
    }
}
/// Grundgeräusch eines Orts mit zufälligen Einzelheiten
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct AmbienceDesc {
    pub sound: String,
    pub vol: f32,
    pub values: Option<[f32; 4]>,
    /// Mitte und Kanten des Gebiets. Ohne Kanten überall
    pub pos: Vec3,
    pub size: Vec3,
    /// So weit reicht es weich über den Rand hinaus
    pub edge: f32,
    /// Kommt von draußen: In geschlossenen Räumen ist es nur durch Öffnungen zu hören
    pub outside: bool,
    pub when: When,
    pub fade: f32,
    pub detail: Vec<DetailDesc>,
}
impl Default for AmbienceDesc {
    fn default() -> Self {
        Self {
            sound: String::new(),
            vol: 1.0,
            values: None,
            pos: Vec3::ZERO,
            size: Vec3::ZERO,
            edge: 5.0,
            outside: false,
            when: When::new(),
            fade: 2.0,
            detail: vec![],
        }
    }
}
/// Etwas, das hin und wieder irgendwo in der Umgebung zu hören ist
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct DetailDesc {
    pub sound: String,
    /// Pause in Sekunden, von bis
    pub every: [f32; 2],
    pub distance: [f32; 2],
    /// Höhe über dem Hörer
    pub height: [f32; 2],
    pub vol: [f32; 2],
    pub pitch: [f32; 2],
    pub size: Option<f32>,
    pub range: Option<f32>,
    pub when: When,
}
impl Default for DetailDesc {
    fn default() -> Self {
        Self {
            sound: String::new(),
            every: [5.0, 15.0],
            distance: [8.0, 25.0],
            height: [0.0, 5.0],
            vol: [0.6, 1.0],
            pitch: [0.95, 1.05],
            size: None,
            range: None,
            when: When::new(),
        }
    }
}
/// Durchgang zwischen zwei Räumen: Tür, Fenster, Spalt
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PortalDesc {
    pub name: String,
    /// Mitte der Öffnung
    pub pos: Vec3,
    /// Breite und Höhe
    pub size: [f32; 2],
    pub yaw: f32,
    /// 0 = zu, 1 = offen, im Skript `audio:portal(name, wert)`
    pub open: f32,
    /// Was zu noch durchlässt, in dB: tief, mittel, hoch
    pub loss: [f32; 3],
}
impl Default for PortalDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            pos: Vec3::ZERO,
            size: [1.0, 2.0],
            yaw: 0.0,
            open: 1.0,
            loss: [-14.0, -24.0, -36.0],
        }
    }
}
impl SceneSound {
    /// `at`: Datei für die Meldung
    pub(super) fn check(&self, at: &str) -> Result<()> {
        for (i, e) in self.emitter.iter().enumerate() {
            let n = i + 1;
            ensure!(!e.sound.is_empty(), "{at}: [[sound.emitter]] no. {n} needs a sound");
            ensure!(e.path.len() != 1, "{at}: [[sound.emitter]] no. {n}: a path needs at least two points");
            ensure!(e.path.is_empty() || e.on.is_empty(), "{at}: [[sound.emitter]] no. {n}: use either path or on");
        }
        for (i, a) in self.ambience.iter().enumerate() {
            let n = i + 1;
            ensure!(
                !a.sound.is_empty() || !a.detail.is_empty(),
                "{at}: [[sound.ambience]] no. {n} needs a sound or at least one [[sound.ambience.detail]]"
            );
            ensure!(
                a.detail.iter().all(|d| !d.sound.is_empty() && d.every[0] > 0.0),
                "{at}: [[sound.ambience]] no. {n}: every detail needs a sound, and `every` must be greater than 0"
            );
        }
        let named = |p: &PortalDesc| p.size[0] > 0.0 && p.size[1] > 0.0;
        ensure!(self.portal.iter().all(named), "{at}: the size of a [[sound.portal]] must be greater than 0");
        Ok(())
    }
    /// Eine Zone steht woanders als in ihrer Datei
    pub fn shift(&mut self, by: Vec3) {
        for e in self.emitter.iter_mut().filter(|e| e.on.is_empty()) {
            e.pos += by;
            e.path.iter_mut().for_each(|p| *p += by);
        }
        self.ambience.iter_mut().for_each(|a| a.pos += by);
        self.portal.iter_mut().for_each(|p| p.pos += by);
    }
    /// Alle Klänge, die hier genannt sind
    pub fn named(&self) -> impl Iterator<Item = &str> {
        let e = self.emitter.iter().map(|e| e.sound.as_str());
        let a = self.ambience.iter().flat_map(|a| {
            std::iter::once(a.sound.as_str()).chain(a.detail.iter().map(|d| d.sound.as_str())).filter(|s| !s.is_empty())
        });
        e.chain(a)
    }
}
