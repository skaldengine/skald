//! Wo die Maus auf dem Griff ist, und was daneben steht.
use super::{Drag, Handle};
use crate::viewport::{Proj, gizmo::SIZE};
use egui::Pos2;
use glam::Vec3;

impl Drag {
    /// Stelle unter der Maus auf diesem Griff und ihr Maß: Meter, Winkel oder Verhältnis
    pub(super) fn measure(&self, p: &Proj, m: Pos2) -> Option<(Vec3, f32)> {
        let f = &self.frame;
        let (o, d) = p.ray(m);
        let plane = |n: Vec3| {
            let k = d.dot(n);
            (k.abs() > 1e-4).then(|| o + d * ((f.at - o).dot(n) / k)).filter(|q| (*q - o).dot(d) > 0.0)
        };
        Some(match self.handle {
            Handle::Move(i) | Handle::Scale(i) => {
                let t = along(o, d, f.at, f.axis(i));
                (f.at + f.axis(i) * t, t)
            }
            Handle::Plane(i) => (plane(f.axis(i))?, 0.0),
            Handle::Edge(_) => {
                let s = f.sheet?;
                let (n, on) = (f.axis(s.normal), f.at + f.axes * s.spot([0, 0]));
                let k = d.dot(n);
                let t = (on - o).dot(n) / k;
                (k.abs() > 1e-4 && t > 0.0).then(|| (o + d * t, 0.0))?
            }
            Handle::Surface => (f.at, 0.0),
            Handle::Turn(i) => {
                let n = f.axis(i);
                if d.dot(n).abs() < 0.17 {
                    // Fast von der Seite: Der Weg auf dem Bildschirm entlang des Kreises zählt
                    let (u, v) = f.arc(p, i);
                    let (a, b) = (p.at(f.at + u * f.size)?, p.at(f.at + u * f.size + v * f.size * 0.2)?);
                    return Some((f.at, (m - self.mouse).dot((b - a).normalized()) / SIZE));
                }
                let q = plane(n)? - f.at;
                let (u, v) = f.plane(i);
                (f.at + q, q.dot(v).atan2(q.dot(u)))
            }
            Handle::Roll => {
                let c = p.at(f.at)?;
                (f.at, -(m.y - c.y).atan2(m.x - c.x))
            }
            Handle::Grow => (f.at, ((m - self.mouse).x - (m - self.mouse).y) / 140.0),
        })
    }
    /// Maß neben der Maus
    pub fn text(&self) -> String {
        let c = &self.change;
        match self.handle {
            Handle::Move(i) => format!("{}  {:+.2} m", ["X", "Y", "Z"][i], c.shift.dot(self.frame.axis(i))),
            Handle::Plane(_) | Handle::Surface => {
                format!("{:+.2}  {:+.2}  {:+.2} m", c.shift.x, c.shift.y, c.shift.z)
            }
            Handle::Turn(_) | Handle::Roll => {
                let (n, a) = c.turn.to_axis_angle();
                let sign = if let Handle::Turn(i) = self.handle { n.dot(self.frame.axis(i)).signum() } else { 1.0 };
                format!("{:+.1}°", a.to_degrees() * sign)
            }
            Handle::Scale(i) => format!("{}  ×{:.2}", ["X", "Y", "Z"][i], c.scale[i]),
            Handle::Grow => format!("×{:.2}", c.scale.x),
            Handle::Edge(_) => {
                let size = self.frame.sheet.map(|s| (s.hi - s.lo, s.sides()));
                size.map_or(String::new(), |(size, [a, b])| {
                    format!("{:.2} × {:.2} m", size[a] * c.scale[a], size[b] * c.scale[b])
                })
            }
        }
    }
}
/// Stelle auf der Achse, die dem Sehstrahl am nächsten kommt
fn along(o: Vec3, d: Vec3, at: Vec3, axis: Vec3) -> f32 {
    let (b, r) = (d.dot(axis), at - o);
    let k = 1.0 - b * b;
    if k < 1e-5 { 0.0 } else { (b * d.dot(r) - axis.dot(r)) / k }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_nearest_point_on_an_axis() {
        let t = along(Vec3::new(2.0, 5.0, 0.0), Vec3::NEG_Y, Vec3::ZERO, Vec3::X);
        assert!((t - 2.0).abs() < 1e-5, "{t}");
        let t = along(Vec3::new(-3.0, 1.0, 9.0), Vec3::NEG_Z, Vec3::new(1.0, 0.0, 0.0), Vec3::X);
        assert!((t + 4.0).abs() < 1e-5, "{t}");
    }
}
