//! Zustand der Knochenbewegungen einer Figur: Grundbewegung, Ebenen für einzelne Körperteile, feste Hände, Übergänge.
use super::{
    super::{clip::Clip, math::smooth},
    BoneClip, PoseSource, RigMap,
    body::Body,
    feet::Plant,
    hands::{Muzzle, Reach, Stock},
    inertia::{Inertia, Off},
    rail::{Arm, Rail},
    source::Drive,
};
use anyhow::Result;
use glam::Vec3;
use skald_asset::motion::{BonePose, Spot};
use std::{
    f32::consts::{PI, TAU},
    sync::Arc,
};

/// Eine Ebene neben den Aktionen, etwa Winken im Gehen oder ein zitternder Arm. Je Name eine.
#[derive(Clone)]
pub struct Overlay {
    pub name: String,
    pub clip: BoneClip,
    pub looped: bool,
    pub t: f32,
    pub speed: f32,
    pub w: f32,
    /// Ziel und Dauer des Ein- und Ausblendens
    pub goal: f32,
    pub fade: f32,
}
/// Eine Hand, die ein Skript führt
#[derive(Clone, Copy)]
pub(super) struct Hold {
    pub to: Reach,
    pub w: f32,
    pub goal: f32,
    pub fade: f32,
    pub rail: Rail,
}
#[derive(Clone)]
pub struct Motion {
    pub map: RigMap,
    pub base: Option<Box<dyn PoseSource>>,
    /// Die Grundbewegung ist nur eine Aufnahme als Grundhaltung und weicht der nächsten
    pub(super) plain: bool,
    pub overlays: Vec<Overlay>,
    pub(super) hold: [Option<Hold>; 2],
    pub(super) inertia: Inertia,
    pub(super) plants: [Plant; 2],
    /// Ergebnis der Text-Animationen, die gemischte Haltung und Platz zum Rechnen
    pub(super) key: BonePose,
    pub(super) now: BonePose,
    pub(super) spare: BonePose,
    pub(super) keyed: bool,
    /// Sie hängt, klettert oder schwimmt: Die Schlüssel führen sie allein
    pub(super) hung: bool,
    /// Im letzten Bild führte eine Aktion die Beine
    acted: bool,
    pub(super) body: Body,
    pub(super) two: Off,
    /// Ballen stehender Füße im letzten Bild, und wie schnell sie gerade rutschen, m/s
    pub(super) stood: [Option<Vec3>; 2],
    pub slide: f32,
    pub(super) stock: Stock,
    cut: Option<f32>,
    /// Platz der Figur im letzten Bild und wie weit die gezeigte daneben steht
    sim: Spot,
    pub(super) drift: Spot,
}

/// Winkel im Bogenmaß auf −π..π
pub fn wrap_rad(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
fn near(half: f32, dt: f32) -> f32 {
    1.0 - (-dt * std::f32::consts::LN_2 / half).exp()
}

impl Motion {
    pub fn new(map: RigMap) -> Self {
        Self {
            map,
            base: None,
            plain: false,
            overlays: vec![],
            hold: [None; 2],
            inertia: Inertia::default(),
            plants: Default::default(),
            key: BonePose::default(),
            now: BonePose::default(),
            spare: BonePose::default(),
            keyed: false,
            hung: false,
            acted: false,
            body: Body::new(),
            two: Off::default(),
            stood: [None; 2],
            slide: 0.0,
            stock: Stock::default(),
            cut: None,
            sim: Spot::default(),
            drift: Spot::default(),
        }
    }
    /// Wie der Körper sich dazu neigt, `[body]` in `moves/`
    pub fn shape(&mut self, d: super::BodyDesc) {
        self.body.desc = d;
    }
    /// Ab jetzt zeigt die Figur etwas anderes. Der Unterschied klingt in `fade` Sekunden aus.
    pub fn cut(&mut self, fade: f32) {
        self.cut = Some(self.cut.map_or(fade, |f| f.min(fade)));
    }
    pub(super) fn take_cut(&mut self) -> Option<f32> {
        self.cut.take()
    }
    /// Grundbewegung ersetzen, `None`: der errechnete Gang
    pub fn set_base(&mut self, s: Option<Box<dyn PoseSource>>, fade: f32) {
        (self.base, self.plain) = (s, false);
        self.cut(fade);
    }
    pub fn overlay(&mut self, name: &str, clip: Arc<Clip>, fade: f32, speed: f32, w: f32) -> Result<()> {
        let bones = clip.baked()?;
        let old = self.overlays.iter().position(|o| o.name == name).map(|k| self.overlays.remove(k).w);
        self.overlays.push(Overlay {
            name: name.into(),
            // Eine einzelne Haltung hat kein Ende
            looped: clip.looped || bones.len() < 0.05,
            clip: bones,
            t: 0.0,
            speed,
            w: old.unwrap_or(0.0),
            goal: w,
            fade: fade.max(0.01),
        });
        Ok(())
    }
    pub fn lift(&mut self, name: &str, fade: f32) {
        for o in self.overlays.iter_mut().filter(|o| o.name == name) {
            (o.goal, o.fade) = (0.0, fade.max(0.01));
        }
    }
    /// Hand `k` zu einem Ziel führen, `None` lässt sie los
    pub fn reach(&mut self, k: usize, to: Option<Reach>, fade: f32) {
        let fade = fade.max(0.01);
        match (to, &mut self.hold[k]) {
            (Some(to), h) => {
                let (w, rail) = h.map_or((0.0, Rail::default()), |h| (h.w, h.rail));
                *h = Some(Hold { to, w, goal: to.w, fade, rail })
            }
            (None, Some(h)) => (h.goal, h.fade) = (0.0, fade),
            _ => {}
        }
    }
    /// Das Ziel einer geführten Hand ist weitergezogen. `false`: Sie wurde losgelassen
    pub fn lead(&mut self, k: usize, pos: Vec3, rot: Option<glam::Quat>, bar: Option<Vec3>) -> bool {
        let Some(h) = self.hold[k].as_mut().filter(|h| h.goal > 0.0) else { return false };
        (h.to.pos, h.to.rot, h.to.bar) = (pos, rot, bar);
        true
    }
    /// Führt ein Skript gerade eine Hand?
    pub fn led_hands(&self) -> bool {
        self.stock.active() || self.hold.iter().any(Option::is_some)
    }
    /// Linke Hand an einen Ort der rechten Waffe legen und diese ausrichten, `None` nimmt es wieder weg
    pub fn grip(&mut self, at: Option<Vec3>, aim: Option<Muzzle>) {
        self.stock.set(at, aim);
    }
    /// Ziel einer geführten Hand in diesem Bild, und ob sie dort zufasst
    pub(super) fn holding(&mut self, k: usize, arm: &Arm, dt: f32) -> Option<(Reach, bool)> {
        let h = self.hold[k].as_mut()?;
        h.w += (h.goal - h.w).clamp(-dt / h.fade, dt / h.fade);
        let (mut r, mut firm) = (Reach { w: smooth(h.w), ..h.to }, true);
        if let Some(end) = h.to.bar {
            let (pos, rot, w) = h.rail.go([h.to.pos, end], arm, dt);
            (r.pos, r.rot, r.w, firm) = (pos, h.to.rot.or(Some(rot)), r.w * w, h.rail.firm());
        }
        if h.w <= 0.0 && h.goal <= 0.0 {
            self.hold[k] = None;
        }
        Some((r, firm))
    }
    /// Hat sie gerade Halt an der Welt? Dann blenden Bewegungen ineinander, statt einander abzulösen
    pub fn hangs(&self) -> bool {
        self.hung
    }
    /// Führt gerade eine Quelle die Figur?
    pub(super) fn led(&self) -> bool {
        self.base.as_ref().is_some_and(|b| !b.resting())
    }
    pub(super) fn place_yaw(&self) -> f32 {
        self.sim.yaw
    }
    /// Zeit der Ebenen. Was zu Ende ist, blendet aus.
    pub(super) fn step_overlays(&mut self, dt: f32) {
        for o in &mut self.overlays {
            o.t += dt * o.speed;
            if !o.looped && o.t > o.clip.len() - o.fade {
                o.goal = 0.0;
            }
            o.w += (o.goal - o.w).clamp(-dt / o.fade, dt / o.fade);
        }
        self.overlays.retain(|o| o.w > 0.0 || o.goal > 0.0);
    }
    pub fn shift(&mut self, by: Vec3) {
        self.sim.pos += by;
        self.stood = [None; 2];
        self.plants.iter_mut().for_each(|p| p.shift(by));
        self.hold.iter_mut().flatten().for_each(|h| {
            h.to.pos += by;
            h.to.bar.iter_mut().for_each(|b| *b += by);
        });
    }
    pub fn ride(&mut self, carry: &dyn Fn(Vec3) -> Vec3, turn: f32) {
        self.plants.iter_mut().for_each(|p| p.ride(carry));
        self.stood = [None; 2];
        self.sim = Spot { pos: carry(self.sim.pos), yaw: self.sim.yaw + turn.to_radians() };
    }
    /// Grundbewegung ein Bild weiter. `to`: Platz der Figur jetzt, `busy`: eine Aktion führt die Beine, und ob sie
    /// den ganzen Körper führt.
    pub(super) fn drive(&mut self, to: Spot, mut d: Drive, u: f32, (busy, hidden): (bool, bool), fresh: bool) {
        let jump = fresh || self.sim.pos.distance(to.pos) > 1.2 * u;
        let was = std::mem::replace(&mut self.sim, to);
        let ended = std::mem::replace(&mut self.acted, busy) && !busy;
        if jump {
            self.drift = Spot::default();
        }
        let Some(base) = &mut self.base else {
            self.drift = Spot::default();
            return;
        };
        // Aus Sicht der gezeigten Figur, nicht ihres Platzes
        d.turn = if d.dt > 1e-5 && !jump { wrap_rad(to.yaw - was.yaw) / d.dt } else { 0.0 };
        let see = Spot { pos: Vec3::ZERO, yaw: to.yaw + self.drift.yaw }.turn().inverse();
        (d.vel, d.want) = (see * d.vel / u, see * d.want / u);
        d.face = wrap_rad(d.face - self.drift.yaw);
        d.drift = Spot { pos: see * self.drift.pos / u, yaw: self.drift.yaw };
        d.slope = self.body.slope;
        d.brisk = d.brisk * self.body.desc.stride.clamp(0.0, 1.0) + self.body.brisk();
        if ended
            && !jump
            && let Some([a, b]) = self.inertia.recent(d.dt)
        {
            // Die Aktion ist vorbei: Der Gang setzt bei der Haltung ein, in der sie den Körper lässt
            let way = Spot { pos: see * (to.pos - was.pos) / u, yaw: wrap_rad(to.yaw - was.yaw) };
            base.pick_up(&a, &b, way, d.dt);
        }
        let mut way = base.step(&d);
        self.body.step(&d, way, jump);
        way.pos *= self.body.stride;
        // Ein Wechsel, den niemand sieht, darf die Aktion darüber nicht bremsen
        if let Some(c) = base.cut().filter(|_| !hidden) {
            self.cut = Some(self.cut.map_or(c, |f| f.min(c)));
        }
        if jump {
            return;
        }
        let free = base.may_drift() && !busy;
        if free {
            let shown = Spot { pos: was.pos + self.drift.pos, yaw: was.yaw + self.drift.yaw };
            let now = shown.then(Spot { pos: way.pos * u, yaw: way.yaw });
            self.drift = Spot { pos: (now.pos - to.pos).with_y(0.0), yaw: wrap_rad(now.yaw - to.yaw) };
        }
        self.settle(d.dt, u, way, free);
    }
    /// Die gezeigte Figur zu ihrem Platz ziehen: im Gehen nur um einen Teil des Wegs, dann fällt es nicht auf
    fn settle(&mut self, dt: f32, u: f32, way: Spot, free: bool) {
        let p = &mut self.drift;
        let (len, half) = (p.pos.length(), if free { 0.14 } else { 0.07 });
        let pull = len * near(half, dt);
        let most = if free { 0.35 * way.pos.length() * u + 0.06 * dt * u } else { f32::MAX };
        let room = 0.24 * u;
        let next = (len - pull.min(most)).min(if free { room } else { f32::MAX });
        p.pos *= if len > 1e-6 { next / len } else { 0.0 };
        let pull = p.yaw.abs() * near(half * 1.4, dt);
        let most = if free { 0.5 * way.yaw.abs() + 0.9 * dt } else { f32::MAX };
        let next = (p.yaw.abs() - pull.min(most)).min(if free { 1.25 } else { f32::MAX });
        p.yaw = p.yaw.signum() * next;
    }
}
