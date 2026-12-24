//! Eine Einstellung der Kamera: Fahrt, Flug durch viele Punkte oder Fahrt vom Set.
use super::{CutAnim, CutFace, CutLine, CutSound};
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Point {
    /// "name" oder "name:knochen"
    Thing(String),
    At([f32; 3]),
}
/// Worauf scharf gestellt ist: Meter oder ein Ziel
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Focus {
    Far(f32),
    At(Point),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShotDesc {
    /// Ohne Angabe bei Flügen: Zeit des letzten Punkts
    pub time: Option<f32>,
    pub from: Option<[f32; 3]>,
    pub to: Option<[f32; 3]>,
    pub look: Option<Point>,
    /// Flug durch viele Punkte statt from/to/look
    #[serde(default)]
    pub key: Vec<FlyKey>,
    pub look_off: Option<[f32; 3]>,
    pub look_to: Option<Point>,
    pub look_to_off: Option<[f32; 3]>,
    pub fov: Option<f32>,
    pub fov_to: Option<f32>,
    /// Brennweite in Millimetern statt fov
    pub lens: Option<f32>,
    pub lens_to: Option<f32>,
    pub handheld: Option<f32>,
    /// Kamerafahrt um ein Ziel statt from/to/look
    pub rig: Option<RigDesc>,
    /// Schärfe nacheinander auf mehrere Ziele
    #[serde(default)]
    pub focus_pull: Vec<PullKey>,
    /// Name, zu dem `go` springt und mit dem Spuren beginnen
    pub name: Option<String>,
    /// Nur zeigen, wenn das stimmt (gleiche Bedingungen wie in Gesprächen)
    pub when: Option<String>,
    /// Danach dort weiter, "end" = Schluss
    pub go: Option<String>,
    pub roll: Option<f32>,
    pub aperture: Option<f32>,
    pub focus: Option<Point>,
    /// Stimmung aus `moods/` ab dieser Einstellung, `""` = die der Szene. Danach gilt wieder die alte
    pub mood: Option<String>,
    pub mood_time: Option<f32>,
    /// Form der Unschärfe, wie `[camera.lens]`
    pub blur: Option<skald_render::Lens>,
    pub cut: Option<bool>,
    /// So viele Sekunden geht die Kamera weich aus der Einstellung davor hierher über, statt zu schneiden
    pub blend: Option<f32>,
    /// Ding, mit dem die Kamera fährt: Punkte zählen dann in seinen Achsen, rechts, hoch, zurück
    pub on: Option<String>,
    pub linear: Option<bool>,
    pub clear: Option<bool>,
    pub fade_in: Option<f32>,
    pub fade_out: Option<f32>,
    pub event: Option<String>,
    #[serde(default)]
    pub anim: Vec<CutAnim>,
    #[serde(default)]
    pub sound: Vec<CutSound>,
    #[serde(default)]
    pub line: Vec<CutLine>,
    #[serde(default)]
    pub face: Vec<CutFace>,
}
/// Punkt eines Kameraflugs. Nur `t` ist Pflicht (und mindestens zwei Punkte mit `pos`), alles andere läuft weich
/// zwischen den Punkten, die es nennen.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlyKey {
    pub t: f32,
    pub pos: Option<[f32; 3]>,
    pub look: Option<Point>,
    /// Versatz zu einem benannten Ding in `look`
    pub look_off: Option<[f32; 3]>,
    pub fov: Option<f32>,
    pub lens: Option<f32>,
    pub roll: Option<f32>,
    pub aperture: Option<f32>,
    pub focus: Option<Focus>,
    pub handheld: Option<f32>,
    /// Einmal erschüttern
    pub shake: Option<f32>,
    pub event: Option<String>,
    pub mood: Option<String>,
    pub mood_time: Option<f32>,
    /// Stimmung ab hier, z. B. `{ fog = 0.01 }`
    #[serde(default)]
    pub env: BTreeMap<String, toml::Value>,
}
/// Eine Zahl oder Anfang und Ende
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Span {
    One(f32),
    Two([f32; 2]),
}
#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RigKind {
    Dolly,
    Crane,
    Orbit,
    Follow,
    Vertigo,
    Rail,
}
/// Kamerafahrt vom Set, Maße um das Ziel `at`
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RigDesc {
    pub kind: RigKind,
    pub at: Point,
    pub off: Option<[f32; 3]>,
    pub dist: Option<Span>,
    pub height: Option<Span>,
    /// Kompass um das Ziel
    pub yaw: Option<Span>,
    /// follow: rechts, hoch, zurück
    pub offset: Option<[f32; 3]>,
    /// vertigo: Höhe des Bildausschnitts am Ziel in Metern
    pub size: Option<f32>,
    /// rail: Punkte der Schiene
    pub points: Option<Vec<[f32; 3]>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PullKey {
    pub t: f32,
    pub at: Point,
    /// So lange dreht der Schärfering
    pub time: Option<f32>,
}
impl ShotDesc {
    pub(super) fn check(&self) -> Result<()> {
        if let Some(r) = &self.rig {
            ensure!(self.time.is_some_and(|t| t > 0.0), "needs time");
            ensure!(self.from.is_none() && self.key.is_empty(), "has a rig, so from and key have no effect");
            let rail = r.points.as_ref().is_some_and(|p| p.len() > 1);
            ensure!(r.kind != RigKind::Rail || rail, "needs at least two points for its rail");
        } else if self.key.is_empty() {
            let full = self.time.is_some() && self.from.is_some() && self.look.is_some();
            ensure!(full, "needs time, from and look, or a flight in key, or a rig");
        } else {
            ensure!(
                self.key.iter().filter(|k| k.pos.is_some()).count() > 1,
                "needs at least two points with pos in key"
            );
            ensure!(self.key.windows(2).all(|w| w[0].t < w[1].t), "needs ascending times in key");
        }
        ensure!(self.lens.is_none() || self.fov.is_none(), "has both lens and fov, use one");
        ensure!(
            self.key.iter().all(|k| k.lens.is_none() || k.fov.is_none()),
            "has a point with both lens and fov, use one"
        );
        ensure!(
            self.blend.is_none() || self.cut.is_none(),
            "has both blend and cut, blend already says there is no cut"
        );
        ensure!(
            self.on.is_none() || self.rig.is_none(),
            "has a rig, which follows its thing by itself, so on has no effect"
        );
        ensure!(self.focus_pull.windows(2).all(|w| w[0].t < w[1].t), "needs ascending times in focus_pull");
        Ok(())
    }
}
