//! Einzelne Finger einer Datei finden und ihre Drehungen ablesen. Als gestreckt gilt, wie sie in der Ruhelage liegen.
use super::source::{Place, Source};
use glam::Quat;
use skald_asset::motion::{Digit, Hands, PARTS, SLOTS, digit, slot};

struct Finger {
    bone: usize,
    slot: usize,
    /// Dreht die Achsen der Hand in die des Knochens
    turn: Quat,
}
pub struct Fingers([Vec<Finger>; 2]);

impl Fingers {
    pub fn find(s: &Source, left: Option<usize>, right: Option<usize>) -> Self {
        Self([left, right].map(|hand| hand.map_or(vec![], |h| of_hand(s, h))))
    }
    /// `hand`: Drehung der Hand in der Datei und von dort in unsere Achsen
    pub fn read(&self, f: &[Place], hand: [Option<(Quat, Quat)>; 2]) -> Hands {
        if self.0.iter().all(Vec::is_empty) {
            return Hands::default();
        }
        let mut out = Hands::new(vec![Quat::IDENTITY; SLOTS]);
        for (k, all) in self.0.iter().enumerate() {
            let Some((q, turn)) = hand[k].filter(|_| !all.is_empty()) else { continue };
            for finger in 0..5 {
                let mut up = q * turn;
                for part in 0..PARTS {
                    let Some(d) = all.iter().find(|d| d.slot == slot(0, finger, part)) else { continue };
                    let now = f[d.bone].0 * d.turn * turn;
                    out.rot[slot(k, finger, part)] = (up.inverse() * now).normalize();
                    up = now;
                }
            }
        }
        out
    }
}
fn of_hand(s: &Source, hand: usize) -> Vec<Finger> {
    let ups =
        |b: usize| std::iter::successors(usize::try_from(s.parent[b]).ok(), |p| usize::try_from(s.parent[*p]).ok());
    let named: Vec<(usize, Digit)> = (0..s.names.len())
        .filter(|b| ups(*b).any(|p| p == hand))
        .filter_map(|b| Some((b, digit(&s.names[b])?)))
        .collect();
    let place = |&(bone, what): &(usize, Digit)| {
        let part = match what {
            Digit::Palm(_) => 0,
            Digit::Knuckle(_) => return None,
            Digit::Joint(_) => 1 + ups(bone).take_while(|p| *p != hand).filter(|p| named.contains(&(*p, what))).count(),
        };
        let turn = s.rest[bone].0.inverse() * s.rest[hand].0;
        (part < PARTS).then(|| Finger { bone, slot: slot(0, what.finger(), part), turn })
    };
    named.iter().filter_map(place).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    #[test]
    fn fingers_turn_against_the_joint_before() {
        let rest = Quat::from_rotation_z(0.3);
        let at = |a: f32, b: f32| {
            let one = Quat::from_rotation_x(a) * rest;
            vec![(Quat::IDENTITY, Vec3::ZERO), (one, Vec3::NEG_Y), (Quat::from_rotation_x(b) * one, Vec3::NEG_Y * 2.0)]
        };
        let s = Source {
            names: ["hand_l", "index1_l", "index2_l"].map(String::from).to_vec(),
            parent: vec![-1, 0, 1],
            rate: 30.0,
            rest: at(0.0, 0.0),
            frames: vec![],
        };
        let h = Fingers::find(&s, Some(0), None).read(&at(0.5, 0.7), [Some((Quat::IDENTITY, Quat::IDENTITY)), None]);
        let angle = |part: usize| h.rot[slot(0, 1, part)].to_scaled_axis().x;
        assert!((angle(1) - 0.5).abs() < 1e-4 && (angle(2) - 0.7).abs() < 1e-4, "{} {}", angle(1), angle(2));
        assert_eq!(Fingers::find(&s, None, None).read(&at(0.0, 0.0), [None; 2]), Hands::default());
    }
}
