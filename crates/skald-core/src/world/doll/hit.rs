//! Treffer: Wucht, Richtung und Körperteil bestimmen, wie jemand reagiert. Zucken liegt auf jeder Bewegung, Taumeln
//! kostet Schritte, ein Schlag gegen das Bein zwingt auf ein Knie, und was zu stark ist, wirft um.
use super::{FallDesc, Fate};
use crate::{
    anim::{Area, FITS, kneel},
    world::{Task, World},
};
use anyhow::{Context, Result};
use glam::Vec3;
use serde::Deserialize;

/// `[hit]` in einer Figurendatei. Schwellen in m/s: der Stoß in Ns, geteilt durch ihr Gewicht. 0 = das nie
#[derive(Clone, Copy, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct HitDesc {
    /// Wie stark sie zuckt, auch bei `e:flinch`
    pub flinch: f32,
    pub stagger: f32,
    /// Nur an den Beinen
    pub knee: f32,
    pub fall: f32,
    /// Wirft sie aus dem Sattel. 0 = sie bleibt immer oben
    pub unseat: f32,
    /// So viel mehr oder weniger zählt ein Treffer dort
    pub head: f32,
    pub arms: f32,
    pub legs: f32,
}
impl Default for HitDesc {
    fn default() -> Self {
        Self { flinch: 1.0, stagger: 0.5, knee: 1.1, fall: 2.6, unseat: 0.0, head: 1.5, arms: 0.6, legs: 1.2 }
    }
}
/// Was ein Treffer ausgelöst hat
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reaction {
    None,
    Flinch,
    Stagger,
    Knee,
    Fall,
}
impl Reaction {
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Flinch => "flinch",
            Self::Stagger => "stagger",
            Self::Knee => "knee",
            Self::Fall => "fall",
        }
    }
}
/// Worauf sie steht, wenn es sie trifft
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Footing {
    Feet,
    Knee,
    Air,
    Saddle,
    /// In einem Sitz oder an der Wand
    Held,
}
impl HitDesc {
    /// `speed`: was der Stoß dem ganzen Körper gäbe, m/s
    pub fn reaction(&self, area: Area, speed: f32, stand: Footing) -> Reaction {
        let part = match area {
            Area::Head => self.head,
            Area::Arm(_) => self.arms,
            Area::Leg(_) => self.legs,
            Area::Chest | Area::Belly => 1.0,
        };
        let (hard, over) = (speed * part, |least: f32| least > 0.0 && speed * part >= least);
        let least = if self.flinch > 0.0 && hard > 0.02 { Reaction::Flinch } else { Reaction::None };
        match stand {
            Footing::Held => least,
            Footing::Saddle => {
                if over(self.unseat) {
                    Reaction::Fall
                } else {
                    least
                }
            }
            _ if over(self.fall) => Reaction::Fall,
            Footing::Air => least,
            // Wer schon kniet, taumelt nicht mehr, sondern kippt um
            Footing::Knee if self.fall > 0.0 && over(self.stagger) => Reaction::Fall,
            Footing::Knee => least,
            Footing::Feet if matches!(area, Area::Leg(_)) && over(self.knee) => Reaction::Knee,
            Footing::Feet if over(self.stagger) => Reaction::Stagger,
            Footing::Feet => least,
        }
    }
    /// Wie stark sie dabei zuckt: Doppelte Wucht schlägt nicht doppelt so weit aus
    pub fn jerk(&self, speed: f32) -> f32 {
        (6.0 * speed.max(0.0).sqrt()).min(10.0) * self.flinch
    }
}

impl World {
    /// Stoß in Ns an einer Stelle der Figur. Sie reagiert, wie es zu ihm passt
    pub fn hit(&mut self, id: u32, at: Vec3, impulse: Vec3) -> Result<Reaction> {
        let Some(e) = self.get_mut(id) else { return Ok(Reaction::None) };
        let (name, weight) = (&e.name, e.scale.x.powi(3));
        let c = e.char.as_mut().with_context(|| format!("'{name}' is not a character"))?;
        if c.frozen {
            return Ok(Reaction::None);
        }
        let fate = c.doll.as_ref().map(|d| d.fate);
        if fate.is_some_and(|f| f != Fate::Struck) {
            // Wer liegt oder fällt, dessen Körper nimmt den Stoß selbst
            self.knock_limb(id, at, impulse, 0.35)?;
            return Ok(Reaction::Fall);
        }
        let (d, area) = (c.desc.hit, if c.anim.rig.human() { c.anim.struck(at) } else { Area::Chest });
        let mass = (c.desc.weight * weight).max(1e-3);
        let speed = impulse.length() / mass;
        let hangs = c.travel.as_ref().is_some_and(|t| t.attached());
        let stand = match () {
            _ if c.mount.is_some_and(|m| m.chair.is_none()) => Footing::Saddle,
            _ if c.mount.is_some() || hangs => Footing::Held,
            _ if !c.grounded => Footing::Air,
            _ if c.kneels() => Footing::Knee,
            _ => Footing::Feet,
        };
        let r = d.reaction(area, speed, stand);
        if r == Reaction::Fall {
            self.fall(id, &FallDesc { impulse: Some(impulse), at: Some(at), ..Default::default() })?;
            return Ok(r);
        }
        // Aufgenommene Treffer unterbrechen keine Aktion, solange sie nur zucken lassen
        let could = match r {
            Reaction::Flinch => c.anim.running().is_none(),
            Reaction::Stagger | Reaction::Knee => true,
            _ => false,
        } && !hangs
            && c.mount.is_none()
            && c.acts.has(r.name());
        // Gibt es keine in diese Richtung, ist die gerechnete Reaktion besser als eine falsche
        let task = Task { push: Some(impulse / mass), at: Some(at), ..Task::default() };
        let shown = could && self.acts(id, r.name(), &task)?.1.first().is_some_and(|p| p.cost < FITS);
        let c = self.get_mut(id).and_then(|e| e.char.as_mut()).context("the character is gone")?;
        // Den Hauptteil zeigt dann die Aufnahme, der Rest macht jeden Treffer anders
        let jerk = impulse.normalize_or_zero() * d.jerk(speed) * if shown { 0.4 } else { 1.0 };
        if r != Reaction::None && jerk != Vec3::ZERO {
            c.anim.flinch_at(jerk, at);
        }
        if let (Reaction::Knee, Area::Leg(k), false) = (r, area, shown) {
            let clip = c.clips.0.get(area.knee()).cloned().unwrap_or_else(|| kneel(k));
            c.attack = None;
            c.anim.play(clip, 0.12, 1.0, 0.0, false);
        }
        // Wer ab einer Schwelle in `[ragdoll]` umfällt, tut es auch hier
        let before = (c.vel, c.reel);
        if r == Reaction::Stagger && self.stagger(id, impulse, at) {
            return Ok(Reaction::Fall);
        }
        if shown {
            if let Some(c) = self.get_mut(id).and_then(|e| e.char.as_mut()).filter(|_| r != Reaction::Flinch) {
                // Den Weg macht die Aufnahme, nicht noch einmal der Stoß
                (c.vel, c.reel) = before;
                c.attack = None;
            }
            self.act(id, r.name(), &task)?;
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strength_and_part_decide() {
        let d = HitDesc::default();
        let r = |a, s| d.reaction(a, s, Footing::Feet);
        assert_eq!(
            [0.0, 0.3, 0.8, 3.0].map(|s| r(Area::Chest, s)),
            [Reaction::None, Reaction::Flinch, Reaction::Stagger, Reaction::Fall]
        );
        assert_eq!((r(Area::Leg(0), 1.0), r(Area::Head, 2.0)), (Reaction::Knee, Reaction::Fall));
        assert_eq!(r(Area::Arm(1), 0.7), Reaction::Flinch, "an arm swings out of the way");
        assert_eq!(d.reaction(Area::Chest, 0.8, Footing::Knee), Reaction::Fall, "nobody staggers on one knee");
        assert_eq!(d.reaction(Area::Chest, 9.0, Footing::Saddle), Reaction::Flinch, "in the saddle");
        let loose = HitDesc { unseat: 3.0, ..d };
        assert_eq!(
            [2.9, 3.1].map(|s| loose.reaction(Area::Chest, s, Footing::Saddle)),
            [Reaction::Flinch, Reaction::Fall]
        );
    }
    #[test]
    fn everything_can_be_switched_off() {
        let d = HitDesc { flinch: 0.0, stagger: 0.0, knee: 0.0, fall: 0.0, ..Default::default() };
        for a in Area::ALL {
            for on in [Footing::Feet, Footing::Knee, Footing::Air, Footing::Saddle, Footing::Held] {
                assert_eq!(d.reaction(a, 50.0, on), Reaction::None);
            }
        }
        assert_eq!(d.jerk(50.0), 0.0);
        let d = HitDesc::default();
        assert!(d.jerk(0.3) > 3.0 && d.jerk(1.2) < 2.1 * d.jerk(0.3) && d.jerk(90.0) == 10.0);
    }
}
