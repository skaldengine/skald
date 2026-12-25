//! Animationen abspielen: Grundhaltung, darüber Ebenen, die ein- und ausblenden, dazu Ereignisse und Weg.
use super::{animator::Animator, clip::Clip, math::smooth, motion::reached, pose::Pose};
use crate::scene::quat_deg;
use glam::Vec3;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(super) struct Playing {
    pub clip: Arc<Clip>,
    pub t: f32,
    pub speed: f32,
    w: f32,
    fade: f32,
    pub out: bool,
    hold: bool,
    /// Bis zu dieser Zeit gilt ein eigenes Tempo, danach dieses
    pub rush: Option<(f32, f32)>,
}
/// Die laufende Animation, wie ein Mitspieler sie kennen muss
pub struct Running<'a> {
    pub name: &'a str,
    pub t: f32,
    pub speed: f32,
    pub hold: bool,
    /// Am Ende stehen geblieben
    pub over: bool,
}
/// Überblendete Haltung und wie viel davon Animationen bestimmen
pub(super) struct Blend {
    pub pose: Pose,
    /// Stärkste Ebene, 0..1
    pub act: f32,
    /// Stärkste Ebene, die auch die Beine führt, 0..1
    pub full: f32,
}

impl Animator {
    pub fn play(&mut self, clip: Arc<Clip>, fade: f32, speed: f32, start: f32, hold: bool) {
        self.stop(fade);
        self.warp = None;
        self.moved = clip.sample(start).1;
        self.layers.push(Playing {
            clip,
            t: start,
            speed,
            w: if fade <= 0.0 || self.whole() { 1.0 } else { 0.0 },
            fade: fade.max(0.01),
            out: false,
            hold,
            rush: None,
        });
        self.finished = None;
    }
    /// Für den Editor: genau dieser Augenblick, ohne Übergang. `None`: nur die Grundhaltung
    pub fn show(&mut self, clip: Option<(Arc<Clip>, f32)>) {
        self.layers.clear();
        match clip {
            Some((c, t)) => self.play(c, 0.0, 0.0, t, true),
            None => self.stop(0.0),
        }
        self.reset();
    }
    pub fn stop(&mut self, fade: f32) {
        if let Some(m) = self.motion.as_mut().filter(|m| !m.hangs()) {
            // Mit Knochen wird nicht überblendet: Die neue Bewegung gilt sofort, der Unterschied klingt aus
            m.cut(fade);
            self.layers.clear();
        }
        for l in &mut self.layers {
            l.out = true;
            l.fade = fade.max(0.01);
        }
    }
    pub fn current(&self) -> Option<(&str, f32, f32)> {
        self.layers.last().filter(|l| !l.out).map(|l| (l.clip.name.as_str(), l.t, l.clip.len))
    }
    pub fn running(&self) -> Option<Running<'_>> {
        let l = self.layers.last().filter(|l| !l.out)?;
        let over = l.hold && !l.clip.looped && l.t >= l.clip.len;
        Some(Running { name: &l.clip.name, t: l.t, speed: l.speed, hold: l.hold, over })
    }
    /// Die laufende Animation an eine andere Stelle rücken, ohne dass Ereignisse dazwischen zählen
    pub fn seek(&mut self, t: f32) {
        if let Some(l) = self.layers.last_mut().filter(|l| !l.out) {
            l.t = t;
            self.moved = l.clip.sample(t).1;
        }
    }
    /// Wie stark Animationen die Haltung führen, 0..1
    pub fn acting(&self) -> f32 {
        self.layers.iter().fold(0.0, |a, l| a.max(smooth(l.w)))
    }
    /// Tempo der aktuellen Animation, ohne eine 1
    pub fn speed(&self) -> f32 {
        self.layers.last().filter(|l| !l.out).map_or(1.0, |l| l.speed)
    }
    pub fn set_speed(&mut self, s: f32) {
        if let Some(l) = self.layers.last_mut() {
            l.speed = s;
        }
    }
    pub fn mirror(&mut self, on: bool) {
        if self.mirrored != on {
            self.mirrored = on;
            self.glide();
        }
    }
    /// Grundhaltung wechseln, weich überblendet.
    pub fn set_base(&mut self, c: Arc<Clip>) {
        if c.name != self.base.name {
            if self.rest_on(&c, 0.3) {
                self.base = c;
                return;
            }
            self.old_base = Some((std::mem::replace(&mut self.base, c), 1.0));
        }
    }
    /// Zeit voranbringen. Gibt den Weg zurück, den die Animation in diesem Schritt vorgibt (Figurachsen).
    pub fn advance(&mut self, dt: f32) -> Vec3 {
        self.fired.clear();
        self.time += dt;
        let mut root = Vec3::ZERO;
        let n = self.layers.len();
        let (human, unit) = (self.rig.human(), self.rig.unit());
        for (i, l) in self.layers.iter_mut().enumerate() {
            let old = l.t;
            l.t += dt * l.speed;
            if let Some((_, s)) = l.rush.filter(|r| l.t >= r.0) {
                (l.speed, l.rush) = (s, None);
            }
            l.w = (l.w + if l.out { -dt } else { dt } / l.fade).clamp(0.0, 1.0);
            if i + 1 != n || l.out {
                continue;
            }
            let events = &l.clip.events;
            if l.clip.looped && l.t >= l.clip.len {
                l.t -= l.clip.len;
                self.fired.extend(events.iter().filter(|e| e.t >= old || e.t < l.t).cloned());
            } else {
                self.fired.extend(events.iter().filter(|e| e.t >= old && e.t < l.t).cloned());
            }
            if l.clip.looped {
                continue;
            }
            if let Some(b) = &l.clip.bones {
                let s = l.clip.travel(old, l.t);
                // Bei einem Menschen gilt die Aufnahme für seine Größe, bei allen anderen in Metern
                root = if human { s.pos } else { self.own.way(&l.clip, s.pos) / unit };
                self.turned += if b.turn { s.yaw } else { 0.0 };
            } else {
                let m = l.clip.sample(l.t).1;
                root = m - self.moved;
                self.moved = m;
            }
            if l.t >= l.clip.len && !l.hold {
                self.finished = Some(l.clip.name.clone());
                l.out = true;
                l.fade = 0.22;
                if let Some(m) = self.motion.as_mut().filter(|m| !m.hangs()) {
                    m.cut(l.fade);
                    l.w = 0.0;
                }
            }
        }
        self.layers.retain(|l| l.w > 0.0 || !l.out);
        root
    }

    /// Laufende Ebenen von unten nach oben: Animation, Zeit, Gewicht
    pub(super) fn playing(&self) -> impl Iterator<Item = (&Clip, f32, f32)> {
        self.layers.iter().map(|l| (&*l.clip, l.t, l.w))
    }
    /// Die vorige Grundhaltung ausblenden
    pub(super) fn age_base(&mut self, dt: f32) {
        self.old_base = self.old_base.take().map(|(c, w)| (c, w - dt * 3.5)).filter(|(_, w)| *w > 0.0);
    }
    pub(super) fn fade_base(&self, f: impl FnOnce(&Clip, f32, f32)) {
        if let Some((b, w)) = &self.old_base {
            f(b, self.time, smooth(*w).clamp(0.0, 1.0));
        }
    }

    /// Grundhaltung mit Atmung, darüber die Ebenen
    pub(super) fn blend(&mut self, dt: f32) -> Blend {
        let mut pose = self.base.sample(self.time).0;
        if let Some((b, w)) = &mut self.old_base {
            *w -= dt * 3.5;
            pose = pose.lerp(&b.sample(self.time).0, smooth(*w).clamp(0.0, 1.0));
            if *w <= 0.0 {
                self.old_base = None;
            }
        }
        let (mut act, mut full) = (0.0f32, 0.0f32);
        // Wer sich festhält, macht auch aus einer Aufnahme eine Haltung mit Zielen
        let hangs = self.motion.as_ref().is_some_and(|m| m.hangs());
        for l in self.layers.iter().filter(|l| l.clip.bones.is_none() || hangs) {
            let w = smooth(l.w);
            let p = match l.clip.bones.as_ref().filter(|_| l.clip.recorded()) {
                Some(b) => {
                    let mut p = Default::default();
                    b.sample(l.t, &mut p);
                    reached(&b.skel, &p)
                }
                None => l.clip.sample(l.t).0,
            };
            pose = pose.lerp2(&p, if l.clip.upper { 0.0 } else { w }, w);
            act = act.max(w);
            if !l.clip.upper {
                full = full.max(w);
            }
        }
        let br = (self.time * 1.55).sin();
        let calm = 1.0 - act * 0.7;
        pose.chest = pose.chest * quat_deg([0.0, br * 1.3 * calm, 0.0]);
        pose.hand[0].y += br * 0.006 * calm;
        pose.hand[1].y += br * 0.006 * calm;
        if self.mirrored {
            pose = pose.mirrored();
        }
        Blend { pose, act, full }
    }
}
