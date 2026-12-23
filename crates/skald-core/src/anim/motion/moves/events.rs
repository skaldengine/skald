//! Marken in Aufnahmen melden: die aus dem Rezept und die aus `[[event]]`.
use super::desc::EventDesc;
use crate::anim::motion::{Playing, SoleState};
use anyhow::{Result, bail};

#[derive(Clone, Debug, PartialEq)]
enum At {
    Time(f32),
    Foot(usize),
}
#[derive(Clone, Debug)]
pub struct Cue {
    /// `lauf*` nimmt alles, was so beginnt. Ohne den Namen der Bibliothek, die kennt eine laufende Aufnahme nicht
    motion: String,
    name: String,
    at: At,
}
impl Cue {
    pub fn new(d: &EventDesc) -> Result<Self> {
        let at = match (d.t, d.foot.as_deref()) {
            (Some(t), None) => At::Time(t),
            (None, Some("l")) => At::Foot(0),
            (None, Some("r")) => At::Foot(1),
            _ => bail!("event '{}' needs either t = seconds or foot = \"l\" or \"r\"", d.name),
        };
        let motion = d.motion.split_once('/').map_or(d.motion.as_str(), |m| m.1);
        Ok(Self { motion: motion.into(), name: d.name.clone(), at })
    }
    fn fits(&self, take: &str) -> bool {
        self.motion.strip_suffix('*').map_or(self.motion == take, |m| take.starts_with(m))
    }
}
/// Was seit dem letzten Bild vorbeikam. `was`, `now`: Stand der Füße
pub fn passed(
    p: &Playing,
    cues: &[Cue],
    was: Option<[SoleState; 2]>,
    now: Option<[SoleState; 2]>,
    out: &mut Vec<String>,
) {
    // Über das Ende einer Runde hinweg sind es zwei Stücke
    let (a, b) = (p.clip.from + p.from, p.clip.from + p.to);
    let hit = |t: f32| if a <= b { t > a && t <= b } else { t > a || t <= b };
    out.extend(p.clip.take.marks.iter().filter(|m| hit(m.t)).map(|m| m.name.clone()));
    for c in cues.iter().filter(|c| c.fits(&p.clip.take.name)) {
        let yes = match c.at {
            At::Time(t) => hit(p.clip.from + t),
            At::Foot(k) => was.zip(now).is_some_and(|(a, b)| !a[k].down && b[k].down),
        };
        if yes {
            out.push(c.name.clone());
        }
    }
}
