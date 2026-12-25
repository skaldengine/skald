//! Lose Teile und Boote im Wasser: Auftrieb Zelle für Zelle, Widerstand gegen die Strömung, Antrieb und Ruder. Was das
//! Wasser dabei abbekommt, geht als Stoß an es zurück.
use super::{
    Phys, g,
    hull::{BoatDesc, Helm, Hull},
    v,
};
use crate::basin::{Push, Surface};
use glam::{Quat, Vec2, Vec3};
use rapier3d::prelude::{RigidBody, RigidBodyHandle};
use skald_drive::smooth;

const G: f32 = 9.81;
const RHO: f32 = 1000.0;

/// Oberfläche, die zu einem Ort gehört
pub type Water<'a> = dyn Fn(Vec3) -> Option<Surface> + 'a;
/// Was die Teile im Wasser anrichten
#[derive(Default)]
pub struct Wake {
    /// Wellenringe: x, z, Radius, Stärke
    pub drops: Vec<[f32; 4]>,
    pub pushes: Vec<Push>,
    /// Aufschläge: Nummer des Dings, Ort, Geschwindigkeit in m/s, Radius
    pub splashes: Vec<(u32, Vec3, f32, f32)>,
}
/// Summe über alle Zellen eines Teils
#[derive(Default)]
struct Sum {
    lift: f32,
    /// Was davon zur Seite schiebt
    slope: Vec3,
    /// Moment des Auftriebs um den Schwerpunkt
    torque: Vec3,
    /// Verdrängtes Wasser und wie viel es im letzten Bild war
    wet: f32,
    was: f32,
    /// Bewegung des Wassers rundum, mit dem Volumen gewichtet
    flow: Vec3,
    mid: Vec3,
    level: f32,
    deep: f32,
}

impl Phys {
    pub fn float(&mut self, dt: f32, water: &Water, out: &mut Wake) {
        let Self { w, bodies, hulls, adrift, joined, .. } = self;
        for (id, h) in &*bodies {
            // Wer einen Körper zum Ändern holt, lässt rapier ihn neu einordnen. Deshalb erst nachsehen, ob es nötig ist
            let Some(b) = w.bodies.get(*h) else { continue };
            let Some(c) = b.colliders().first().and_then(|c| w.colliders.get(*c)) else { continue };
            if !hulls.contains_key(id) && !near(b, water) {
                continue;
            }
            let hull = hulls.entry(*id).or_insert_with(|| match joined.is_bare(*id) {
                true => Hull::of_parts(b.colliders().iter().filter_map(|c| w.colliders.get(*c))),
                false => Hull::new(c),
            });
            if !idle(b, hull, water)
                && let Some(b) = w.bodies.get_mut(*h)
            {
                bob(*id, b, hull, dt, water, out);
            }
        }
        // Bruchstücke und Glieder gehören keinem Ding, schwimmen aber genauso
        adrift.retain(|h, _| w.bodies.contains(RigidBodyHandle::from_raw_parts(h.0, h.1)));
        if self.others == 0 {
            return;
        }
        let mut wet = vec![];
        for (h, b) in w.bodies.iter().filter(|(_, b)| b.is_dynamic()) {
            let (id, key) = (b.user_data as u32, h.into_raw_parts());
            if bodies.get(&id) == Some(&h) || !(adrift.contains_key(&key) || near(b, water)) {
                continue;
            }
            let hull = adrift
                .entry(key)
                .or_insert_with(|| Hull::of_parts(b.colliders().iter().filter_map(|c| w.colliders.get(*c))));
            if !idle(b, hull, water) {
                wet.push((id, h));
            }
        }
        for (id, h) in wet {
            if let (Some(b), Some(hull)) = (w.bodies.get_mut(h), adrift.get_mut(&h.into_raw_parts())) {
                bob(id, b, hull, dt, water, out);
            }
        }
    }
}
/// Weit über jedem Wasser gibt es nichts zu tun
fn near(b: &RigidBody, water: &Water) -> bool {
    let p = g(b.translation());
    water(p).is_some_and(|w| w.y >= p.y - 4.0)
}
/// Gibt es hier nichts zu rechnen? Das Teil ist weit über dem Wasser und trocken, oder es schläft, und das Wasser um es
/// herum steht noch so wie beim letzten Mal. Sonst merkt es sich, wie es jetzt steht
fn idle(b: &RigidBody, hull: &mut Hull, water: &Water) -> bool {
    if hull.fresh || hull.boat.is_some() {
        return false;
    }
    let p = g(b.translation());
    let now = water(p).map(|w| (w.y, w.flow));
    if hull.lift == 0.0 && now.is_none_or(|w| w.0 < p.y - 4.0) {
        return true;
    }
    let same = match (now, hull.calm) {
        (Some(a), Some(b)) => (a.0 - b.0).abs() < 1e-3 && a.1.distance_squared(b.1) < 1e-4,
        (None, None) => true,
        _ => false,
    };
    if b.is_sleeping() && same {
        return true;
    }
    hull.calm = now;
    false
}
/// Ein Teil einen Schritt lang schwimmen lassen
fn bob(id: u32, b: &mut RigidBody, hull: &mut Hull, dt: f32, water: &Water, out: &mut Wake) {
    let (p, r) = (g(b.translation()), b.rotation());
    let q = Quat::from_xyzw(r.x, r.y, r.z, r.w);
    let s = hull.sink(p, q, g(b.center_of_mass()), water);
    if s.wet <= 0.0 && s.was <= 0.0 {
        hull.lift = 0.0;
        return;
    }
    let quiet = (s.lift - hull.lift).abs() < 0.002 * b.mass() * G && s.flow.length() < 0.02 * s.wet;
    if b.is_sleeping() && quiet {
        return;
    }
    hull.lift = s.lift;
    let v0 = g(b.linvel());
    let rise = hull.boat.as_ref().map_or(0.0, |(d, _)| rise(b, d, q, &s));
    let slide = swim(b, hull, &s, dt, !quiet, rise);
    if let Some((d, helm)) = &hull.boat {
        let part = (s.wet / (hull.volume * hull.cells.len() as f32) * 4.0).min(1.0);
        steer(b, d, *helm, q, &s, (part, rise), dt);
        if rise > 0.0 {
            skim(b, q, s.lift, d.size[0], (rise, helm.rudder), dt);
        }
    }
    // Was die schräge Oberfläche schiebt, zahlt das Wasser schon mit seiner eigenen Bewegung
    stir(id, hull, &s, v0, g(b.linvel()) - slide, b.mass(), dt, out);
}

impl Hull {
    /// Wie tief liegt jede Zelle, und was drückt sie nach oben?
    fn sink(&mut self, p: Vec3, q: Quat, com: Vec3, water: &Water) -> Sum {
        let mut s = Sum::default();
        // Zellen übereinander teilen sich meist dieselbe Stelle der Oberfläche
        let mut last: Option<(Vec2, Option<Surface>)> = None;
        for (c, under) in self.cells.iter().zip(&mut self.under) {
            let at = p + q * *c;
            let xz = Vec2::new(at.x, at.z);
            let w = match last {
                Some((o, w)) if o.distance_squared(xz) < 1e-3 => w,
                _ => water(at),
            };
            last = Some((xz, w));
            s.was += *under * self.volume;
            *under = 0.0;
            let Some(w) = w else { continue };
            // Auf Grund gelaufen: Unter dem Boden steht kein Wasser
            let depth = (w.y - self.own - at.y).min(w.depth + self.half);
            *under = ((depth + self.half) / (2.0 * self.half)).clamp(0.0, 1.0);
            let wet = *under * self.volume;
            // Eine schräge Oberfläche schiebt auch zur Seite: Boote gleiten Wellen hinab
            let tilt = Vec2::new(w.normal.x, w.normal.z).clamp_length_max(0.35);
            let up = Vec3::new(tilt.x, 1.0, tilt.y) * (RHO * G * wet);
            s.lift += up.y;
            s.slope += up.with_y(0.0);
            s.torque += (at - com).cross(up);
            // Wie schnell der Spiegel steigt, zählt nicht: Das meiste davon ist die eigene Welle, die gerade wegläuft
            s.flow += w.flow.with_y(0.0) * wet;
            s.mid += at * wet;
            s.level += w.y * wet;
            s.deep += w.depth.min(30.0) * wet;
            s.wet += wet;
        }
        if std::mem::take(&mut self.fresh) {
            s.was = s.wet;
        }
        if s.wet > 0.0 {
            s.mid /= s.wet;
            s.level /= s.wet;
            s.deep /= s.wet;
        }
        s
    }
}
/// Auftrieb und Widerstand auf den Körper wirken lassen. Gibt zurück, wie viel davon die schräge Oberfläche tat
/// `rise`: Wer gleitet, hat kaum noch Wasser vor sich herzuschieben
fn swim(b: &mut RigidBody, hull: &Hull, s: &Sum, dt: f32, wake: bool, rise: f32) -> Vec3 {
    if s.wet <= 0.0 {
        return Vec3::ZERO;
    }
    // Mitbewegtes Wasser macht leichte Teile träger
    let (all, drift) = (b.mass() + RHO * s.wet * 0.5, s.flow / s.wet);
    let push = Vec3::Y * s.lift + s.slope;
    b.apply_impulse(v(push * dt), wake);
    b.apply_torque_impulse(v(s.torque * dt), wake);
    let part = s.wet / (hull.volume * hull.cells.len() as f32);
    let face = (s.wet * hull.radius.max(0.05)).sqrt().max(1e-3) * 0.6;
    // Die Dämpfung an der Luft gilt hier nicht, sonst bliebe alles hinter der Strömung zurück
    let still = b.linear_damping() * (part * 4.0).min(1.0) * dt;
    let v0 = g(b.linvel()) * Vec3::new(1.0 + still, 1.0, 1.0 + still);
    let rel = drift - v0;
    // Zähigkeit und Stau, beides so, dass ein Schritt nie über das Ziel hinausschießt
    let boat = hull.boat.is_some();
    let rate =
        if boat { 0.12 } else { 0.9 } * part + 0.5 * RHO * face * rel.length() / all * if boat { 0.10 } else { 1.0 };
    let rate = rate * (1.0 - 0.75 * rise);
    let ease = |k: f32| 1.0 - (-k * dt).exp();
    let up = Vec3::Y * (rel.y * ease(rate + 4.0 * (part * 4.0).min(1.0)) - rel.y * ease(rate));
    b.set_linvel(v(v0 + rel * ease(rate) + up), wake);
    let spin = g(b.angvel());
    let slow = spin * ease(if boat { 1.1 } else { 1.5 } * part + 0.4 * spin.length() * part);
    b.set_angvel(v(spin - slow), wake);
    s.slope * dt / b.mass().max(1e-3)
}
/// Wie weit sich ein Boot aus dem Wasser hebt, 0 bis 1. Das hängt an seiner Fahrt und an der Länge seiner Bugwelle
fn rise(b: &RigidBody, d: &BoatDesc, q: Quat, s: &Sum) -> f32 {
    if d.skim <= 0.0 || s.wet <= 0.0 {
        return 0.0;
    }
    let ahead = (g(b.linvel()) - s.flow / s.wet).dot(q * Vec3::NEG_Z);
    d.skim.min(1.0) * smooth(0.6, 1.8, ahead / (G * d.size[0].max(0.5)).sqrt())
}
/// Gleiten: Der Boden trägt mit, erst vorn, dann in der Mitte. In der Kurve legt es sich hinein
fn skim(b: &mut RigidBody, q: Quat, lift: f32, length: f32, (rise, rudder): (f32, f32), dt: f32) {
    let fore = q * Vec3::NEG_Z;
    let at = g(b.center_of_mass()) + fore * (0.15 * length * (1.0 - rise));
    b.apply_impulse_at_point(v(Vec3::Y * (1.5 * rise * lift * dt)), v(at), true);
    let v0 = g(b.linvel());
    b.set_linvel(v(v0.with_y(v0.y * (-6.0 * rise * dt).exp())), true);
    b.set_angvel(v(g(b.angvel()) + fore * (rudder.clamp(-1.0, 1.0) * rise * 2.0 * dt)), true);
}
/// Kiel, Antrieb und Ruder. `part`: wie viel davon im Wasser ist
fn steer(b: &mut RigidBody, d: &BoatDesc, h: Helm, q: Quat, s: &Sum, (part, rise): (f32, f32), dt: f32) {
    if let Some((at, slack)) = h.moor {
        hold(b, at, slack, dt);
    }
    if part <= 0.0 {
        return;
    }
    let ease = |k: f32| 1.0 - (-k * part * dt).exp();
    let flat = |a: Vec3| Vec3::new(a.x, 0.0, a.z).normalize_or_zero();
    let (fore, right) = (flat(q * Vec3::NEG_Z), flat(q * Vec3::X));
    let drift = s.flow / s.wet.max(1e-6);
    let v0 = g(b.linvel());
    let rel = v0 - drift;
    let side = right * (-rel.dot(right) * ease(1.8));
    let ahead = rel.dot(fore);
    let want = h.power.clamp(-0.5, 1.0) * d.speed;
    let most = d.accel.max(0.0);
    let gas = if h.power == 0.0 { 0.0 } else { ((want - ahead) * 1.5).clamp(-most, most) * part.max(rise) * dt };
    b.set_linvel(v(v0 + side + fore * gas), true);
    // Das Ruder greift mit der Fahrt, beim Rudern auch auf der Stelle ein wenig
    let grip = (ahead.abs() / d.speed.max(0.1) + 0.25 * h.power.abs().min(1.0)).min(1.0) * ahead.signum();
    let yaw = -h.rudder.clamp(-1.0, 1.0) * d.turn.to_radians() * grip;
    let spin = g(b.angvel());
    b.set_angvel(v(spin + Vec3::Y * ((yaw - spin.y) * ease(if h.rudder == 0.0 { 1.2 } else { 2.5 }))), true);
}
/// Leine: Erst wenn sie straff ist, zieht sie
fn hold(b: &mut RigidBody, at: Vec3, slack: f32, dt: f32) {
    let d = (at - g(b.translation())).with_y(0.0);
    let over = d.length() - slack;
    if over > 0.0 {
        let (n, v0) = (d.normalize_or_zero(), g(b.linvel()));
        let pull = (over * 3.0 - v0.dot(n) * 2.0).clamp(0.0, 6.0) * dt;
        b.set_linvel(v(v0 + n * pull), true);
    }
}
/// Was das Wasser davon merkt
#[allow(clippy::too_many_arguments)]
fn stir(id: u32, hull: &mut Hull, s: &Sum, before: Vec3, after: Vec3, mass: f32, dt: f32, out: &mut Wake) {
    let drift = if s.wet > 0.0 { s.flow / s.wet } else { Vec3::ZERO };
    let kick = Vec2::new(before.x - after.x, before.z - after.z) * mass;
    let r = hull.radius;
    let grown = s.wet - s.was;
    // Der eigene Buckel läuft als Welle davon, im Tiefen schneller. Breit verteilt bleibt er flach
    let wide = (r * 3.0).max(0.7);
    hull.own += 0.7 * grown * 3.0 / (std::f32::consts::PI * wide * wide);
    hull.own *= (-dt * (G * s.deep.max(0.1)).sqrt() / wide * 1.2).exp();
    let at = if s.wet > 0.0 { Vec3::new(s.mid.x, s.level, s.mid.z) } else { hull.last };
    hull.last = at;
    if kick.length() > 0.2 || grown.abs() > 1e-6 {
        out.pushes.push(Push { pos: at, radius: wide, kick, volume: grown });
    }
    let whole = hull.volume * hull.cells.len() as f32;
    if s.was < whole * 0.02 && grown > 0.0 && before.y - drift.y < -1.2 {
        out.splashes.push((id, at, drift.y - before.y, r));
    }
    if s.wet < whole * 0.98 {
        let rel = Vec2::new(before.x - drift.x, before.z - drift.z).length().min(3.0);
        let bump = ((before.y - drift.y) * 0.02).clamp(-0.12, 0.06) + 0.004 * rel;
        out.drops.push([at.x, at.z, r.clamp(0.08, 2.0), bump]);
    }
}
