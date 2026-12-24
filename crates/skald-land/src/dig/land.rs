//! Was das Land zum Graben sagt: wie tief man kommt, wo man die Finger davon lässt und was darunter zum Vorschein kommt.
use super::{Dig, Dug, MOST};
use crate::{
    desc::{LandDesc, MOST_GROUNDS},
    land::{Land, Paint, Use},
    noise::smooth,
};
use glam::{Vec2, Vec3Swizzles};

/// Ab diesem Anteil zählt eine Stelle als aufgegraben, für Schritte, Räder und Klang
pub const BARE: f32 = 0.5;
/// So viel Erde bleibt über einer Höhle liegen, in Metern
const ROOF: f32 = 1.0;
/// So dicht wird das Land gefragt, in Metern. Um große Löcher gröber, denn eine Frage kostet Mikrosekunden
const FINE: f32 = 1.0;
const ACROSS: f32 = 12.0;

/// Wie tief man rund um ein Loch höchstens kommt, in Metern unter dem Land, und welcher Anteil einer Änderung gilt
pub struct Rooms {
    lo: Vec2,
    step: f32,
    n: usize,
    v: Vec<[f32; 2]>,
}
impl Rooms {
    pub fn new(d: &Dig, room: impl Fn(Vec2) -> [f32; 2]) -> Self {
        let reach = d.reach();
        let step = FINE.max(reach / ACROSS);
        let n = (reach * 2.0 / step).ceil() as usize + 2;
        let lo = d.at - reach;
        let at = |k: usize| lo + Vec2::new((k % n) as f32, (k / n) as f32) * step;
        Self { lo, step, n, v: (0..n * n).map(|k| room(at(k))).collect() }
    }
    /// Überall so tief, wie es geht
    pub fn free(d: &Dig) -> Self {
        Self::new(d, |_| [MOST, 1.0])
    }
    pub(super) fn at(&self, p: Vec2) -> [f32; 2] {
        let q = ((p - self.lo) / self.step).clamp(Vec2::ZERO, Vec2::splat(self.n as f32 - 1.001));
        let (i, j, f) = (q.x as usize, q.y as usize, q - q.floor());
        let k = j * self.n + i;
        std::array::from_fn(|c| {
            let line = |k: usize| self.v[k][c] + (self.v[k + 1][c] - self.v[k][c]) * f.x;
            line(k) + (line(k + self.n) - line(k)) * f.y
        })
    }
}
impl LandDesc {
    /// Was unter diesem Boden liegt, sonst er selbst
    pub fn under(&self, ground: usize) -> usize {
        let Some(g) = self.ground.get(ground).filter(|g| !g.under.is_empty()) else { return ground };
        self.ground.iter().position(|o| o.name == g.under).unwrap_or(ground)
    }
}
impl Land {
    pub fn rooms(&self, d: &Dig) -> Rooms {
        Rooms::new(d, |p| self.room(p))
    }
    fn room(&self, p: Vec2) -> [f32; 2] {
        let (mut low, mut share) = (MOST, 1.0f32);
        // Eine Straße ist ein eigenes Band und bliebe in der Luft hängen, ein Zaun auch
        for l in self.lines.iter().filter(|l| l.river.is_none()) {
            let half = l.widest * 0.5 + l.desc.shoulder();
            if let Some(n) = l.way.within(p, half + 2.0) {
                let half = l.way.at(n.s).width * 0.5 + l.desc.shoulder();
                share *= smooth(half + 0.3, half + 1.8, n.away);
            }
        }
        for v in &self.volumes {
            let (lo, hi) = (v.lo.xz(), v.hi.xz());
            let out = p.distance(p.clamp(lo, hi));
            if !v.hollow() {
                // Felsen und Bögen sind mit dem Boden verschmolzen, wie er einmal war
                share *= smooth(0.0, 1.5, out);
                continue;
            }
            share *= smooth(4.5, 7.0, v.away(p));
            if out > 0.0 || share <= 0.0 {
                continue;
            }
            let top = self.height(p, FINE, Use::Walk);
            let down = (0..).map(|k| k as f32 * 0.5).take_while(|d| *d < MOST && top - d > v.lo.y);
            if let Some(d) = { down }.find(|d| v.opens(p.extend(top - d).xzy())) {
                low = low.min((d - ROOF).max(0.0));
            }
        }
        if share > 0.0
            && let Some(k) = self.ground_at(p)
        {
            low = low.min(self.desc.ground[k].dig);
        }
        [low, share]
    }
    /// Wie [`Land::ground_at`], aber wo gegraben wurde, das Darunter
    pub fn ground_on(&self, p: Vec2, dug: Option<&Dug>) -> Option<usize> {
        let k = self.ground_at(p)?;
        Some(if dug.is_some_and(|d| d.bare(p) > BARE) { self.desc.under(k) } else { k })
    }
    /// Wie [`Land::kind_at`], aber wo gegraben wurde, das Darunter
    pub fn kind_on(&self, p: Vec2, dug: Option<&Dug>) -> &str {
        // Auf einer Straße gräbt niemand
        match dug.filter(|d| d.bare(p) > BARE).and_then(|d| self.ground_on(p, Some(d))) {
            Some(k) => &self.desc.ground[k].name,
            None => self.kind_at(p),
        }
    }
    /// Zu jedem Boden der, der darunter liegt
    pub(crate) fn unders(&self) -> [usize; MOST_GROUNDS] {
        std::array::from_fn(|k| self.desc.under(k))
    }
}
/// Wo die Decke des Bodens fort ist, liegt, was darunter ist
pub(crate) fn uncover(w: &mut Paint, under: &[usize; MOST_GROUNDS], bare: f32) {
    let old = *w;
    for (k, u) in under.iter().enumerate().filter(|(k, u)| k != *u) {
        w[k] -= old[k] * bare;
        w[*u] += old[k] * bare;
    }
}
