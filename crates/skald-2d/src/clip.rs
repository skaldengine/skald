//! `[clip.<name>]` in `sprites/<name>.toml`: eine Bewegung aus einzelnen Bildern.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// `"0-3"`, `"0-3, 2, 1"` oder `[0, 1, 2]`
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(untagged)]
pub enum Frames {
    Text(String),
    List(Vec<u32>),
}
impl Frames {
    fn list(&self) -> Result<Vec<u32>> {
        let Frames::Text(t) = self else {
            let Frames::List(l) = self else { unreachable!() };
            return Ok(l.clone());
        };
        let mut out = vec![];
        for part in t.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let num = |s: &str| s.trim().parse::<u32>().with_context(|| format!("'{part}' is no picture number"));
            match part.split_once('-') {
                Some((a, b)) => {
                    let (a, b) = (num(a)?, num(b)?);
                    if a <= b { out.extend(a..=b) } else { out.extend((b..=a).rev()) }
                }
                None => out.push(num(part)?),
            }
        }
        Ok(out)
    }
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct ClipDesc {
    /// Ohne Angabe die Bilder des Tags aus Aseprite, sonst das erste
    pub frames: Option<Frames>,
    /// Zeile des Bogens, ab der `frames` zählt
    pub row: u32,
    /// Bilder je Sekunde
    pub speed: f32,
    /// Sekunden je Bild statt `speed`
    pub times: Vec<f32>,
    /// Nur einmal, dann beim letzten Bild stehen bleiben oder mit `next` weiter
    pub once: bool,
    pub next: Option<String>,
    /// Ereignis beim Erscheinen des wievielten Bildes, ab 0
    pub events: BTreeMap<String, String>,
}
impl Default for ClipDesc {
    fn default() -> Self {
        Self { frames: None, row: 0, speed: 10.0, times: vec![], once: false, next: None, events: BTreeMap::new() }
    }
}

/// Eine Bewegung, bereit zum Abspielen
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub name: String,
    /// Bild und wie lange es zu sehen ist
    pub frames: Vec<(u32, f32)>,
    pub once: bool,
    pub next: Option<String>,
    pub events: Vec<(u32, String)>,
}
impl Clip {
    pub fn new(name: &str, d: &ClipDesc, columns: u32, cells: u32) -> Result<Self> {
        let list =
            d.frames.as_ref().map_or(Ok(vec![0]), Frames::list).with_context(|| format!("[clip.{name}] frames"))?;
        ensure!(!list.is_empty(), "[clip.{name}] has no frames");
        ensure!(d.speed > 0.0, "[clip.{name}] speed are pictures per second, it has to be larger than 0");
        ensure!(
            d.times.is_empty() || d.times.len() == list.len(),
            "[clip.{name}] has {} times for {} frames",
            d.times.len(),
            list.len()
        );
        let mut frames = vec![];
        for (i, f) in list.iter().enumerate() {
            let cell = d.row * columns + f;
            ensure!(
                cell < cells,
                "[clip.{name}] picture {cell} does not exist, the sheet has {cells} (0 to {})",
                cells - 1
            );
            frames.push((cell, d.times.get(i).copied().unwrap_or(1.0 / d.speed).max(1e-3)));
        }
        let mut out = Self { name: name.into(), frames, once: false, next: None, events: vec![] };
        out.follow(d)?;
        Ok(out)
    }
    /// Was nicht in den Bildern steht: Ereignisse, und wie es danach weitergeht
    pub fn follow(&mut self, d: &ClipDesc) -> Result<()> {
        let name = &self.name;
        for (at, what) in &d.events {
            let Ok(n) = at.parse::<u32>() else {
                bail!("[clip.{name}] events: '{at}' has to be the number of a frame, 0 is the first")
            };
            ensure!((n as usize) < self.frames.len(), "[clip.{name}] events: frame {n} does not exist");
            self.events.push((n, what.clone()));
        }
        self.once |= d.once || d.next.is_some();
        self.next.clone_from(&d.next);
        Ok(())
    }
    /// Dauer eines Durchgangs
    pub fn len(&self) -> f32 {
        self.frames.iter().map(|f| f.1).sum()
    }
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frames_as_text() {
        let f = |t: &str| Frames::Text(t.into()).list().unwrap();
        assert_eq!(f("0-3, 1"), [0, 1, 2, 3, 1]);
        assert_eq!(f("3-1"), [3, 2, 1]);
        assert!(Frames::Text("a".into()).list().is_err());
    }
    #[test]
    fn rows_and_limits() {
        let d: ClipDesc = toml::from_str("frames = '0-1'\nrow = 2\nspeed = 5\nevents = { 1 = 'step' }").unwrap();
        let c = Clip::new("run", &d, 4, 12).unwrap();
        assert_eq!((c.frames[1].0, c.events[0].1.as_str()), (9, "step"));
        assert!((c.len() - 0.4).abs() < 1e-5);
        assert!(Clip::new("run", &d, 4, 9).is_err());
    }
}
