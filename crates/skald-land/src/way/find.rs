//! Die nächste Stelle auf der Linie finden: erst die Kreise um je 32 Punkte, dann die Punkte der wenigen, die in Frage
//! kommen.
use super::{Block, Near, Point, Way};
use glam::{Vec2, Vec3Swizzles};

pub(super) const PACK: usize = 32;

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

impl Way {
    pub fn nearest(&self, p: Vec2) -> Near {
        // Obere Schranke: So nah ist sicher etwas. Dann nur noch, was näher sein kann
        let most = self.blocks.iter().map(|b| b.mid.distance(p) + b.r).fold(f32::MAX, f32::min);
        self.search(p, most).unwrap_or(Near { s: 0.0, side: 0.0, away: f32::MAX })
    }
    /// Nur wenn die Linie näher als `within` ist
    pub fn within(&self, p: Vec2, within: f32) -> Option<Near> {
        self.search(p, within).filter(|n| n.away <= within)
    }
    fn search(&self, p: Vec2, most: f32) -> Option<Near> {
        let mut best: Option<(f32, usize, f32)> = None;
        let mut limit = most * 1.0001 + 1e-3;
        for (k, b) in self.blocks.iter().enumerate() {
            if b.mid.distance_squared(p) > (limit + b.r).powi(2) {
                continue;
            }
            self.scan(p, k * PACK, ((k + 1) * PACK).min(self.points.len() - 1), &mut best);
            if let Some(b) = best {
                limit = limit.min(b.0.sqrt());
            }
        }
        best.map(|b| self.near(p, b))
    }
    /// Wie `nearest`, bleibt aber auf der Strecke um `s`: für Fahrzeuge, wo sich die Linie kreuzt oder in Schleifen
    /// dicht an sich selbst vorbeiführt
    pub fn follow(&self, p: Vec2, s: f32) -> Near {
        let (n, reach) = (self.points.len() - 1, 24usize.min(self.points.len() / 2));
        let mut mid = self.part(s).0;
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
            if gone + 1.5 < reach as f32 || end || b.1 == mid {
                return self.near(p, b);
            }
            mid = b.1;
        }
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
