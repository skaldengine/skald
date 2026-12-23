//! Das Bild eines Dings: welches, in welcher Bewegung, und was gerade mit ihm geschieht.
use super::Drawn;
use crate::world::{Event, World};
use anyhow::{Context, Result};
use skald_scene::flat2d::{Player, SpriteDesc};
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
}
impl Sprite {
    pub fn new(d: &SpriteDesc, drawn: Arc<Drawn>, layer: usize) -> Result<Self> {
        let s = &drawn.sheet;
        let clip = if d.clip.is_empty() { s.start } else { clip(&drawn, &d.clip)? };
        Ok(Self {
            desc: d.clone(),
            layer,
            play: Player::new(clip),
            drawn,
            flash: [0.0; 4],
            fade: 0.1,
            alpha: d.alpha,
            squash: [1.0; 2],
        })
    }
    /// Bewegung wechseln. Läuft sie schon, bleibt sie, wo sie ist, außer mit `again`
    pub fn go(&mut self, name: &str, again: bool) -> Result<f32> {
        let c = clip(&self.drawn, name)?;
        self.play.play(c, again);
        Ok(self.drawn.sheet.clips[c].len() / self.play.speed.max(0.01))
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
    pub(super) fn play_sprites(&mut self) {
        let dt = self.dt;
        let events = &mut self.events;
        for e in &mut self.entities {
            let Some(s) = &mut e.sprite else { continue };
            let id = e.id;
            s.play.step(&s.drawn.sheet.clips, dt, |clip, what| {
                events.push(match what {
                    "end" => Event::Done { entity: id, clip: clip.into() },
                    _ => Event::Anim { entity: id, name: what.into(), value: 0.0 },
                });
            });
            s.flash[3] = (s.flash[3] - dt / s.fade.max(0.01)).max(0.0);
            let back = 1.0 - (-dt * 14.0f32).exp();
            s.squash = s.squash.map(|q| q + (1.0 - q) * back);
        }
    }
}
