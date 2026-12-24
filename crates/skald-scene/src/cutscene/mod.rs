//! Zwischenszenen aus `cutscenes/*.toml`: Einstellungen, Kameraflüge, Text und Klang.
mod ease;
mod shot;
mod track;

pub use ease::Ease;
pub use shot::{FlyKey, Focus, Point, ShotDesc};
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
    /// Sekunden, in denen es beim Überspringen dunkel wird, Vorgabe 0.2
    pub skip_fade: Option<f32>,
    /// Wohin die Kamera des Spiels danach blickt, ohne Angabe wie vorher
    pub camera_after: Option<After>,
    /// Wackeln einer Handkamera, 1 = deutlich
    pub handheld: Option<f32>,
    /// Stauchung einer anamorphotischen Linse, 2 = ovale Unschärfe und waagrechte Lichtstreifen
    pub squeeze: Option<f32>,
}
#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum After {
    /// Wie das letzte Bild der Szene
    Shot,
    /// Wohin die Figur schaut
    Hero,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutAnim {
    pub who: String,
    pub t: Option<f32>,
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
    /// Name eines Dings oder eine Stelle, ohne Angabe überall gleich laut
    pub at: Option<Point>,
    pub vol: Option<f32>,
    pub pitch: Option<f32>,
    /// Läuft, bis `stop` oder das Ende der Szene kommt
    pub r#loop: Option<bool>,
    pub stop: Option<bool>,
    pub fade: Option<f32>,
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
            t.check().map_err(|e| anyhow::anyhow!("{at} {e}"))?;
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
    #[test]
    fn everything_a_timeline_can_do() {
        let good = "camera_after = 'hero'\nskip_fade = 0
            [[shot]]\ntime = 3\nfrom = [0, 1, 2]\nlook = 'a:head'\non = 'cart'
            [[shot]]\nblend = 1.5\nkey = [{ t = 0, pos = [0, 1, 2], look = 'a', focus = 'b', lens = 35 }, \
            { t = 2, pos = [0, 1, 2], look = [0, 0, 0], focus = 3, shake = 0.2, handheld = 0.4 }]
            [[track]]\nkind = 'actor'\nwho = 'a'\nrestore = true\nkey = [{ t = 0, pos = [0, 0, 0], jump = true }, \
            { t = 1, pos = [1, 0, 0], ease = [0.4, 0, 0.6, 1], gesture = 'wave', look = [1, 2, 3] }, \
            { t = 2, reach = { hand_r = 'lever' }, face = { smile = 0.5 }, on = 'cart:seat', say = 'hello' }]
            [[track]]\nkind = 'camera'\nkey = [{ t = 0, lens = 35, focus = 'a:head' }, { t = 2, lens = 85, focus = 4 }]
            [[track]]\nkind = 'looks'\nwho = 'a'\nkey = [{ t = 0, snow = 0 }, { t = 2, snow = 1, ease = 'out' }]
            [[track]]\nkind = 'light'\nwho = 'l'\nkey = [{ t = 0, color = [1, 0.5, 0.2], range = 8, ease = 'hold' }]
            [[track]]\nkind = 'sound'\nkey = [{ t = 0, name = 'wind', loop = true, at = [0, 1, 0] }, \
            { t = 2, name = 'wind', stop = true, fade = 1 }]
            [[track]]\nkind = 'fx'\nkey = [{ t = 0, effect = 'fire', at = 'l', secs = 3 }]
            [[track]]\nkind = 'scene'\nkey = [{ t = 0, name = 'crowd' }]";
        assert_eq!(check(good), "ok");
        for (bad, why) in [
            ("[[track]]\nkind = 'fade'\nkey = [{ t = 0, value = 1, ease = 'bouncy' }]", "smooth, linear"),
            ("[[track]]\nkind = 'fade'\nkey = [{ t = 0, value = 1, ease = [2, 0, 1, 1] }]", "between 0 and 1"),
            ("[[track]]\nkind = 'fx'\nkey = [{ t = 0, at = 'l' }]", "name or effect"),
            ("[[track]]\nkind = 'fx'\nkey = [{ t = 0, name = 'staub' }]", "at or pos"),
            ("[[track]]\nkind = 'camera'\nkey = [{ t = 0, lens = 35, fov = 40 }]", "both lens and fov"),
            ("[[shot]]\ntime = 1\nfrom = [0, 0, 0]\nlook = 'a'\nblend = 1\ncut = false", "both blend and cut"),
        ] {
            assert!(check(bad).contains(why), "{bad}: {}", check(bad));
        }
    }
}
