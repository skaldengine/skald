//! Wer selbst läuft: ein Kasten, der genau bis an Wände rückt, Schrägen hinauf und hinunter geht, auf bewegten Böden
//! mitfährt und an Ecken nicht hängen bleibt. Kein Stoß, kein Rutschen, immer dasselbe Ergebnis.
use crate::solid::{Form, Solid, Solids};
use glam::Vec2;

/// Luft zwischen Kasten und Wand
pub(crate) const SKIN: f32 = 1e-3;

#[derive(Clone, Debug)]
pub struct Mover {
    /// Halbe Breite und halbe Höhe
    pub half: Vec2,
    pub vel: Vec2,
    /// Von oben gesehen: keine Schwere, kein Boden, dafür gleitet er um Ecken
    pub top_down: bool,
    /// So weit schiebt ihn eine Ecke zur Seite, statt ihn aufzuhalten
    pub corner: f32,
    /// Stufen bis zu dieser Höhe nimmt er im Gehen
    pub step: f32,
    /// Durchlässige Böden gerade nicht beachten
    pub drop: bool,
    pub ground: bool,
    /// Er steht auf einem durchlässigen Boden
    pub thin: bool,
    /// Worauf er steht: Nummer des Dings, 0 = die Karte
    pub on: u32,
    /// Steigung unter ihm, Höhe je Meter nach rechts
    pub slope: f32,
    /// −1 Wand links, 1 Wand rechts
    pub wall: f32,
    pub ceiling: bool,
    /// Zwischen zwei festen Dingen eingeklemmt
    pub crushed: bool,
    /// Was ihn beim letzten Gehen aufhielt und wie schnell er dorthin wollte, waagerecht und senkrecht. 0 = die Karte
    pub against: [(u32, f32); 2],
}
impl Mover {
    pub fn new(half: Vec2) -> Self {
        Self {
            half,
            vel: Vec2::ZERO,
            top_down: false,
            corner: 0.2,
            step: 0.0,
            drop: false,
            ground: false,
            thin: false,
            on: 0,
            slope: 0.0,
            wall: 0.0,
            ceiling: false,
            crushed: false,
            against: [(0, 0.0); 2],
        }
    }
    fn bounds(&self, at: Vec2) -> (Vec2, Vec2) {
        (at - self.half, at + self.half)
    }
    fn around(&self, all: &Solids, at: Vec2, me: u32, by: Vec2) -> Vec<Solid> {
        let reach = self.half + by.abs() + Vec2::splat(self.corner + self.step + 0.6);
        let mut near = all.near(at - reach, at + reach);
        near.retain(|s| s.owner == 0 || s.owner != me);
        near
    }
    /// Ein Schritt. `at` ist die Mitte des Kastens, zurück kommt die neue
    pub fn step(&mut self, all: &Solids, at: Vec2, me: u32, dt: f32) -> Vec2 {
        let by = self.vel * dt;
        let near = self.around(all, at, me, by);
        let at = self.ride(&near, at);
        self.go(near, at, by)
    }
    /// Nur mitfahren und sich schieben lassen, einmal je Bild. Das Gehen dazu ist [`Self::walk`]
    pub fn carry(&mut self, all: &Solids, at: Vec2, me: u32) -> Vec2 {
        let near = self.around(all, at, me, Vec2::ZERO);
        self.ride(&near, at)
    }
    /// Nur gehen, so oft in einem Bild, wie Eingaben da sind
    pub fn walk(&mut self, all: &Solids, at: Vec2, me: u32, dt: f32) -> Vec2 {
        let by = self.vel * dt;
        let near = self.around(all, at, me, by);
        self.go(near, at, by)
    }
    fn go(&mut self, mut near: Vec<Solid>, mut at: Vec2, by: Vec2) -> Vec2 {
        if near.iter().any(Solid::is_cell) {
            if self.top_down {
                return self.glide(&near, at, by);
            }
            // Von der Seite zählt das ganze Rechteck
            near.iter_mut().filter(|s| s.is_cell()).for_each(|s| s.form = Form::Box);
        }
        let was = self.ground;
        (self.wall, self.ceiling, self.ground, self.against) = (0.0, false, false, [(0, 0.0); 2]);
        at = self.across(&near, at, by, was);
        self.vertical(&near, at, by, was)
    }
    /// Bewegte Dinge: Wer darauf steht, fährt mit, wer im Weg steht, wird geschoben
    fn ride(&mut self, near: &[Solid], mut at: Vec2) -> Vec2 {
        self.crushed = false;
        let still: Vec<Solid> = near.iter().filter(|s| s.drift == Vec2::ZERO).copied().collect();
        for s in near.iter().filter(|s| s.drift != Vec2::ZERO) {
            // `s` ist schon dort, wo es in diesem Schritt hinkommt
            let ridden = self.ground && self.on == s.owner && s.owner != 0;
            if ridden {
                at = shove(&still, self.half, at, s.drift);
                continue;
            }
            let (a, b) = self.bounds(at);
            if s.one_way || !s.meets(a, b) {
                continue;
            }
            // Auf dem kürzesten Weg hinaus, den die Bewegung des Dings erlaubt
            let x = if s.drift.x > 0.0 { s.max.x - a.x + SKIN } else { s.min.x - b.x - SKIN };
            let y = if s.drift.y > 0.0 { s.max.y - a.y } else { s.min.y - b.y - SKIN };
            // Fährt es schräg, landet mancher gerade darauf: Den hebt es, statt ihn bis an sein Ende zu schieben
            let aside = s.drift.y == 0.0 || s.drift.x != 0.0 && x.abs() < y.abs();
            let out = if aside { Vec2::X * x } else { Vec2::Y * y };
            let to = shove(&still, self.half, at, out);
            self.crushed |= (to - at - out).length() > 0.05;
            at = to;
        }
        at
    }
    /// Waagerecht
    fn across(&mut self, near: &[Solid], at: Vec2, by: Vec2, grounded: bool) -> Vec2 {
        let (lo, hi) = self.bounds(at);
        // Wie hoch er im Gehen kommt: Stufen, und neben einer Schräge das Stück bis zu ihrem Ende
        let slope = self.slope.abs() * (self.half.x + by.x.abs());
        let climb = if grounded && !self.top_down { self.step + slope + 0.03 } else { 0.0 };
        let (mut dx, mut stop) = (by.x, None);
        for s in near.iter().filter(|s| !s.one_way && !s.is_slope()) {
            if s.max.y <= lo.y + climb.max(1e-4) || s.min.y >= hi.y - 1e-4 {
                continue;
            }
            let room = if by.x > 0.0 { s.min.x - hi.x } else { lo.x - s.max.x };
            if room >= -0.05 && room - SKIN < dx.abs() {
                dx = (room - SKIN).max(0.0) * by.x.signum();
                stop = Some(*s);
            }
        }
        // Senkrechte Seite einer Schräge
        for s in near.iter().filter(|s| s.is_slope() && !s.one_way) {
            let side = s.top(if by.x > 0.0 { s.min.x } else { s.max.x });
            let room = if by.x > 0.0 { s.min.x - hi.x } else { lo.x - s.max.x };
            if side > lo.y + climb.max(0.02) && s.min.y < hi.y - 1e-4 && room >= -0.05 && room - SKIN < dx.abs() {
                dx = (room - SKIN).max(0.0) * by.x.signum();
                stop = Some(*s);
            }
        }
        let mut at = at + Vec2::X * dx;
        if let (Some(s), true) = (stop, by.x != 0.0) {
            self.wall = by.x.signum();
            let left = by.x.abs() - dx.abs();
            match self.round(near, at, s, Vec2::X * by.x.signum(), left) {
                Some(to) => {
                    at = to;
                    self.wall = 0.0;
                }
                None => self.lean(0, &s, by),
            }
        }
        at
    }
    /// An einer Ecke vorbeirutschen. `dir`: wohin er wollte, `left`: was vom Weg übrig ist
    fn round(&self, near: &[Solid], at: Vec2, s: Solid, dir: Vec2, left: f32) -> Option<Vec2> {
        if self.corner <= 0.0 || (!self.top_down && dir.y <= 0.0) {
            return None;
        }
        let (lo, hi) = self.bounds(at);
        let options = match dir.x != 0.0 {
            true => [Vec2::Y * (s.max.y - lo.y + SKIN), Vec2::Y * (s.min.y - hi.y - SKIN)],
            false => [Vec2::X * (s.max.x - lo.x + SKIN), Vec2::X * (s.min.x - hi.x - SKIN)],
        };
        options.into_iter().filter(|o| o.length() <= self.corner).find_map(|o| {
            // Beim Springen sofort, von oben gesehen so schnell, wie er geht
            let part = if self.top_down { o.clamp_length_max(left.max(1e-4)) } else { o };
            let free = |p: Vec2| {
                let (a, b) = self.bounds(p);
                !near.iter().any(|n| !n.one_way && n.meets(a, b))
            };
            (free(at + o + dir * 0.02) && free(at + part)).then_some(at + part)
        })
    }
    fn vertical(&mut self, near: &[Solid], at: Vec2, by: Vec2, was: bool) -> Vec2 {
        let (lo, hi) = self.bounds(at);
        let over = |s: &&Solid| s.min.x < hi.x - 1e-4 && s.max.x > lo.x + 1e-4;
        if by.y > 0.0 || self.top_down {
            if by.y == 0.0 {
                return at;
            }
            let (up, mut dy, mut stop) = (by.y > 0.0, by.y, None);
            for s in near.iter().filter(over).filter(|s| !s.one_way) {
                let room = if up { s.min.y - hi.y } else { lo.y - s.max.y };
                if room >= -0.05 && room - SKIN < dy.abs() {
                    dy = (room - SKIN).max(0.0) * by.y.signum();
                    stop = Some(*s);
                }
            }
            let mut at = at + Vec2::Y * dy;
            if let Some(s) = stop {
                match self.round(near, at, s, Vec2::Y * by.y.signum(), by.y.abs() - dy.abs()) {
                    Some(to) => at = to,
                    None => {
                        self.ceiling = up;
                        self.lean(1, &s, by);
                    }
                }
            }
            return at;
        }
        self.settle(near, at, by, was)
    }
    /// Nach unten: aufkommen, auf Schrägen bleiben, auf Stufen steigen
    fn settle(&mut self, near: &[Solid], at: Vec2, by: Vec2, was: bool) -> Vec2 {
        let (lo, hi) = self.bounds(at);
        let feet = lo.y;
        // Wer schon stand, haftet auch, wenn der Boden unter ihm wegsinkt
        let stick = if was { by.x.abs() * 1.5 + 0.03 } else { 0.0 };
        let climb = if was { self.step + (by.x.abs() + self.half.x) * 1.05 + 0.03 } else { 0.05 };
        let mut best: Option<(f32, Solid)> = None;
        let mut put = |y: f32, s: &Solid| {
            if best.is_none_or(|b| y > b.0 + 1e-5) {
                best = Some((y, *s));
            }
        };
        // Mitte über einer Schräge: Der Boden daneben, aus dem sie kommt, trägt ihn nicht mehr
        let below = |s: &Solid| at.x > s.min.x + 1e-4 && at.x < s.max.x - 1e-4 && was;
        let ramp =
            near.iter().filter(|s| s.is_slope() && below(s)).find(|s| (s.top(at.x) - feet).abs() < stick + climb);
        let left = |s: &Solid| !below(s) && ramp.is_some_and(|r| r.max.y + 1e-3 >= s.max.y);
        for s in near.iter().filter(|s| !(s.one_way && self.drop)) {
            let on = s.min.x < hi.x - 1e-4 && s.max.x > lo.x + 1e-4;
            let mid = at.x >= s.min.x - 1e-4 && at.x <= s.max.x + 1e-4;
            match s.form {
                Form::Box if on && !left(s) => {
                    let y = s.max.y;
                    // Mit der Mitte darüber darf er die Stufe hinauf, die er im Gehen übersehen hat
                    let high = if s.one_way {
                        1e-3
                    } else if mid && was {
                        climb.min(self.step + 0.35)
                    } else {
                        2e-3
                    };
                    if y <= feet + high && y >= feet + by.y - stick {
                        put(y, s);
                    }
                }
                Form::Slope(l, r) if mid => {
                    let y = s.top(at.x);
                    let more = (r - l).abs() / (s.max.x - s.min.x) * by.x.abs();
                    let high = if was { climb } else { 0.12 + more };
                    let stick = if was { stick + more } else { 0.0 };
                    if y <= feet + high && y >= feet + by.y - stick {
                        put(y, s);
                    }
                }
                _ => {}
            }
        }
        let Some((y, s)) = best else {
            (self.slope, self.on, self.thin) = (0.0, 0, false);
            return at + Vec2::Y * by.y;
        };
        self.ground = true;
        (self.on, self.thin) = (s.owner, s.one_way);
        self.vel.y = 0.0;
        self.slope = match s.form {
            Form::Box | Form::Cut(..) => 0.0,
            Form::Slope(l, r) => (r - l) / (s.max.x - s.min.x),
        };
        Vec2::new(at.x, y + self.half.y)
    }
}
/// Verschieben, höchstens bis zur nächsten Wand
fn shove(near: &[Solid], half: Vec2, at: Vec2, by: Vec2) -> Vec2 {
    let mut out = at;
    for axis in [Vec2::X, Vec2::Y] {
        let d = by.dot(axis);
        if d == 0.0 {
            continue;
        }
        let (lo, hi) = (out - half, out + half);
        let mut go = d.abs();
        for s in near.iter().filter(|s| !s.one_way && !s.is_slope()) {
            let cross = Vec2::ONE - axis;
            let side = (s.min - hi).dot(cross) < -1e-3 && (lo - s.max).dot(cross) < -1e-3;
            let room = if d > 0.0 { (s.min - hi).dot(axis) } else { (lo - s.max).dot(axis) };
            if side && room > -0.05 {
                go = go.min((room - SKIN).max(0.0));
            }
        }
        out += axis * go * d.signum();
    }
    out
}

#[cfg(test)]
#[path = "mover_tests.rs"]
mod tests;
