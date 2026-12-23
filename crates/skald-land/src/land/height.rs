//! Die Höhe an einer Stelle: Raster, feine Schichten, Flussbetten, Straßen. Was eine Straße aus dem Boden macht, steht
//! in `bank.rs`.
use super::{Land, beyond::banks};
use crate::{desc::LayerKind, mask::Setting, noise::smooth, shape::carve};
use glam::Vec2;

/// Wofür die Höhe gebraucht wird
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// Worauf man steht: Straßen liegen auf dem Boden
    Walk,
    /// Was gezeichnet wird: Unter dem Band einer Straße liegt der Boden etwas tiefer
    Draw,
}
/// Mehr als so weit draußen gilt nur noch, was die Schichten von selbst ergeben
const RETURN: f32 = 900.0;

impl Land {
    /// `least`: Abstand der Punkte, zwischen denen danach gerade Linien liegen. Feineres bleibt weg
    pub fn height(&self, p: Vec2, least: f32, to: Use) -> f32 {
        let h = self.soil(p, least);
        self.lay(p, h, least, to)
    }
    /// Ohne Straßen, aber mit Flussbetten
    pub(super) fn soil(&self, p: Vec2, least: f32) -> f32 {
        let mut h = self.rough(p, least);
        // Höhlen entstehen erst nach dem Boden, in dem sie liegen
        let s = Setting { volumes: &[], ..self.setting() };
        for l in &self.late {
            let new = l.apply(p, h, least, &s);
            let k = if matches!(l.d.kind, LayerKind::Rough | LayerKind::Crags) {
                banks(self.shore.as_ref(), p)
            } else {
                1.0
            };
            h += (new - h) * k;
        }
        self.beds(p, h, false)
    }
    /// Flussbetten, auf Wunsch mit ihrem Tal
    fn beds(&self, p: Vec2, mut h: f32, valley: bool) -> f32 {
        // Der spätere mündet in den früheren, dessen Bett gilt deshalb zuletzt
        for l in self.lines.iter().rev() {
            if let Some(r) = &l.river {
                h = carve(p, h, l, r, valley, self.shore.as_ref().map_or(f32::MAX, |s| s.linear(p)));
            }
        }
        h
    }
    /// Was das Raster weiß, und außerhalb seine Fortsetzung
    fn rough(&self, p: Vec2, least: f32) -> f32 {
        if self.field.covers(p) {
            return self.field.cubic(p);
        }
        let q = p.clamp(Vec2::splat(self.field.lo), Vec2::splat(self.field.hi()));
        let own = self.outside(p, least);
        let far = p.distance(q);
        if far >= RETURN {
            return own;
        }
        // Am Rand passt es genau an, weiter draußen klingt der Unterschied aus
        own + (self.field.cubic(q) - self.outside(q, least)) * (1.0 - smooth(0.0, RETURN, far))
    }
    fn outside(&self, p: Vec2, least: f32) -> f32 {
        let h = match self.far.as_ref().filter(|f| f.covers(p)) {
            Some(f) => f.cubic(p),
            None => {
                let s = Setting { field: None, far: None, maps: None, volumes: &[], ..self.setting() };
                self.early.iter().fold(self.desc.base, |h, l| l.apply(p, h, least, &s))
            }
        };
        // Draußen hat noch niemand Täler gegraben
        self.beds(p, h, true)
    }
    fn lay(&self, p: Vec2, mut h: f32, least: f32, to: Use) -> f32 {
        for l in self.lines.iter().filter(|l| l.river.is_none() && l.desc.shape() > 0.0) {
            // Zwischen so groben Punkten hat eine Straße keinen Platz
            if least <= l.widest + l.desc.blend {
                h = l.shape(p, h, least, to);
            }
        }
        h
    }
}
