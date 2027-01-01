use super::{Machine, Settings};
use crate::{
    input::{
        Device, Force, PLAYERS,
        wheel::{Goal, Reading},
    },
    texts::Texts,
};
use glam::Vec2;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rumble {
    pub strong: f32,
    pub weak: f32,
    pub secs: f32,
    pub pad: Option<u8>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    pub gpu_ms: f32,
    pub fps: f32,
    pub memory: [f32; 2],
    pub render: [u32; 2],
    pub output: [u32; 2],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pulls {
    Unknown,
    Normal,
    Reversed,
}
impl Pulls {
    pub fn of(flip: Option<bool>) -> Self {
        flip.map_or(Self::Unknown, |f| if f { Self::Reversed } else { Self::Normal })
    }
    pub fn name(self) -> &'static str {
        ["unknown", "normal", "reversed"][self as usize]
    }
}
#[derive(Clone, Debug, Default)]
pub struct Desk {
    pub settings: Settings,
    pub machine: Arc<Machine>,
    pub stats: Stats,
    pub player: bool,
    pub cursor: bool,
    pub seized: bool,
    pub backdrop: f32,
    pub apart: bool,
    pub pad: String,
    pub pads: [String; 4],
    pub sticks: [Vec2; 2],
    pub rumble: Vec<Rumble>,
    pub force: [Option<Force>; PLAYERS],
    pub wheel: String,
    pub invented: bool,
    pub learn: Option<Goal>,
    pub learned: Option<Goal>,
    pub missed: bool,
    pub reading: Option<Reading>,
    pub pulls: Option<Pulls>,
    pub listen: Option<Device>,
    pub heard: Option<String>,
    pub fewer: [f32; 2],
    pub crowd: bool,
    pub flows: usize,
    pub detect: bool,
    pub example: bool,
}
impl Desk {
    pub fn carry(&mut self, old: &Desk) {
        self.machine = old.machine.clone();
        if self.example || old.example {
            self.settings.saved = old.settings.saved.clone();
        } else {
            let scene = std::mem::take(&mut self.settings.scene);
            self.settings = Settings { flat: self.settings.flat, scene, ..old.settings.clone() };
        }
        (self.stats, self.detect, self.fewer, self.crowd) = (old.stats, old.detect, old.fewer, old.crowd);
        self.flows = old.flows;
        (self.player, self.apart, self.pads) = (old.player, old.apart, old.pads.clone());
        (self.pad, self.sticks) = (old.pad.clone(), old.sticks);
        (self.wheel, self.pulls, self.invented) = (old.wheel.clone(), old.pulls, old.invented);
    }
    pub fn no_force(&mut self) {
        if self.learn == Some(Goal::Force) {
            (self.learn, self.learned, self.missed) = (None, Some(Goal::Force), true);
        }
    }
    pub fn fresh(&self) -> bool {
        self.player && !self.settings.saved.welcomed
    }
    pub fn language(&self, t: &Texts) -> String {
        let s = &self.settings;
        let known = |l: &&str| t.languages.iter().any(|x| x == l);
        let own = (self.player || s.chosen("game.language")).then(|| s.language()).filter(known);
        own.unwrap_or(&t.source).into()
    }
    pub fn fov(&self, fov: f32) -> f32 {
        let own = self.settings.fov();
        if own == 0.0 { fov } else { fov + own * ((fov - 20.0) / 20.0).clamp(0.0, 1.0) }
    }
    pub fn playstation(&self) -> bool {
        match self.settings.get("controls.glyphs").text() {
            "playstation" => true,
            "xbox" => false,
            _ => self.machine.playstation,
        }
    }
}
