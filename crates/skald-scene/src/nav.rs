//! `[nav]`: das Netz, auf dem Figuren ihre Wege suchen. Fehlt die Tabelle, gibt es keins und es kostet nichts.
use crate::spot::{SpotDesc, clock};
use anyhow::{Result, ensure};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct NavDesc {
    /// Rechteck [x, z, x, z] in Metern. Leer: um alles Feste herum
    pub area: Vec<f32>,
    /// Das Netz wandert mit: So viele Meter reicht es um Kameras und Spieler. 0 = es liegt auf einer festen Fläche
    pub around: f32,
    /// Rand um alles Feste, wenn `area` fehlt
    pub margin: f32,
    /// Kante einer Zelle in Metern, bestimmt die Genauigkeit
    pub cell: f32,
    /// Größen, für die es ein eigenes Netz gibt. Leer: ein Mensch
    pub agent: Vec<AgentDesc>,
    /// Namen, Modelle oder Tags fester Dinge, die niemandem im Weg stehen
    pub ignore: Vec<String>,
    pub door: Vec<DoorDesc>,
    pub zone: Vec<PatchDesc>,
    pub link: Vec<HopDesc>,
    pub spot: Vec<SpotDesc>,
    pub air: Option<AirSpace>,
    /// So viel zählt Sonne oder Mond, wenn jemand gesehen wird
    pub sun: f32,
    /// Uhrzeit am Anfang und Länge eines Tages in Sekunden für alle, die nach der Uhr leben. Fehlt beides, gilt `[sky]`
    pub hour: Option<f32>,
    pub day: f32,
}
impl Default for NavDesc {
    fn default() -> Self {
        Self {
            area: vec![],
            around: 0.0,
            margin: 8.0,
            cell: 0.16,
            agent: vec![],
            ignore: vec![],
            door: vec![],
            zone: vec![],
            link: vec![],
            spot: vec![],
            air: None,
            sun: 1.0,
            hour: None,
            day: 0.0,
        }
    }
}
/// `[[nav.agent]]`: wie breit, hoch und beweglich jemand ist
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct AgentDesc {
    pub name: String,
    pub radius: f32,
    pub height: f32,
    pub step: f32,
    pub slope: f32,
    /// So tief springt sie hinunter, so weit über Lücken, so hoch zieht sie sich hinauf. 0 = nie
    pub drop: f32,
    pub leap: f32,
    pub climb: f32,
    /// So tiefes Wasser durchwatet sie
    pub wade: f32,
}
impl Default for AgentDesc {
    fn default() -> Self {
        let b = skald_nav::Body::default();
        Self {
            name: "human".into(),
            radius: b.radius,
            height: b.height,
            step: b.step,
            slope: b.slope,
            drop: b.drop,
            leap: b.leap,
            climb: b.climb,
            wade: b.wade,
        }
    }
}
impl AgentDesc {
    pub fn body(&self) -> skald_nav::Body {
        let Self { radius, height, step, slope, drop, leap, climb, wade, .. } = *self;
        skald_nav::Body { radius, height, step, slope, drop, leap, climb, wade }
    }
}
/// `[[nav.door]]`: ein festes Ding, das sich öffnen lässt. Wege führen hindurch, solange es nicht abgeschlossen ist.
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DoorDesc {
    /// Name des Dings
    pub name: String,
    /// So weit davor und dahinter gilt der Boden als Durchgang
    #[serde(default = "half")]
    pub depth: f32,
    /// Abgeschlossen: niemand kommt hindurch, bis ein Skript sie aufschließt
    #[serde(default)]
    pub locked: bool,
    /// Grad, um die sie aufschwingt, um den Punkt `hinge` im Raum des Dings. 0: Das Skript bewegt sie selbst
    #[serde(default = "swing")]
    pub swing: f32,
    #[serde(default)]
    pub hinge: Vec3,
    /// Sekunden bis sie offen ist und bis sie von selbst wieder zugeht
    #[serde(default = "half")]
    pub time: f32,
    #[serde(default = "close")]
    pub close: f32,
    /// Aufgeschlossen nur von dieser Stunde bis zu jener. Wer den Schlüssel hat, kommt immer hindurch
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<[f32; 2]>,
}
fn half() -> f32 {
    0.6
}
fn swing() -> f32 {
    95.0
}
fn close() -> f32 {
    2.5
}
/// `[[nav.zone]]`: Boden, der mehr oder weniger kostet als anderer
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PatchDesc {
    pub name: String,
    /// Ecken [x, z], oder Mitte und Größe
    #[serde(default)]
    pub points: Vec<[f32; 2]>,
    #[serde(default)]
    pub pos: Vec3,
    #[serde(default)]
    pub size: Vec3,
    /// Kosten je Meter. 0 = gesperrt
    pub cost: f32,
}
impl PatchDesc {
    pub fn ring(&self) -> Vec<Vec2> {
        if !self.points.is_empty() {
            return self.points.iter().map(|p| Vec2::from(*p)).collect();
        }
        let (c, h) = (Vec2::new(self.pos.x, self.pos.z), Vec2::new(self.size.x, self.size.z) * 0.5);
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| c + h * Vec2::new(x, z)).into()
    }
    pub fn heights(&self) -> (f32, f32) {
        let h = self.size.y * 0.5;
        if h > 0.0 { (self.pos.y - h, self.pos.y + h) } else { (f32::MIN, f32::MAX) }
    }
}
/// `[[nav.link]]`: Verbindung, die niemand geht: Leiter, Seil, Sprung
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HopDesc {
    pub from: Vec3,
    pub to: Vec3,
    /// "ladder" oder "jump"
    pub kind: String,
    #[serde(default = "yes")]
    pub both: bool,
}
fn yes() -> bool {
    true
}
/// `[nav.air]`: Luftraum für alles, was fliegt
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AirSpace {
    pub low: Vec3,
    pub high: Vec3,
    #[serde(default = "metre")]
    pub cell: f32,
    #[serde(default = "metre")]
    pub radius: f32,
}
fn metre() -> f32 {
    1.0
}
impl NavDesc {
    pub(super) fn check(&self, name: &str) -> Result<()> {
        let at = format!("scenes/{name}.toml, [nav]");
        ensure!(self.area.is_empty() || self.area.len() == 4, "{at}: area needs four numbers [x, z, x, z]");
        ensure!(
            self.around == 0.0 || (32.0..=400.0).contains(&self.around),
            "{at}: around is a distance from 32 to 400 metres, or 0 for a mesh that stays where it is"
        );
        ensure!(
            self.around == 0.0 || self.area.is_empty(),
            "{at}: area is a fixed mesh, around one that travels. Take out one of the two"
        );
        ensure!((0.05..=1.0).contains(&self.cell), "{at}: cell is a length from 0.05 to 1 metre");
        ensure!(self.agent.len() <= 4, "{at}: at most four [[nav.agent]], every one builds its own mesh");
        for a in &self.agent {
            let good = (0.05..=6.0).contains(&a.radius) && a.height > a.step && (5.0..=80.0).contains(&a.slope);
            ensure!(good, "{at}: agent '{}' needs radius 0.05 to 6, height above step, slope 5 to 80", a.name);
        }
        ensure!(self.door.len() <= 190, "{at}: at most 190 [[nav.door]]");
        ensure!(self.zone.len() <= 60, "{at}: at most 60 [[nav.zone]]");
        for p in &self.zone {
            let good = p.points.len() >= 3 || (p.points.is_empty() && p.size.x > 0.0 && p.size.z > 0.0);
            ensure!(good, "{at}: zone '{}' needs at least three points or a pos and size", p.name);
        }
        ensure!(self.hour.is_none_or(|h| (0.0..24.0).contains(&h)), "{at}: hour is a time of day from 0 to 24");
        ensure!(self.day >= 0.0, "{at}: day is the length of a day in seconds, 0 or more");
        for d in &self.door {
            ensure!(d.hours.is_none_or(clock), "{at}: hours of the door '{}' are two times from 0 to 24", d.name);
        }
        self.spot.iter().try_for_each(|s| s.check(&at))?;
        for h in &self.link {
            ensure!(["ladder", "jump"].contains(&&h.kind[..]), "{at}: a link is a \"ladder\" or a \"jump\"");
        }
        if let Some(a) = &self.air {
            ensure!(a.high.cmpgt(a.low).all() && a.cell >= 0.25, "{at}: air needs low below high and cell from 0.25");
            let blocks = ((a.high - a.low) / (a.cell * 32.0)).ceil().element_product();
            ensure!(blocks <= 1e6, "{at}: air is too large for its cell, take a larger cell or a smaller space");
        }
        Ok(())
    }
}
