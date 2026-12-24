//! Was ein Zug mit der Maus aus einem Wert macht: verschieben, drehen, zielen, beugen.
use super::grips::Grip;
use crate::{inspector::value::tidy, lens::Lens};
use egui::Vec2;
use glam::{EulerRot, Quat, Vec3};
use serde_json::Value;
use skald_core::scene::quat_deg;

/// Was ein Griff tut
#[derive(Clone, Copy, Debug)]
pub enum Act {
    /// Ort in den Achsen, die so liegen
    Move(Quat),
    /// Winkel [drehen, neigen, rollen] gegenüber dem Teil, an dem es hängt
    Turn(Quat),
    /// Richtung von hier aus
    Aim(Vec3),
    /// Eine Zahl, oder die mit dieser Nummer: ein halbes Grad je Punkt in diese Richtung im Bild
    Bend(Option<usize>, Vec2),
    /// Eine Zahl, die nach dieser Seite der Figur wächst
    Side(usize, Vec3),
    /// Eine Länge in diese Richtung der Welt
    Along(usize, Vec3),
}
/// Ein Zug: Er rechnet immer vom ersten Wert aus, sonst sammelt sich Gerundetes
#[derive(Clone, Debug)]
pub struct Pull {
    act: Act,
    at: Vec3,
    from: Vec<f64>,
    /// Weg der Maus, ohne und mit der Umschalttaste
    flat: Vec2,
    deep: Vec2,
    /// Nur nach oben, unter dem Boden ist nichts
    foot: bool,
}
impl Pull {
    pub fn new(g: &Grip, v: &Value) -> Self {
        let mut from: Vec<f64> =
            v.as_array().map_or_else(|| vec![v.as_f64().unwrap_or(0.0)], |a| a.iter().map(num).collect());
        if from.is_empty() {
            from.push(0.0);
        }
        let foot = matches!(&*g.key, "foot_l" | "foot_r");
        Self { act: g.act, at: g.at, from, flat: Vec2::ZERO, deep: Vec2::ZERO, foot }
    }
    pub fn moved(&mut self, by: Vec2, deep: bool) {
        if deep { self.deep += by } else { self.flat += by }
    }
    /// So weit rückt die Stelle in der Welt
    fn way(&self, l: &Lens) -> Vec3 {
        l.pull(self.at, self.flat, false) + l.pull(self.at, self.deep, true)
    }
    fn vec(&self) -> Vec3 {
        let n = |i: usize| self.from.get(i).copied().unwrap_or(0.0) as f32;
        Vec3::new(n(0), n(1), n(2))
    }
    /// Neuer Wert. `u`: Meter in der Welt je Meter in der Haltung
    pub fn value(&self, l: &Lens, u: f32) -> Value {
        let mut out = self.from.clone();
        let mut set = |v: Vec3, fine: f64| {
            out.resize(out.len().max(3), 0.0);
            (0..3).for_each(|i| out[i] = near(f64::from(v[i]), fine));
        };
        match self.act {
            Act::Move(axes) => {
                let mut v = self.vec() + axes.inverse() * self.way(l) / u.max(1e-3);
                if self.foot {
                    v.y = v.y.max(0.0);
                }
                set(v, 1e3);
            }
            Act::Turn(above) => {
                let q = l.spin(self.deep, true) * l.spin(self.flat, false);
                set(degrees(above.inverse() * q * above * quat_deg(self.vec().into())), 10.0);
            }
            Act::Aim(from) => {
                let long = self.at.distance(from).max(1e-3);
                let old = self.vec().normalize_or(Vec3::NEG_Z);
                set((old * long + self.way(l)).normalize_or(old), 1e3);
            }
            Act::Bend(i, way) => {
                let i = i.unwrap_or(0);
                out.resize(out.len().max(i + 1), 0.0);
                out[i] = near(out[i] + f64::from((self.flat + self.deep).dot(way)) * 0.5, 10.0);
            }
            Act::Along(i, way) => {
                let by = f64::from(self.way(l).dot(way) / u.max(1e-3));
                out.resize(out.len().max(i + 1), 0.0);
                out[i] = near(out[i] + by, 1e3);
            }
            Act::Side(i, way) => {
                let by = f64::from(self.flat.x + self.deep.x) * if l.rightwards(way) { 0.5 } else { -0.5 };
                out.resize(out.len().max(2), 0.0);
                out[i] = near(out[i] + by, 10.0);
            }
        }
        if out.len() == 1 { tidy(out[0]) } else { out.into_iter().map(tidy).collect() }
    }
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
fn near(x: f64, fine: f64) -> f64 {
    (x * fine).round() / fine
}
/// Umkehrung von `quat_deg`
pub fn degrees(q: Quat) -> Vec3 {
    let (y, x, z) = q.to_euler(EulerRot::YXZ);
    Vec3::new(y, x, z).map(f32::to_degrees)
}
/// Wie es im Text steht
pub fn text(v: &Value) -> String {
    match v.as_array() {
        Some(a) => a.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("  "),
        None => v.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preview::View;
    use egui::{Color32, Rect, pos2, vec2};
    use serde_json::json;

    fn lens() -> Lens {
        // Von hinten gesehen ist rechts im Bild auch rechts an der Figur
        let v = View { pos: Vec3::new(0.0, 1.0, 4.0), target: Vec3::Y, fov: 28.0 };
        Lens::new(v, Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 400.0)))
    }
    fn pull(key: &'static str, act: Act, v: Value) -> Pull {
        Pull::new(&Grip { key: key.into(), name: "", at: Vec3::Y, act, ink: Color32::WHITE }, &v)
    }
    #[test]
    fn a_hand_follows_the_mouse_and_keeps_the_rest() {
        let l = lens();
        let mut p = pull("foot_r", Act::Move(Quat::IDENTITY), json!([0.1, 0, 0, -8]));
        let k = l.scale(Vec3::Y).unwrap();
        p.moved(vec2(0.1 * k, 0.0), false);
        assert_eq!(p.value(&l, 1.0), json!([0.2, 0, 0, -8]));
        p.moved(vec2(0.0, 50.0), false);
        assert_eq!(p.value(&l, 1.0)[1], json!(0), "a foot stays above the ground");
        p.moved(vec2(0.0, 0.1 * k), true);
        assert_eq!(p.value(&l, 1.0)[2], json!(0.1), "Shift brings it towards the camera");
    }
    #[test]
    fn turning_reads_back_as_the_same_angles() {
        let v = Vec3::new(30.0, -12.0, 5.0);
        assert!((degrees(quat_deg(v.into())) - v).length() < 1e-2);
        let mut p = pull("chest", Act::Turn(Quat::from_rotation_y(0.4)), json!([0, 0, 0]));
        p.moved(vec2(40.0, 0.0), false);
        let v = p.value(&lens(), 1.0);
        assert!((v[0].as_f64().unwrap() - 20.0).abs() < 0.2, "{v}");
    }
    #[test]
    fn a_blade_grows_along_itself_only() {
        let l = lens();
        let mut p = pull("blade", Act::Along(1, Vec3::X), json!([0.1, 0.9, 0.05]));
        let k = l.scale(Vec3::Y).unwrap();
        p.moved(vec2(0.2 * k, 77.0), false);
        assert_eq!(p.value(&l, 2.0), json!([0.1, 1, 0.05]));
    }
    #[test]
    fn a_single_number_stays_one() {
        let mut p = pull("elbow_r", Act::Bend(None, Vec2::UP), json!(10));
        p.moved(vec2(3.0, -20.0), false);
        assert_eq!(p.value(&lens(), 1.0), json!(20));
        let mut p = pull("knees", Act::Side(0, Vec3::NEG_X), json!([0, 0]));
        p.moved(vec2(-10.0, 0.0), false);
        assert_eq!(p.value(&lens(), 1.0), json!([5, 0]));
    }
}
