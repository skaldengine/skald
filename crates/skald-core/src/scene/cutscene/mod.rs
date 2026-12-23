//! Zwischenszenen aus `cutscenes/*.toml`: Einstellungen, Kameraflüge, Text und Klang.
mod track;

pub use track::TrackDesc;

use anyhow::{Result, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Zwischenszene aus `cutscenes/*.toml`. Abgespielt wird sie in `skald/story`, hier wird sie geprüft.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutDesc {
    /// Schwarze Balken oben und unten, Vorgabe ja
    pub bars: Option<bool>,
    /// Bahnen für Wesen, die neben der Kamera durchs Bild ziehen: name = [[sekunde, x, y, z], …].
    /// Skripte lesen sie mit data().
    #[serde(default)]
    pub path: BTreeMap<String, Vec<[f32; 4]>>,
    #[serde(default)]
    pub shot: Vec<ShotDesc>,
    /// Was neben der Kamera geschieht, auf einer Zeitachse
    #[serde(default)]
    pub track: Vec<TrackDesc>,
    /// Sekunden weich vom Spiel zur ersten Einstellung und am Ende zurück, sonst Schnitt
    pub blend_in: Option<f32>,
    pub blend_out: Option<f32>,
    /// Wackeln einer Handkamera, 1 = deutlich
    pub handheld: Option<f32>,
    /// Stauchung einer anamorphotischen Linse, 2 = ovale Unschärfe und waagrechte Lichtstreifen
    pub squeeze: Option<f32>,
}
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Point {
    /// "name" oder "name:knochen"
    Thing(String),
    At([f32; 3]),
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
    pub look: Option<[f32; 3]>,
    pub fov: Option<f32>,
    pub roll: Option<f32>,
    pub aperture: Option<f32>,
    pub focus: Option<f32>,
    pub event: Option<String>,
    pub mood: Option<String>,
    pub mood_time: Option<f32>,
    /// Stimmung ab hier, z. B. `{ fog = 0.01 }`
    #[serde(default)]
    pub env: BTreeMap<String, toml::Value>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutAnim {
    pub who: String,
    pub clip: Option<String>,
    pub look: Option<String>,
    pub fade: Option<f32>,
    pub hold: Option<bool>,
    pub speed: Option<f32>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutSound {
    pub name: String,
    pub t: Option<f32>,
    pub vol: Option<f32>,
    pub pitch: Option<f32>,
}
/// Ausdruck, einzelne Formen oder ein gesprochener Satz einer Figur
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutFace {
    pub who: String,
    pub t: Option<f32>,
    /// Name eines Ausdrucks, `""` = alle ausblenden
    pub express: Option<String>,
    pub strength: Option<f32>,
    pub fade: Option<f32>,
    /// Formen, FACS-Einheiten und Werte der Haut
    #[serde(default)]
    pub set: BTreeMap<String, f32>,
    /// Aufnahme aus `speech/`
    pub say: Option<String>,
    pub text: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutLine {
    pub who: Option<String>,
    pub text: String,
    pub t: Option<f32>,
    pub secs: Option<f32>,
    pub voice: Option<String>,
    /// Fester Schlüssel für Übersetzung und Aufnahme
    pub id: Option<String>,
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
impl CutDesc {
    /// Was sich ohne die Szene prüfen lässt
    pub fn check(&self) -> Result<()> {
        ensure!(!self.shot.is_empty() || !self.track.is_empty(), "needs at least one [[shot]] or [[track]]");
        let known = |n: &str| self.shot.iter().any(|s| s.name.as_deref() == Some(n));
        for (i, s) in self.shot.iter().enumerate() {
            let at = format!("[[shot]] no. {}", i + 1);
            s.check().map_err(|e| anyhow::anyhow!("{at} {e}"))?;
            if let Some(g) = s.go.as_deref().filter(|g| *g != "end") {
                ensure!(known(g), "{at}: there is no shot named '{g}' to go to");
            }
        }
        for (i, t) in self.track.iter().enumerate() {
            let (shot, times) = t.times();
            let at = format!("[[track]] no. {}", i + 1);
            ensure!(!times.is_empty(), "{at} needs at least one key");
            ensure!(times.windows(2).all(|w| w[0] <= w[1]), "{at}: the times in key must ascend");
            if let Some(s) = shot {
                ensure!(known(s), "{at}: there is no shot named '{s}'");
            }
        }
        Ok(())
    }
    /// Alle Zeilen: wer, Text, fester Schlüssel
    pub fn lines(&self) -> Vec<(&str, &str, Option<&str>)> {
        let mut out = vec![];
        for l in self.shot.iter().flat_map(|s| &s.line) {
            out.push((l.who.as_deref().unwrap_or(""), &l.text[..], l.id.as_deref()));
        }
        for t in &self.track {
            let TrackDesc::Line(t) = t else { continue };
            out.extend(t.key.iter().map(|l| (l.who.as_deref().unwrap_or(""), &l.text[..], l.id.as_deref())));
        }
        out
    }
}
impl ShotDesc {
    fn check(&self) -> Result<()> {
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
        ensure!(self.focus_pull.windows(2).all(|w| w[0].t < w[1].t), "needs ascending times in focus_pull");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(t: &str) -> String {
        match toml::from_str::<CutDesc>(t) {
            Ok(d) => d.check().map_or_else(|e| e.to_string(), |_| "ok".into()),
            Err(e) => e.message().to_string(),
        }
    }
    #[test]
    fn tracks_and_rigs() {
        let rig = "[[shot]]\ntime = 3\nname = 'a'\nlens = 40\nrig = { kind = 'dolly', at = 'x:head', dist = [4, 2] }\n";
        assert_eq!(check(rig), "ok");
        assert_eq!(check(&format!("{rig}go = 'a'")), "ok");
        assert!(check(&format!("{rig}go = 'b'")).contains("no shot named 'b'"));
        let env = "[[track]]\nkind = 'env'\nshot = 'a'\nkey = [{ t = 0, fog = 0.1 }, { t = 2, fog = 0.2 }]";
        assert_eq!(check(&format!("{rig}{env}")), "ok");
        assert!(check(env).contains("no shot named 'a'"));
        let bad = "[[track]]\nkind = 'actor'\nwho = 'x'\nkey = [{ t = 1, klip = 'a' }]";
        assert!(check(bad).contains("klip"), "{}", check(bad));
        assert!(
            check("[[track]]\nkind = 'time'\nkey = [{ t = 1, scale = 1 }, { t = 0, scale = 1 }]").contains("ascend")
        );
        assert!(check("").contains("at least one"));
    }
}
