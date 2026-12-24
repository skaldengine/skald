//! Einzelne Finger. Aufnahmen kennen nur eine Hand, die sich schließt: Daraus wird hier die Krümmung jedes Glieds.
//! Welche Knochen Finger sind, sagt ihr Name, wohin sie sich beugen, ihre Lage in Ruhe.
use super::{Helper, LOOSE, Way, twist::above};
use crate::anim::rig::Rig;
use glam::Vec3;
use skald_asset::motion::{Digit, digit};

/// Krümmung der drei Glieder in einer Faust, Grad
const FIST: [f32; 3] = [72.0, 92.0, 58.0];
const THUMB: [f32; 3] = [20.0, 36.0, 48.0];
/// Halbe Länge der Handfläche vor den Knöcheln, die etwas berührt, und die der drei Glieder, bei 1,80 m
const HALF: [f32; 4] = [0.018, 0.0225, 0.0135, 0.011];
/// So dick ist ein Finger auf der Innenseite
const FLESH: f32 = 0.009;

/// Krümmung eines Glieds, Bogenmaß. `c`: 0 = gestreckt, 1 = Faust
pub(super) fn bend(c: f32, joint: usize, thumb: bool) -> f32 {
    // Bis zur lockeren Hand wenig, dann schnell
    let part = if c < LOOSE { -0.05 + 0.27 * c / LOOSE } else { 0.22 + 0.78 * (c - LOOSE) / (1.0 - LOOSE) };
    (if thumb { THUMB } else { FIST })[joint].to_radians() * part
}
/// Krümmung eines Glieds, das auf etwas Rundem mit Radius `r` liegt: Davor und dahinter berührt jeweils die Mitte die
/// Rundung. `size`: halbe Länge des Glieds davor, seine eigene und die Dicke des Fingers
pub(super) fn wrap(r: f32, size: [f32; 3], joint: usize) -> f32 {
    let r = (r + size[2]).max(1e-3);
    ((size[0] / r).atan() + (size[1] / r).atan()).min(FIST[joint].to_radians() * 1.1)
}
/// Wie weit sich eine Hand um etwas mit Radius `r` schließt, wenn sie nur auf und zu kennt. Umkehrung von `bend`
pub(super) fn shut(r: f32) -> f32 {
    let all: f32 = (0..3).map(|j| wrap(r, [HALF[j], HALF[j + 1], FLESH], j)).sum();
    let part = all / FIST.iter().sum::<f32>().to_radians();
    let c = if part < 0.22 { (part + 0.05) / 0.27 * LOOSE } else { LOOSE + (part - 0.22) / 0.78 * (1.0 - LOOSE) };
    c.clamp(0.0, 1.0)
}
struct Bone {
    bone: usize,
    finger: usize,
    joint: usize,
    /// Richtung zum nächsten Glied in Ruhe
    dir: Vec3,
    /// Halbe Länge des Glieds davor und dieses, Dicke
    size: [f32; 3],
}
impl Rig {
    /// Hat er einzelne Finger, nicht nur einen Knochen für alle?
    pub fn has_fingers(&self) -> bool {
        self.helpers.iter().any(|h| matches!(h.way, Way::Finger { .. }))
    }
}
pub(super) fn find(r: &Rig) -> Vec<Helper> {
    (0..2).flat_map(|k| of_hand(r, k)).collect()
}
fn of_hand(r: &Rig, k: usize) -> Vec<Helper> {
    let hand = r.arm[k].c;
    let named: Vec<(usize, Digit)> = r
        .loose
        .iter()
        .filter(|b| above(r, **b).any(|p| p == hand))
        .filter_map(|b| Some((*b, digit(&r.names[*b])?)))
        .collect();
    let all: Vec<(usize, usize)> =
        named.iter().filter(|n| matches!(n.1, Digit::Joint(_))).map(|n| (n.0, n.1.finger())).collect();
    let same = |b: usize, f: usize| all.contains(&(b, f));
    let digits: Vec<Bone> = all
        .iter()
        .map(|&(bone, finger)| {
            let next = all.iter().find(|n| n.1 == finger && above(r, n.0).next() == Some(bone));
            let up = r.parent[bone] as usize;
            let dir = next.map_or(r.bind[bone] - r.bind[up], |n| r.bind[n.0] - r.bind[bone]);
            let joint = above(r, bone).take_while(|p| *p != hand).filter(|p| same(*p, finger)).count();
            let u = r.unit();
            let before = if joint == 0 { HALF[0] * u } else { r.bind[bone].distance(r.bind[up]) * 0.5 };
            // Hinter dem letzten Glied kommt nichts mehr, es ist etwas kürzer als das davor
            let own = if next.is_some() { dir.length() * 0.5 } else { before * 0.8 };
            Bone { bone, finger, joint, dir: dir.normalize_or(Vec3::NEG_Y), size: [before, own, FLESH * u] }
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
    // Der Daumen legt sich vor die Handfläche, die anderen rollen sich ein, der kleine am weitesten
    let way = |finger: usize, dir: Vec3| {
        let thumb = finger == 0;
        let to = if thumb { across * 0.75 + palm * 0.65 } else { palm };
        let much = if thumb { 1.0 } else { 0.94 + 0.04 * finger as f32 };
        (dir.cross(to).normalize_or(Vec3::Z * side), much)
    };
    let mut out = vec![];
    for d in digits.iter().filter(|d| d.joint < 3) {
        let (axis, much) = way(d.finger, d.dir);
        // Fehlt der Mittelhandknochen, nimmt das erste Glied dessen Drehung mit
        let whole = !named.contains(&(r.parent[d.bone] as usize, Digit::Palm(d.finger)));
        let way = Way::Finger { hand: k, axis, joint: d.joint, much, finger: d.finger, size: d.size, whole };
        out.push(Helper { bone: d.bone, way });
    }
    for &(bone, what) in &named {
        let root = digits.iter().find(|d| d.finger == what.finger() && d.joint == 0);
        out.extend(match (what, root) {
            (Digit::Palm(finger), _) => Some(Helper { bone, way: Way::Palm { hand: k, finger } }),
            (Digit::Knuckle(finger), Some(d)) => {
                let (axis, much) = way(finger, d.dir);
                Some(Helper { bone, way: Way::Knuckle { hand: k, finger, axis, much } })
            }
            _ => None,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thin_things_need_a_fist_and_walls_a_flat_hand() {
        let all = [0.004, 0.015, 0.03, 0.06, 0.2, 5.0].map(shut);
        assert!(all.windows(2).all(|w| w[0] > w[1]), "{all:?}");
        assert!(all[1] > 0.8 && all[5] < 0.1, "{all:?}");
        // Mit derselben Hand krümmt `bend` zusammen so viel wie `wrap`
        for r in [0.02, 0.05, 0.3] {
            let a: f32 = (0..3).map(|j| wrap(r, [HALF[j], HALF[j + 1], FLESH], j)).sum();
            let b: f32 = (0..3).map(|j| bend(shut(r), j, false)).sum();
            assert!((a - b).abs() < 0.01, "{r}: {a} {b}");
        }
    }
}
