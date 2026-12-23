//! Das Bild eines Dings: welches, in welcher Bewegung, und was gerade mit ihm geschieht.
use super::{
    Drawn,
    puppet::{place, stand},
};
use crate::world::{DRAWN, Event, World};
use anyhow::{Context, Result};
use glam::Vec2;
use skald_scene::flat2d::{
    Player, SpriteDesc,
    puppet::{Marks, Rig},
};
use std::sync::Arc;

#[derive(Clone)]
pub struct Sprite {
    pub desc: SpriteDesc,
    pub drawn: Arc<Drawn>,
    pub layer: usize,
    pub play: Player,
    /// Aufblitzen in dieser Farbe, der letzte Wert klingt ab
    pub flash: [f32; 4],
    /// Sekunden, bis das Aufblitzen vorbei ist
    pub fade: f32,
    pub alpha: f32,
    /// Stauchen und Strecken um den Fußpunkt, geht von selbst auf 1 zurück
    pub squash: [f32; 2],
    /// Zustand einer Figur aus Teilen
    pub rig: Option<Box<Rig>>,
}
impl Sprite {
    pub fn new(d: &SpriteDesc, drawn: Arc<Drawn>, layer: usize) -> Result<Self> {
        let s = &drawn.sheet;
        let clip = if d.clip.is_empty() { s.start } else { clip(&drawn, &d.clip)? };
        Ok(Self {
            desc: d.clone(),
            layer,
            play: Player::new(clip),
            rig: s.puppet.as_ref().map(|p| Box::new(Rig::new(p))),
            drawn,
            flash: [0.0; 4],
            fade: 0.1,
            alpha: d.alpha,
            squash: [1.0; 2],
        })
    }
    /// Bewegung wechseln. Läuft sie schon, bleibt sie, wo sie ist, außer mit `again`. Eine Figur aus Teilen geht weich
    /// hinüber, und manche Bewegungen legen sich nur über die, die gerade läuft
    pub fn go(&mut self, name: &str, speed: Option<f32>, again: bool) -> Result<f32> {
        let c = clip(&self.drawn, name)?;
        let sheet = &self.drawn.sheet;
        if let (Some(rig), Some(p)) = (&mut self.rig, &sheet.puppet) {
            if p.motions[c].over {
                let speed = speed.unwrap_or(1.0).max(0.0);
                rig.play_over(Some(c), again);
                rig.over.iter_mut().for_each(|o| o.speed = speed);
                return Ok(sheet.clips[c].len() / speed.max(0.01));
            }
            if c != self.play.clip || again || self.play.done {
                rig.turn_over(p, &self.play, &sheet.clips, c);
            }
        }
        if let Some(v) = speed {
            self.play.speed = v.max(0.0);
        }
        self.play.play(c, again);
        Ok(self.drawn.sheet.clips[c].len() / self.play.speed.max(0.01))
    }
    /// Nach einer Berichtigung vom Server: Ist es dieselbe Bewegung wie in `old`, läuft sie weiter, wo sie war
    pub(crate) fn resume(&mut self, old: Self) {
        self.squash = old.squash;
        if Arc::ptr_eq(&self.drawn, &old.drawn) && self.play.clip == old.play.clip {
            (self.play, self.rig) = (old.play, old.rig);
        }
    }
    /// Ändert sich an ihm von selbst gerade nichts?
    fn is_still(&self) -> bool {
        let calm = self.rig.is_none() && self.flash[3] <= 0.0 && self.squash == [1.0; 2];
        calm && self.play.is_still(&self.drawn.sheet.clips)
    }
    /// Was ein Skript an den Knochen geändert hat
    pub fn bones(&self) -> Marks {
        let of = self.rig.as_deref().zip(self.drawn.sheet.puppet.as_ref());
        of.map(|(r, p)| r.marks(p, &self.drawn.sheet.clips)).unwrap_or_default()
    }
    pub fn clip(&self) -> &str {
        self.drawn.sheet.clips.get(self.play.clip).map_or("", |c| &c.name)
    }
}
fn clip(d: &Drawn, name: &str) -> Result<usize> {
    d.sheet.clip(name).with_context(|| {
        let all: Vec<_> = d.sheet.clips.iter().map(|c| c.name.as_str()).collect();
        format!("sprite '{}' has no clip '{name}', only {}", d.sheet.name, all.join(", "))
    })
}

impl World {
    /// Bewegungen weiterspielen. Ihre Ereignisse heißen im Skript wie die von Figuren: `anim` und `done`
    pub(crate) fn play_sprites(&mut self) {
        let dt = self.dt;
        let (texels, flat) = (self.texels2(), self.is_flat());
        let events = &mut self.events;
        let mut k = 0;
        while let Some(i) = self.entities.next(k, DRAWN) {
            k = i + 1;
            // Ein Baum mit einem einzigen Bild steht nur da. Wer angefasst wird, gilt als bewegt
            if self.entities[i].sprite.as_ref().is_none_or(|s| s.is_still()) {
                continue;
            }
            let e = &mut self.entities[i];
            let at = e.sprite.as_ref().filter(|s| s.rig.is_some()).map(|s| match flat {
                true => place(e, s, texels, Vec2::ZERO),
                false => stand(e, s, texels),
            });
            let Some(s) = e.sprite.as_deref_mut() else { continue };
            let id = e.id;
            let mut tell = |clip: &str, what: &str| {
                events.push(match what {
                    "end" => Event::Done { entity: id, clip: clip.into() },
                    _ => Event::Anim { entity: id, name: what.into(), value: 0.0 },
                });
            };
            let clips = &s.drawn.sheet.clips;
            let old = at.map(|_| s.play.clone());
            s.play.step(clips, dt, &mut tell);
            if let (Some(rig), Some(p), Some(at), Some(old)) = (&mut s.rig, &s.drawn.sheet.puppet, at, old) {
                if old.clip != s.play.clip {
                    // Mit `next` von selbst weitergegangen
                    rig.turn_over(p, &old, clips, s.play.clip);
                }
                rig.step(p, &s.play, clips, at, dt, &mut tell);
            }
            s.flash[3] = (s.flash[3] - dt / s.fade.max(0.01)).max(0.0);
            let back = 1.0 - (-dt * 14.0f32).exp();
            // Zuletzt genau 1: Nur dann liegt ein Bild wieder auf dem Punktraster
            s.squash = s.squash.map(|q| if (1.0 - q).abs() < 1e-3 { 1.0 } else { q + (1.0 - q) * back });
        }
    }
}
