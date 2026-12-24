//! Einzelne Finger einer Aufnahme. Das gemeinsame Skelett kennt nur eine Hand, die sich schließt. Hat die Datei mehr,
//! stehen die Finger daneben: je Hand fünf mit Mittelhandknochen und drei Gliedern, in Ruhe gestreckt wie im Modell.
use super::pose::nlerp;
use glam::Quat;

/// Mittelhand und drei Glieder
pub const PARTS: usize = 4;
/// Plätze beider Hände
pub const SLOTS: usize = 2 * 5 * PARTS;

/// Knochen eines Fingers, der Daumen ist 0
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Digit {
    /// Mittelhandknochen, beim Daumen ist er das erste Glied
    Palm(usize),
    /// Hilfsknochen am Knöchel, dreht sich halb mit dem ersten Glied
    Knuckle(usize),
    Joint(usize),
}
impl Digit {
    pub fn finger(self) -> usize {
        match self {
            Self::Palm(f) | Self::Knuckle(f) | Self::Joint(f) => f,
        }
    }
}
/// Was ein Knochen unter einer Hand ist, an seinem Namen erkannt
pub fn digit(name: &str) -> Option<Digit> {
    const NOT: [&str; 7] = ["string", "spring", "weapon", "attach", "nub", "_end", "ik_"];
    let name = name.to_ascii_lowercase();
    if NOT.iter().any(|w| name.contains(w)) {
        return None;
    }
    let words = [("thumb", 0), ("index", 1), ("mid", 2), ("ring", 3), ("pink", 4), ("little", 4)];
    if let Some(w) = words.iter().find(|w| name.contains(w.0)) {
        return Some(match w.1 {
            0 => Digit::Joint(0),
            f if name.contains("knuckle") => Digit::Knuckle(f),
            f if name.contains("meta") || name.contains("inhand") => Digit::Palm(f),
            f => Digit::Joint(f),
        });
    }
    // Biped zählt: Finger0 ist der Daumen, Finger01 sein zweites Glied
    let n = name.split_once("finger")?.1.chars().next()?.to_digit(10)?;
    (n < 5).then_some(Digit::Joint(n as usize))
}
/// Platz eines Knochens. `part`: 0 = Mittelhand, 1–3 die Glieder
pub fn slot(hand: usize, finger: usize, part: usize) -> usize {
    (hand * 5 + finger) * PARTS + part
}

/// Drehung jedes Knochens zu seinem vorigen Glied, in den Achsen der Hand. Leer: Die Aufnahme kennt keine Finger
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hands {
    /// Wie sehr die linke und die rechte Hand aus einer Aufnahme kommen, 0..1
    pub known: [f32; 2],
    pub rot: Vec<Quat>,
}
impl Hands {
    pub fn new(rot: Vec<Quat>) -> Self {
        Self { known: [1.0; 2], rot }
    }
    pub fn copy(&mut self, o: &Self) {
        self.known = o.known;
        self.rot.clear();
        self.rot.extend_from_slice(&o.rot);
    }
    /// Zu `b` hin mischen, je Hand mit einem eigenen Anteil
    pub fn blend(&mut self, b: &Self, w: [f32; 2]) {
        if b.rot.len() == SLOTS && self.rot.len() != SLOTS {
            (self.known, self.rot) = ([0.0; 2], b.rot.clone());
        }
        for k in 0..2 {
            let (old, new) = (self.known[k] * (1.0 - w[k]), b.known[k] * w[k]);
            self.known[k] = old + new;
            if new > 0.0 {
                let u = new / (old + new);
                let range = slot(k, 0, 0)..slot(k, 0, 0) + SLOTS / 2;
                for (q, p) in self.rot[range.clone()].iter_mut().zip(&b.rot[range]) {
                    *q = if u >= 1.0 { *p } else { nlerp(*q, *p, u) };
                }
            }
        }
    }
    pub fn mirrored(&self) -> Self {
        let n = self.rot.len() / 2;
        let flip = |q: &Quat| Quat::from_xyzw(q.x, -q.y, -q.z, q.w);
        let rot = self.rot[n..].iter().chain(&self.rot[..n]).map(flip).collect();
        Self { known: [self.known[1], self.known[0]], rot }
    }
    /// So weit wirkt ein Fehler der Drehung
    pub(super) fn lever() -> impl Iterator<Item = f32> {
        (0..SLOTS).map(|i| [0.17, 0.09, 0.05, 0.03][i % PARTS])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_of_fingers() {
        for (n, want) in [
            ("mixamorig:LeftHandIndex2", Some(Digit::Joint(1))),
            ("LeftInHandRing", Some(Digit::Palm(3))),
            ("thumb_metacarpal_l", Some(Digit::Joint(0))),
            ("x_little_knuckle_r", Some(Digit::Knuckle(4))),
            ("Bip01 R Finger01", Some(Digit::Joint(0))),
            ("weapon_ring", None),
            ("hand_l", None),
        ] {
            assert_eq!(digit(n), want, "{n}");
        }
    }
    #[test]
    fn hands_come_and_go() {
        let bent = Hands::new(vec![Quat::from_rotation_x(1.0); SLOTS]);
        let mut a = Hands::default();
        a.blend(&bent, [0.0, 0.5]);
        assert_eq!(a.known, [0.0, 0.5]);
        // Vorher war nichts bekannt, also gilt die Aufnahme ganz
        assert!(a.rot[slot(1, 2, 1)].angle_between(bent.rot[0]) < 1e-4);
        a.blend(&Hands::default(), [1.0; 2]);
        assert_eq!(a.known, [0.0; 2]);
        let mut one = Hands { known: [1.0, 0.0], rot: vec![Quat::IDENTITY; SLOTS] };
        one.rot[0] = Quat::from_rotation_y(0.4);
        let m = one.mirrored();
        assert_eq!(m.known, [0.0, 1.0]);
        assert!(m.rot[SLOTS / 2].angle_between(Quat::from_rotation_y(-0.4)) < 1e-4);
    }
}
