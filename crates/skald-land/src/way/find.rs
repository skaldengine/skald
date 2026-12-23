//! Die nächste Stelle auf der Linie finden: erst die Kreise um je 512 Punkte, dann die um je 32, dann die Punkte der
//! wenigen, die in Frage kommen.
use super::{Block, Near, Point, Way};
use glam::{Vec2, Vec3Swizzles};

pub(super) const PACK: usize = 32;
/// So viele Blöcke bilden eine Gruppe
const GROUP: usize = 16;

pub(super) fn blocks(points: &[Point]) -> Vec<Block> {
    let one = |k: usize| {
        let p = &points[k * PACK..((k + 1) * PACK + 1).min(points.len())];
        let lo = p.iter().map(|p| p.pos.xz()).reduce(Vec2::min).unwrap_or_default();
        let hi = p.iter().map(|p| p.pos.xz()).reduce(Vec2::max).unwrap_or_default();
        let mid = (lo + hi) * 0.5;
        Block {
            mid,
            r: p.iter().map(|p| p.pos.xz().distance(mid)).fold(0.0, f32::max),
            width: p.iter().map(|p| p.width).fold(0.0, f32::max),
        }
    };
    (0..(points.len() - 1).div_ceil(PACK)).map(one).collect()
}
/// Kreise um je 16 Blöcke
pub(super) fn groups(blocks: &[Block]) -> Vec<Block> {
    let one = |b: &[Block]| {
        let mid = b.iter().map(|b| b.mid).sum::<Vec2>() / b.len() as f32;
        let r = b.iter().map(|b| b.mid.distance(mid) + b.r).fold(0.0, f32::max);
        Block { mid, r, width: b.iter().map(|b| b.width).fold(0.0, f32::max) }
    };
    blocks.chunks(GROUP).map(one).collect()
}

impl Way {
    pub fn nearest(&self, p: Vec2) -> Near {
        // Obere Schranke: So nah ist sicher etwas. Dann nur noch, was näher sein kann
        let most = self.groups.iter().map(|b| b.mid.distance(p) + b.r).fold(f32::MAX, f32::min);
        self.search(p, most).unwrap_or(Near { s: 0.0, side: 0.0, away: f32::MAX })
    }
    /// Nur wenn die Linie näher als `within` ist
    pub fn within(&self, p: Vec2, within: f32) -> Option<Near> {
        self.search(p, within).filter(|n| n.away <= within)
    }
    fn search(&self, p: Vec2, most: f32) -> Option<Near> {
        let mut best: Option<(f32, usize, f32)> = None;
        let mut limit = most * 1.0001 + 1e-3;
        let far = |b: &Block, limit: f32| b.mid.distance_squared(p) > (limit + b.r).powi(2);
        // Mit dem Block beginnen, dessen Mitte am nächsten ist: Danach fallen fast alle anderen weg
        let close = |all: &[Block]| {
            let d = |b: &Block| b.mid.distance_squared(p);
            (0..all.len()).min_by(|a, b| d(&all[*a]).total_cmp(&d(&all[*b])))
        };
        let end = |g: usize| ((g + 1) * GROUP).min(self.blocks.len());
        let first = (0..self.groups.len()).filter(|g| !far(&self.groups[*g], limit));
        let d = |g: usize| self.groups[g].mid.distance_squared(p);
        let first = first.min_by(|a, b| d(*a).total_cmp(&d(*b)))?;
        let mut look = |k: usize, limit: &mut f32| {
            if !far(&self.blocks[k], *limit) {
                self.scan(p, k * PACK, ((k + 1) * PACK).min(self.points.len() - 1), &mut best);
                if let Some(b) = best {
                    *limit = limit.min(b.0.sqrt());
                }
            }
        };
        let begin = first * GROUP + close(&self.blocks[first * GROUP..end(first)])?;
        look(begin, &mut limit);
        for g in 0..self.groups.len() {
            if !far(&self.groups[g], limit) {
                (g * GROUP..end(g)).filter(|k| *k != begin).for_each(|k| look(k, &mut limit));
            }
        }
        best.map(|b| self.near(p, b))
    }
    /// Wie `nearest`, bleibt aber auf der Strecke um `s`: für Fahrzeuge, wo sich die Linie kreuzt oder in Schleifen
    /// dicht an sich selbst vorbeiführt
    pub fn follow(&self, p: Vec2, s: f32) -> Near {
        let (n, reach) = (self.points.len() - 1, 24usize.min(self.points.len() / 2));
        let (mut mid, mut last) = (self.part(s).0, f32::MAX);
        loop {
            let mut best = None;
            if self.closed {
                for i in 0..=reach * 2 {
                    let k = (mid + n + i - reach) % n;
                    self.scan(p, k, k + 1, &mut best);
                }
            } else {
                self.scan(p, mid.saturating_sub(reach), (mid + reach).min(n), &mut best);
            }
            let Some(b) = best else { return self.nearest(p) };
            // Am Rand des Suchbereichs geht es vielleicht noch weiter
            let gone = (self.ahead(mid as f32 * self.step, b.1 as f32 * self.step) / self.step).abs();
            let end = !self.closed && (b.1 == 0 || b.1 + 1 >= n);
            // Ohne diese Bedingung liefe es im Kreis, wenn überall gleich weit ist oder `p` keine Zahl
            let nearer = b.0 < last;
            if gone + 1.5 < reach as f32 || end || b.1 == mid || !nearer {
                return self.near(p, b);
            }
            (mid, last) = (b.1, b.0);
        }
    }
    /// Wo die Linie noch einmal vorbeikommt: die nächste Stelle innerhalb von `within`, die auf ihr mindestens `gap`
    /// Meter von `s` entfernt ist und an der sie wirklich vorbeiläuft, statt nur näher zu kommen
    pub fn again(&self, p: Vec2, s: f32, gap: f32, within: f32) -> Option<Near> {
        let on = |i: usize| {
            let (a, b) = (self.points[i].pos.xz(), self.points[i + 1].pos.xz());
            let ab = b - a;
            ((p - a).dot(ab) / ab.length_squared().max(1e-9), a, ab)
        };
        let mut best: Option<(f32, usize, f32)> = None;
        let mut limit = within;
        for (k, b) in self.blocks.iter().enumerate() {
            if b.mid.distance_squared(p) > (limit + b.r).powi(2) {
                continue;
            }
            for i in k * PACK..((k + 1) * PACK).min(self.points.len() - 1) {
                let (t, a, ab) = on(i);
                // Zwischen zwei Stücken: am Ende des einen vorbei, vor dem Anfang des nächsten
                let knee = t < 0.0 && i > 0 && on(i - 1).0 > 1.0;
                if !knee && !(0.0..=1.0).contains(&t) {
                    continue;
                }
                let t = t.max(0.0);
                let d = (a + ab * t).distance_squared(p);
                if d <= limit * limit && self.ahead(s, (i as f32 + t) * self.step).abs() >= gap {
                    limit = d.sqrt();
                    best = Some((d, i, t));
                }
            }
        }
        best.map(|b| self.near(p, b))
    }
    /// Stücke `from`..`to` prüfen. Ergebnis: Abstand im Quadrat, Nummer des Stücks, Anteil darauf
    fn scan(&self, p: Vec2, from: usize, to: usize, best: &mut Option<(f32, usize, f32)>) {
        for i in from..to {
            let (a, b) = (self.points[i].pos.xz(), self.points[i + 1].pos.xz());
            let (ab, ap) = (b - a, p - a);
            let t = (ap.dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let d = (ap - ab * t).length_squared();
            if best.is_none_or(|x| d < x.0) {
                *best = Some((d, i, t));
            }
        }
    }
    fn near(&self, p: Vec2, (d, i, t): (f32, usize, f32)) -> Near {
        let (a, b) = (self.points[i].pos.xz(), self.points[i + 1].pos.xz());
        let along = (b - a).normalize_or(Vec2::NEG_Y);
        // Rechts von −z ist +x
        let side = (p - a.lerp(b, t)).dot(Vec2::new(-along.y, along.x));
        let away = d.sqrt();
        let s = (i as f32 + t) * self.step;
        // An den Enden zählt der Versatz quer, in der Mitte der ganze Abstand: Knicke machen sonst kleine Fehler
        let inside = self.closed || (s > 0.0 && s < self.length());
        Near { s, side: if inside { away.copysign(side) } else { side }, away }
    }
    /// Kommt die Linie samt ihrer halben Breite und `extra` in dieses Rechteck?
    pub fn touches(&self, lo: Vec2, hi: Vec2, extra: f32) -> bool {
        let close = |b: &Block| {
            let r = b.r + b.width * 0.5 + extra;
            b.mid.clamp(lo, hi).distance_squared(b.mid) <= r * r
        };
        self.blocks.iter().any(close)
    }
}
