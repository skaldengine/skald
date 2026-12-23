//! Knie und Ellenbogen halten sich aus dem Fels: Sie drehen sich um die Linie zwischen ihren Nachbarn, bis sie davor sind.
use super::math::damp;
use glam::{Quat, Vec3};

/// Fels, an dem sich die Figur bewegt: hinter der Fläche durch `p`, bis zur Höhe `top`, höchstens `deep` tief
#[derive(Clone, Copy, Debug)]
pub struct Rock {
    pub p: Vec3,
    /// Zeigt aus dem Fels heraus
    pub n: Vec3,
    pub top: f32,
    pub deep: f32,
}
impl Rock {
    /// So hoch muss ein Fuß mindestens sein, der über eine Mauer schwingt: davor und dahinter steigt und sinkt er
    pub(super) fn over(&self, at: Vec3) -> f32 {
        let x = (self.p - at).dot(self.n);
        let off = (-0.07 - x).max(x - self.deep - 0.07).max(0.0);
        if self.deep < 2.0 { self.top + 0.03 - off * 1.6 } else { f32::MIN }
    }
    /// Neue Knickrichtung für das Gelenk `mid` zwischen `from` und `to`, wenn es dem Fels näher als `gap` kommt.
    /// `side`: dorthin weicht es lieber aus
    pub(super) fn bend(&self, from: Vec3, mid: Vec3, to: Vec3, side: Vec3, gap: f32) -> Option<Vec3> {
        // Beide Nachbarn sind schon darüber: dann ist oben frei, nicht vorn
        let (n, p, over) = if from.y.min(to.y) > self.top {
            (Vec3::Y, self.p.with_y(self.top), true)
        } else {
            (self.n, self.p, false)
        };
        let dir = (to - from).try_normalize()?;
        let c = from + dir * (mid - from).dot(dir);
        let r = mid.distance(c);
        let x = (self.p - mid).dot(self.n);
        if r < 0.01 || (x > self.deep && !over) {
            return None;
        }
        let e1 = (mid - c) / r;
        let e2 = dir.cross(e1);
        let e2 = if e2.dot(side) < 0.0 { -e2 } else { e2 };
        // Über der Kante ist Platz
        // Vor und hinter der Mauer lässt es allmählich nach
        let off = if over { (-x).max(x - self.deep).max(0.0) * 2.5 } else { ((mid.y - self.top) * 3.0).max(0.0) };
        let gap = gap - off;
        let need = (gap - (c - p).dot(n)) / r;
        let (a, b) = (e1.dot(n), e2.dot(n) + 1e-4);
        if a >= need {
            return None;
        }
        let (mid, wide) = (b.atan2(a), (need / a.hypot(b)).clamp(-1.0, 1.0).acos());
        let (lo, hi) = (mid - wide, mid + wide);
        // Der kürzere Weg, im Zweifel zur bevorzugten Seite
        let lo = lo.rem_euclid(std::f32::consts::TAU);
        let hi = (-hi).rem_euclid(std::f32::consts::TAU);
        let turn = if lo < hi + 0.5 { lo } else { -hi };
        Some(e1 * turn.cos() + e2 * turn.sin())
    }
    /// Ein Hand- oder Fußgelenk unter der Kante bleibt so weit davor
    pub(super) fn before(&self, at: Vec3, gap: f32) -> Vec3 {
        let x = (self.p - at).dot(self.n);
        if at.y > self.top || x > self.deep { at } else { at + self.n * (gap + x).max(0.0) }
    }
}
/// Knickrichtungen drehen sich weich um das Glied `line`, damit kein Knie springt. `now` ist die letzte, `None` am Anfang
pub(super) fn follow(now: &mut Option<Vec3>, line: Vec3, want: Vec3, dt: f32) -> Vec3 {
    let line = line.normalize_or(Vec3::Y);
    let flat = |v: Vec3| v.reject_from_normalized(line).try_normalize();
    let want = flat(want).unwrap_or_else(|| line.any_orthonormal_vector());
    let old = now.and_then(flat).unwrap_or(want);
    let angle = line.dot(old.cross(want)).atan2(old.dot(want));
    let new = Quat::from_axis_angle(line, angle * damp(28.0, dt)) * old;
    *now = Some(new);
    new
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::math::two_bone;
    #[test]
    fn knees_leave_the_rock_to_the_side() {
        // Wand bei z = 0, sie steht davor und das Knie will hinein
        let rock = Rock { p: Vec3::ZERO, n: Vec3::Z, top: 9.0, deep: 9.0 };
        let (hip, foot) = (Vec3::new(0.0, 1.0, 0.2), Vec3::new(0.0, 0.4, 0.15));
        for k in 0..40 {
            let foot = foot + Vec3::X * (k as f32 * 0.01 - 0.2);
            let (kn, an) = two_bone(hip, foot, 0.42, 0.42, Vec3::NEG_Z);
            assert!(kn.z < 0.0);
            let pole = rock.bend(hip, kn, an, Vec3::X, 0.06).unwrap();
            let (kn, _) = two_bone(hip, foot, 0.42, 0.42, pole);
            assert!((kn.z - 0.06).abs() < 1e-3 && kn.x > 0.0, "{kn}");
            assert!(rock.bend(hip, kn, an, Vec3::X, 0.05).is_none());
        }
    }
}
