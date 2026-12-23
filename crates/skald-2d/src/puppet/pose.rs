//! Von den Winkeln zu den Orten: jeder Knochen ab dem, an dem er hängt, und Glieder, die ein Ziel erreichen.
use super::{Bend, Puppet, Reach};
use glam::{Mat2, Vec2};

/// Was die Bewegung an einem Knochen ändert
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Local {
    /// Bogenmaß gegen den Uhrzeiger
    pub turn: f32,
    pub shift: Vec2,
    pub grow: Vec2,
}
impl Default for Local {
    fn default() -> Self {
        Self { turn: 0.0, shift: Vec2::ZERO, grow: Vec2::ONE }
    }
}
/// Wo ein Knochen liegt. `m` dreht und streckt, was an ihm hängt
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: Vec2,
    pub m: Mat2,
}
impl Puppet {
    pub fn places(&self, all: &[Local]) -> Vec<Place> {
        let mut out: Vec<Place> = Vec::with_capacity(self.bones.len());
        for (b, l) in self.bones.iter().zip(all) {
            let (from, up) = match b.on {
                Some(i) => (b.at - self.bones[i].at, out[i]),
                None => (b.at, Place { at: Vec2::ZERO, m: Mat2::IDENTITY }),
            };
            out.push(Place { at: up.at + up.m * (from + l.shift), m: up.m * Mat2::from_scale_angle(l.grow, l.turn) });
        }
        out
    }
    /// Ende eines Knochens
    pub fn end(&self, i: usize, p: &[Place]) -> Vec2 {
        p[i].at + p[i].m * (self.bones[i].to - self.bones[i].at)
    }
    /// Die Glieder so drehen, dass ihr Ende `goal` erreicht. Ist es zu weit, zeigen sie dorthin
    pub fn solve(&self, r: &Reach, goal: Vec2, all: &mut [Local]) {
        let p = self.places(all);
        let a = r.bones[0];
        let from = p[a].at;
        let way = goal - from;
        if way.length() < 1e-3 {
            return;
        }
        let Some(b) = r.bones.get(1).copied() else {
            let now = self.end(a, &p) - from;
            all[a].turn += now.angle_to(way);
            return;
        };
        let (upper, lower) = (p[b].at - from, self.end(b, &p) - p[b].at);
        let (u, l) = (upper.length().max(1e-3), lower.length().max(1e-3));
        // Kein `clamp`: Bei einem Knochen ohne Länge fallen beide Grenzen zusammen, gerundet auch umgekehrt
        let far = way.length().min(u + l - 1e-3).max((u - l).abs() + 1e-3);
        // Winkel zwischen Oberteil und dem Weg zum Ziel, aus den drei Seiten
        let open = ((u * u + far * far - l * l) / (2.0 * u * far)).clamp(-1.0, 1.0).acos();
        let side = if r.bend == Bend::Front { open } else { -open };
        let knee = Vec2::from_angle(side).rotate(way.normalize()) * u;
        let first = upper.angle_to(knee);
        let end = way.normalize() * far - knee;
        all[a].turn += first;
        // Das Unterteil hat sich mit dem Oberteil schon gedreht
        all[b].turn += Vec2::from_angle(first).rotate(lower).angle_to(end);
    }
}
