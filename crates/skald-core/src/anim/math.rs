//! Rechenhilfen für Figuren: weich überblenden, Achsen aufspannen, zwei Knochen auf ein Ziel ausrichten.
use glam::{Mat3, Quat, Vec3};

pub const FWD: Vec3 = Vec3::NEG_Z;

#[inline]
pub(super) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Weicher Anfang und weiches Ende, 0..1
#[inline]
pub(super) fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
/// Anteil, um den man sich in `dt` seinem Ziel nähert
#[inline]
pub(super) fn damp(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}
/// Kritisch gedämpfte Feder: `x` geht ohne Ruck und ohne Überschwingen auf 0. `v` ist sein Tempo
#[inline]
pub fn spring(x: &mut f32, v: &mut f32, rate: f32, dt: f32) {
    let (k, e) = ((*v + rate * *x) * dt, (-rate * dt).exp());
    (*x, *v) = ((*x + k) * e, (*v - rate * k) * e);
}
/// Schwach gedämpfte Feder: `x` geht auf 0, schwingt aber ein Stück darüber hinaus. `soft`: Dämpfung, 0..1. Genau
/// gerechnet, also auch bei langen Bildern stabil
pub(super) fn swing_out(x: &mut Vec3, v: &mut Vec3, rate: f32, soft: f32, dt: f32) {
    let (d, w) = (soft * rate, rate * (1.0 - soft * soft).max(1e-4).sqrt());
    let (e, (s, c)) = ((-d * dt).exp(), (w * dt).sin_cos());
    let (a, b) = (*x, *v);
    *x = e * (a * c + (b + a * d) * (s / w));
    *v = e * (b * c - (b * d + a * (rate * rate)) * (s / w));
}
/// Winkel in Grad auf -180..180
#[inline]
pub(super) fn wrap(a: f32) -> f32 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}
#[inline]
pub(super) fn slerp_dir(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    let (a, b) = (a.normalize_or(FWD), b.normalize_or(FWD));
    let q = Quat::from_rotation_arc(a, b);
    Quat::IDENTITY.slerp(q, t) * a
}
/// Hände laufen auf Bögen um die Schultern statt auf geraden Linien.
#[inline]
pub(super) fn arc(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    let (la, lb) = (a.length(), b.length());
    if la < 0.05 || lb < 0.05 { a.lerp(b, t) } else { slerp_dir(a, b, t) * (la + (lb - la) * t) }
}

#[inline]
pub(super) fn basis(d: Vec3, side: Vec3) -> Mat3 {
    let d = d.normalize_or(Vec3::Y);
    let s = (side - d * side.dot(d)).normalize_or_else(|| d.any_orthonormal_vector());
    Mat3::from_cols(d, s, d.cross(s))
}
/// Drehung, die Richtung und Seite der Ruhelage auf die neuen legt. Beide als (Richtung, Seite)
#[inline]
pub(super) fn turn_to(now: (Vec3, Vec3), rest: (Vec3, Vec3)) -> Quat {
    Quat::from_mat3(&(basis(now.0, now.1) * basis(rest.0, rest.1).transpose()))
}
pub(super) trait OrElse {
    fn normalize_or_else(self, f: impl FnOnce() -> Vec3) -> Vec3;
}
impl OrElse for Vec3 {
    #[inline]
    fn normalize_or_else(self, f: impl FnOnce() -> Vec3) -> Vec3 {
        self.try_normalize().unwrap_or_else(f)
    }
}
/// Zwei Knochen auf ein Ziel ausrichten. `pole` zeigt, wohin das Gelenk knickt.
#[inline]
pub(super) fn two_bone(a: Vec3, target: Vec3, la: f32, lb: f32, pole: Vec3) -> (Vec3, Vec3) {
    let d = target - a;
    let full = la + lb;
    // Kurz vor ganz gestreckt weich abbremsen, sonst springt das Knie
    let raw = d.length().max(1e-4);
    let soft = full * 0.96;
    let l = if raw > soft { soft + (full - soft) * (1.0 - (-(raw - soft) / (full - soft)).exp()) } else { raw }
        .max((la - lb).abs() + 1e-3);
    let dir = d / raw;
    let x = (la * la - lb * lb + l * l) / (2.0 * l);
    let h = (la * la - x * x).max(0.0).sqrt();
    let p = (pole - dir * pole.dot(dir)).normalize_or_else(|| dir.any_orthonormal_vector());
    (a + dir * x + p * h, a + dir * l)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_swing_runs_over_and_does_not_depend_on_the_frame_rate() {
        let run = |n: usize, dt: f32| {
            let (mut x, mut v) = (Vec3::X, Vec3::ZERO);
            let all: Vec<_> = (0..n)
                .map(|_| {
                    swing_out(&mut x, &mut v, 12.0, 0.5, dt);
                    x.x
                })
                .collect();
            (x.x, all.into_iter().fold(0.0, f32::min))
        };
        let (fine, low) = run(120, 1.0 / 240.0);
        assert!((fine - run(1, 0.5).0).abs() < 1e-3 && low < -0.1 && low > -0.3, "{fine} {low}");
        assert!(run(600, 1.0 / 240.0).0.abs() < 1e-3);
    }
    #[test]
    fn two_bone_reaches_target() {
        for t in [Vec3::new(0.3, -0.2, 0.1), Vec3::new(0.0, -0.45, 0.0), Vec3::new(0.1, 0.3, -0.2)] {
            let (e, w) = two_bone(Vec3::ZERO, t, 0.3, 0.28, Vec3::Z);
            assert!((e.length() - 0.3).abs() < 1e-3 && (w.distance(e) - 0.28).abs() < 1e-3);
            assert!(w.distance(t) < 0.012, "{w} {t}");
        }
        let (_, w) = two_bone(Vec3::ZERO, Vec3::new(3.0, 0.0, 0.0), 0.3, 0.28, Vec3::Z);
        assert!(w.length() <= 0.5801);
    }
}
