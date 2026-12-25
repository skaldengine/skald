use glam::Vec2;
use skald_core::{
    flat::Drawn,
    scene::flat2d::{Player, puppet::Rig},
};
use std::sync::Arc;

const REST: f32 = 0.6;
const SAID: f32 = 0.9;

pub struct Run {
    base: Option<Arc<Drawn>>,
    name: String,
    pub play: Player,
    pub rig: Option<Rig>,
    pub on: bool,
    pub speed: f32,
    wait: f32,
    pub said: Vec<(String, f32)>,
}
impl Default for Run {
    fn default() -> Self {
        Self {
            base: None,
            name: String::new(),
            play: Player::new(0),
            rig: None,
            on: true,
            speed: 1.0,
            wait: 0.0,
            said: vec![],
        }
    }
}
impl Run {
    pub fn last(&self) -> Option<&Arc<Drawn>> {
        self.base.as_ref()
    }
    pub fn time(&self) -> f32 {
        let Some(c) = self.base.as_ref().map(|b| &b.sheet.clips) else { return 0.0 };
        if self.play.done { c.get(self.play.clip).map_or(0.0, |c| c.len()) } else { self.play.time(c) }
    }
    pub fn hold(&mut self, at: f32) {
        let Some(b) = self.base.clone() else { return };
        self.on = false;
        self.jump(&b, at);
    }
    fn jump(&mut self, d: &Drawn, at: f32) {
        let clips = &d.sheet.clips;
        self.play = Player::new(self.play.clip);
        let len = clips.get(self.play.clip).map_or(0.0, |c| c.len());
        self.play.seek(clips, at.clamp(0.0, (len - 1e-4).max(0.0)));
        self.rig = d.sheet.puppet.as_ref().map(Rig::new);
        self.wait = 0.0;
    }
    pub fn step(&mut self, d: &Arc<Drawn>, name: &str, dt: f32) {
        let s = &d.sheet;
        let clip = s.clip(name).unwrap_or(s.start);
        let same = self.name == s.clips[clip].name;
        if !same || self.base.as_ref().is_none_or(|b| !Arc::ptr_eq(b, d)) {
            let at = if same { self.time() } else { 0.0 };
            (self.base, self.name) = (Some(d.clone()), s.clips[clip].name.clone());
            self.play = Player::new(clip);
            self.jump(d, at);
            if !same {
                self.said.clear();
            }
        }
        self.said.iter_mut().for_each(|e| e.1 -= dt);
        self.said.retain(|e| e.1 > 0.0);
        if !self.on {
            return;
        }
        let dt = dt * self.speed;
        if self.wait > 0.0 {
            self.wait -= dt;
            if self.wait <= 0.0 {
                self.jump(d, 0.0);
            }
        } else {
            let said = &mut self.said;
            self.play.step(&s.clips, dt, |_, e| {
                if e != "end" {
                    said.push((e.into(), SAID));
                }
            });
            if self.play.done || self.play.clip != clip {
                self.play = Player::new(clip);
                self.play.finish(&s.clips);
                self.wait = REST;
            }
        }
        if let (Some(r), Some(p)) = (&mut self.rig, &s.puppet) {
            let k = 1.0 / s.texels.unwrap_or(32.0);
            r.step(p, &self.play, &s.clips, [Vec2::ZERO, Vec2::X * k, Vec2::Y * k], dt, |_, _| {});
        }
    }
}
