//! Einzelne Finger. Aufnahmen kennen nur eine Hand, die sich schließt: Daraus wird hier die Krümmung jedes Glieds.
//! Welche Knochen Finger sind, sagt ihr Name, wohin sie sich beugen, ihre Lage in Ruhe.
use super::{Helper, LOOSE, Way, twist::above};
use crate::anim::rig::Rig;
use glam::Vec3;

/// Krümmung der drei Glieder in einer Faust, Grad
const FIST: [f32; 3] = [72.0, 92.0, 58.0];
const THUMB: [f32; 3] = [20.0, 36.0, 48.0];

/// Krümmung eines Glieds, Bogenmaß. `c`: 0 = gestreckt, 1 = Faust
pub(super) fn bend(c: f32, joint: usize, thumb: bool) -> f32 {
    // Bis zur lockeren Hand wenig, dann schnell
    let part = if c < LOOSE { -0.05 + 0.27 * c / LOOSE } else { 0.22 + 0.78 * (c - LOOSE) / (1.0 - LOOSE) };
    (if thumb { THUMB } else { FIST })[joint].to_radians() * part
}
/// Finger in der Reihenfolge der Hand, der Daumen ist 0
fn finger(name: &str) -> Option<usize> {
    const NOT: [&str; 7] = ["string", "spring", "weapon", "attach", "nub", "_end", "ik_"];
    if NOT.iter().any(|w| name.contains(w)) {
        return None;
    }
    let words = [("thumb", 0), ("index", 1), ("mid", 2), ("ring", 3), ("pink", 4), ("little", 4)];
    if let Some(w) = words.iter().find(|w| name.contains(w.0)) {
        // Mittelhandknochen bleiben, wo sie sind. Beim Daumen ist er das erste Glied
        return (w.1 == 0 || !name.contains("meta")).then_some(w.1);
    }
    // Biped zählt: Finger0 ist der Daumen, Finger01 sein zweites Glied
    let n = name.split_once("finger")?.1.chars().next()?.to_digit(10)?;
    (n < 5).then_some(n as usize)
}
struct Digit {
    bone: usize,
    finger: usize,
    joint: usize,
    /// Richtung zum nächsten Glied in Ruhe
    dir: Vec3,
}
pub(super) fn find(r: &Rig) -> Vec<Helper> {
    (0..2).flat_map(|k| of_hand(r, k)).collect()
}
fn of_hand(r: &Rig, k: usize) -> Vec<Helper> {
    let hand = r.arm[k].c;
    let all: Vec<(usize, usize)> = r
        .loose
        .iter()
        .filter(|b| above(r, **b).any(|p| p == hand))
        .filter_map(|b| Some((*b, finger(&r.names[*b])?)))
        .collect();
    let same = |b: usize, f: usize| all.contains(&(b, f));
    let digits: Vec<Digit> = all
        .iter()
        .map(|&(bone, finger)| {
            let next = all.iter().find(|n| n.1 == finger && above(r, n.0).next() == Some(bone));
            let up = r.parent[bone] as usize;
            let dir = next.map_or(r.bind[bone] - r.bind[up], |n| r.bind[n.0] - r.bind[bone]);
            let joint = above(r, bone).take_while(|p| *p != hand).filter(|p| same(*p, finger)).count();
            Digit { bone, finger, joint, dir: dir.normalize_or(Vec3::NEG_Y) }
        })
        .collect();
    // Handfläche: quer zu den Fingern, vom Zeigefinger zum kleinen
    let base = |fingers: &[usize]| {
        fingers
            .iter()
            .find_map(|f| digits.iter().find(|d| d.finger == *f && d.joint == 0))
            .map(|d| (r.bind[d.bone], d.dir))
    };
    let side = if k == 0 { 1.0 } else { -1.0 };
    let wrist = r.bind[hand] - r.bind[r.arm[k].b];
    let (across, palm) = match (base(&[1, 2]), base(&[4, 3])) {
        (Some((a, d)), Some((b, _))) if a.distance(b) > 1e-4 => {
            let across = (b - a).normalize();
            (across, across.cross(d) * side)
        }
        // Wie in den Aufnahmen: Der Daumen zeigt nach vorne
        _ => (Vec3::Z, Vec3::Z.cross(wrist) * side),
    };
    let palm = palm.normalize_or(Vec3::NEG_Y);
    digits
        .iter()
        .filter(|d| d.joint < 3)
        .map(|d| {
            let thumb = d.finger == 0;
            // Der Daumen legt sich vor die Handfläche, die anderen rollen sich ein, der kleine am weitesten
            let to = if thumb { across * 0.75 + palm * 0.65 } else { palm };
            let much = if thumb { 1.0 } else { 0.94 + 0.04 * d.finger as f32 };
            let axis = d.dir.cross(to).normalize_or(Vec3::Z * side);
            Helper { bone: d.bone, way: Way::Finger { hand: k, axis, joint: d.joint, much, thumb } }
        })
        .collect()
}
