//! Die Ferse hebt sich, wenn das Bein nicht reicht: Bergauf und auf Stufen rollt der hintere Fuß über den Ballen ab,
//! statt vom Boden gezogen zu werden. Eine Stufe hinab tastet der vordere Fuß mit dem Ballen zuerst.
use super::{
    super::{
        animator::{Animator, Frame},
        legs::Foot,
        math::smooth,
    },
    feet::{Plant, ball_of},
    map::RigMap,
};
use glam::{Quat, Vec3};
use skald_asset::motion::Human as H;

/// Weiter hebt sich die Ferse dafür nicht, Bogenmaß
const MOST: f32 = 0.85;
/// Bis zu diesem Anteil seiner Länge darf sich das Bein strecken
const FULL: f32 = 0.97;

/// So weit muss die Ferse hoch, damit das Gelenk höchstens `long` von `hip` weg ist. `arm`: Gelenk vom Ballen aus
fn lift(hip: Vec3, ball: Vec3, arm: Vec3, side: Vec3, long: f32) -> f32 {
    let far = |a: f32| hip.distance(ball + Quat::from_axis_angle(side, -a) * arm) - long;
    if far(0.0) <= 0.0 {
        return 0.0;
    }
    // Reicht auch das nicht, dorthin, wo es am nächsten ist: Dahinter ginge das Gelenk schon wieder weg
    let near = (1..=8).map(|k| k as f32 / 8.0 * MOST).fold(0.0, |b, a| if far(a) < far(b) { a } else { b });
    if far(near) > 0.0 {
        return near;
    }
    let (mut a, mut b) = (0.0, near);
    for _ in 0..10 {
        let m = (a + b) * 0.5;
        if far(m) > 0.0 { a = m } else { b = m }
    }
    b
}

impl Animator {
    /// Stehende Füße, zu denen das Bein von hier aus nicht reicht, auf den Ballen stellen. Dazu, wie weit sie gedreht
    /// sind: Die Zehen bleiben liegen. `down`: Auch der vordere streckt sich, wenn er tiefer auftritt, als der Körper
    /// steht. Wie weit die Hüfte sinken soll, wird ohne das bestimmt, sonst bliebe sie oben
    pub(super) fn on_toes(
        &self,
        f: &Frame,
        map: &RigMap,
        plants: &[Plant; 2],
        feet: &[Foot; 2],
        down: bool,
    ) -> [(Foot, Quat); 2] {
        [0, 1].map(|k| {
            let mut foot = feet[k];
            let leg = [H::LEG[k], H::SHIN[k], H::FOOT[k]].map(|i| map.bone[i]);
            let [Some(a), Some(b), Some(c)] = leg else { return (foot, Quat::IDENTITY) };
            let stands = plants[k].standing().is_some();
            // Auch in der Luft schon, sonst knickte der Fuß beim Auftreten um
            let step = if down { smooth(((f.i.pos.y - foot.level) / (0.12 * f.u)).clamp(0.0, 1.0)) } else { 0.0 };
            if !stands && step <= 0.0 {
                return (foot, Quat::IDENTITY);
            }
            let long = (f.off(b, a).length() + f.off(c, b).length()) * FULL;
            let arm = foot.rot * -ball_of(f, map, k);
            let (ball, side) = (foot.ankle - arm, foot.rot * Vec3::X);
            // Sonst nur der hintere Fuß: Vorn setzt die Ferse auf, auch wenn das Bein gestreckt ist
            let hip = self.global[a].1;
            let behind = (ball - hip).dot(f.ry * Vec3::Z) / (0.12 * f.u);
            let part = if stands { smooth(behind.clamp(0.0, 1.0)) } else { 0.0 }.max(step);
            let roll = Quat::from_axis_angle(side, -lift(hip, ball, arm, side, long) * part);
            (foot.ankle, foot.rot) = (ball + roll * arm, roll * foot.rot);
            (foot, roll)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_heel_rises_only_as_far_as_needed() {
        // Ballen 60 cm hinter der Hüfte, Gelenk 14 cm dahinter und 5 cm höher
        let (hip, ball, arm) = (Vec3::Y * 0.8, Vec3::Z * 0.6, Vec3::new(0.0, 0.055, 0.14));
        assert_eq!(lift(hip, ball, arm, Vec3::X, 1.2), 0.0);
        let at = |a: f32| hip.distance(ball + Quat::from_axis_angle(Vec3::X, -a) * arm);
        let flat = at(0.0);
        let a = lift(hip, ball, arm, Vec3::X, flat - 0.05);
        assert!(a > 0.05 && (at(a) - (flat - 0.05)).abs() < 1e-3, "{a} {} {flat}", at(a));
        // Unerreichbar: so nah wie es geht, und nicht weiter gedreht, als ein Fuß es kann
        let a = lift(hip, ball, arm, Vec3::X, 0.2);
        assert!(a > 0.4 && a <= MOST && at(a) < flat, "{a}");
        // Kein Sprung zwischen zwei fast gleichen Lagen
        let b = lift(hip, ball, arm, Vec3::X, flat - 0.001);
        assert!(b < 0.03, "{b}");
    }
}
