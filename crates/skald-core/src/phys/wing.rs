//! Flugzeuge: Auftrieb, Widerstand und Schub für einen losen Körper. Der Auftrieb hängt vom Winkel zur Luft ab und reißt
//! ab, wenn er zu groß wird. Der Knüppel verlangt eine Last, die Ruder drehen das Flugzeug dorthin, wo die Flügel sie
//! tragen. Räder kommen von `[[vehicle]]`, Schwimmer von `boat`.
use super::{Phys, g, v};
use glam::{Quat, Vec3};
use skald_drive::smooth;
pub use skald_scene::PlaneDesc;
use std::sync::Arc;

const G: f32 = 9.81;
/// Bei diesem Winkel zur Luft tragen die Flügel am meisten, rad
const EDGE: f32 = 0.262;
/// So viel mehr tragen sie mit Klappen
const FLAPS: f32 = 0.4;
/// Merkmal in den Daten eines Körpers: Die Luft wirkt auf seine Flügel und nicht noch einmal auf seine Fläche
pub(super) const WINGS: u128 = 1 << 64;
/// Längster Rechenschritt, s
const STEP: f32 = 1.0 / 120.0;

/// Was der Pilot will. Ziehen, rechts rollen und rechts gieren sind positiv
#[derive(Clone, Copy, Debug, Default)]
pub struct Stick {
    /// 0 bis 1, darunter bremst der Schub nach der Landung
    pub throttle: f32,
    pub pitch: f32,
    pub roll: f32,
    pub yaw: f32,
    pub flaps: f32,
}
/// Anzeigen
#[derive(Clone, Copy, Debug, Default)]
pub struct Flown {
    /// Tempo durch die Luft, m/s
    pub speed: f32,
    /// Winkel der Flügel zur Luft, Grad
    pub angle: f32,
    /// Was die Flügel tragen, in g
    pub load: f32,
    pub stalled: bool,
    /// Räder, Schwimmer oder der Rumpf tragen es
    pub grounded: bool,
}
#[derive(Clone, Debug)]
pub struct Flight {
    pub desc: Arc<PlaneDesc>,
    pub stick: Stick,
    pub now: Flown,
    /// Was das Triebwerk gerade leistet
    pub thrust: f32,
    flaps: f32,
    /// Widerstand ohne Auftrieb und wie er mit ihm wächst
    drag: [f32; 2],
    /// Winkel der Flügel gegen den Rumpf, damit er auf Reise waagerecht liegt
    rig: f32,
    /// Wie sehr etwas anderes als Luft es trägt, 0 bis 1
    held: f32,
    /// Tempo, das es jetzt haben müsste, wenn es nichts berührt hat
    due: Option<Vec3>,
}
/// Kräfte der Luft auf 1 kg in den Achsen des Flugzeugs, und wie die Flügel stehen
struct Air {
    push: Vec3,
    /// Richtung des Auftriebs
    lift: Vec3,
    /// Anteil des größten Winkels
    x: f32,
    /// Wie sehr die Strömung abgerissen ist
    loose: f32,
}

impl Flight {
    pub fn new(desc: Arc<PlaneDesc>) -> Self {
        let d = &*desc;
        // Bei Höchsttempo hebt der Widerstand den Schub auf, und das beste Gleiten ist das versprochene
        let fast = (d.speed / d.stall).powi(2).max(1.4);
        let all = d.accel / (G * fast);
        let rest = all * all - 1.0 / (d.glide * fast).powi(2);
        let flat = if rest > 0.0 { (all + rest.sqrt()) * 0.5 } else { 0.3 / d.glide };
        let drag = [flat, 1.0 / (4.0 * d.glide * d.glide * flat)];
        let rig = EDGE * (1.8 / fast).min(0.5);
        let (stick, now) = Default::default();
        Self { desc, stick, now, thrust: 0.0, flaps: 0.0, drag, rig, held: 0.0, due: None }
    }
    /// Beiwert des Auftriebs, 1 = das meiste ohne Klappen
    fn carry(&self, x: f32, loose: f32) -> f32 {
        let good = (x + FLAPS * self.flaps).clamp(-0.9, 1.0 + FLAPS * self.flaps);
        good + (0.9 * (2.0 * x * EDGE).sin() - good) * loose
    }
    /// `air`: Tempo gegen die Luft in den Achsen des Flugzeugs, `n`: Staudruck, 1 = beim langsamsten Tempo
    fn air(&self, air: Vec3, n: f32) -> Air {
        let along = air.normalize_or(Vec3::NEG_Z);
        let lift = Vec3::X.cross(along).normalize_or(Vec3::Y);
        let a = (-along.y).atan2(-along.z) + self.rig;
        let x = a / EDGE;
        let loose = smooth(1.04, 1.6, x.abs());
        let c = self.carry(x, loose);
        let drag = self.drag[0] + self.drag[1] * c * c + 0.04 * self.flaps + 0.9 * a.sin().powi(2) * loose;
        let side = 0.5 * along.x;
        Air { push: (lift * c - along * drag - Vec3::X * side) * (G * n), lift, x, loose }
    }
    /// Einen Schritt fliegen: Tempo und Drehung danach. Die Schwere `pull` tut die Physik selbst dazu
    fn step(&mut self, mut q: Quat, was: (Vec3, Vec3), wind: Vec3, pull: Vec3, dt: f32) -> (Vec3, Vec3) {
        let d = self.desc.clone();
        let (mut vel, mut spin) = was;
        let sky = -pull.normalize_or(Vec3::NEG_Y);
        // Was mehr ist als Luft und Schwere, kam von Rädern, Wasser oder einer Wiese
        let push = self.due.map_or(0.0, |due| (vel - due).dot(sky) / (dt * G));
        self.held += (smooth(0.1, 0.5, push) - self.held) * (1.0 - (-6.0 * dt).exp());
        let ease = |k: f32| 1.0 - (-k * dt).exp();
        self.thrust += (self.stick.throttle.clamp(-0.3, 1.0) - self.thrust) * ease(1.5 / d.spool.max(0.02));
        self.flaps += (self.stick.flaps.clamp(0.0, 1.0) - self.flaps) * ease(1.0);
        let steps = (dt / STEP).ceil().clamp(1.0, 12.0);
        let h = dt / steps;
        for _ in 0..steps as u32 {
            let back = q.inverse();
            let air = back * (vel - wind);
            let fast = air.length();
            let n = (fast / d.stall).powi(2);
            let a = self.air(air, n);
            let own = Vec3::NEG_Z * (d.accel * self.thrust);
            let want = self.turn(&a, air, n, back * -pull, own);
            // Ohne Fahrt greift kein Ruder
            let grip = smooth(0.2, 0.9, fast / d.stall);
            let rate = Vec3::new(5.0, 3.0 * (1.0 - 0.7 * self.held), 6.0) * (grip * h);
            let mut turn = back * spin;
            turn += (want - turn) * (Vec3::ONE - (-rate).exp());
            spin = q * turn;
            vel += q * (a.push + own) * h;
            q = (Quat::from_scaled_axis(spin * h) * q).normalize();
            self.now = Flown {
                speed: fast,
                angle: (a.x * EDGE).to_degrees(),
                load: a.push.dot(a.lift) / G,
                stalled: a.x.abs() > 1.04 && n > 0.05 && self.held < 0.5,
                grounded: self.held > 0.5,
            };
        }
        self.due = Some(vel + pull * dt);
        (vel, spin)
    }
    /// Drehung, die der Knüppel verlangt, in den Achsen des Flugzeugs. `up`: gegen die Schwere, `own`: Schub
    fn turn(&self, a: &Air, air: Vec3, n: f32, up: Vec3, own: Vec3) -> Vec3 {
        let (d, s) = (&*self.desc, &self.stick);
        let [pitch, roll, yaw] = [s.pitch, s.roll, s.yaw].map(|x| x.clamp(-1.0, 1.0));
        // Losgelassen hält es seine Richtung: Die Flügel tragen genau, was Schwere und Schub übrig lassen
        let extra = if pitch > 0.0 { pitch * (d.load - 1.0) } else { pitch * d.load * 0.5 };
        let steady = d.steady.clamp(0.0, 1.0);
        // Ein gutmütiges zieht in der Kurve selbst so viel, dass es nicht sinkt, und legt seine Bahn wieder waagerecht
        let lean = up.dot(a.lift) / G;
        let curve = (1.0 / lean.max(0.35) - lean) * smooth(0.0, 0.35, lean) * (2.0 * steady).min(1.0);
        let climb = air.normalize_or_zero().dot(up) / G;
        let calm = (curve - 1.5 * steady * climb) * (1.0 - pitch.abs());
        let load = (up - own).dot(a.lift) / G + extra + calm;
        let free = load / n.max(0.02) - FLAPS * self.flaps;
        // Auf den Rädern stellt es die Nase nur auf, wenn jemand zieht
        let rest = self.rig / EDGE;
        let roll_out = rest + pitch * (1.0 - rest) * 0.9;
        let most = 0.97 + 0.4 * pitch.max(0.0) * (1.0 - steady);
        let x = free.clamp(-0.9, most) * (1.0 - self.held) + roll_out.clamp(-0.3, most) * self.held;
        // Die Nase folgt der Bahn, dazu, was am Winkel noch fehlt
        let all = a.push + own - up;
        let along = air.length().max(d.stall * 0.5);
        let flies = 1.0 - self.held;
        let slip = air.x.atan2(-air.z);
        Vec3::new(
            all.y / along * flies + 3.5 * ((x - a.x) * EDGE).clamp(-0.6, 0.6),
            -all.x / along * flies + 2.5 * (-0.2 * yaw - slip).clamp(-0.6, 0.6),
            (-roll * d.roll.to_radians() * (along / (1.5 * d.stall)).min(1.0)
                - 1.5 * steady * up.x / G * (1.0 - roll.abs()))
                * (1.0 - 0.7 * a.loose),
        )
    }
}
impl Phys {
    /// Ruht es, und niemand gibt Schub?
    pub fn parked(&self, id: u32, f: &Flight) -> bool {
        let b = self.bodies.get(&id).and_then(|h| self.w.bodies.get(*h));
        b.is_none_or(|b| b.is_sleeping()) && (b.is_none() || f.stick.throttle == 0.0)
    }
    /// Vor dem Rechenschritt: Luft und Schub auf ein Flugzeug wirken lassen. `wind` in m/s
    pub fn fly(&mut self, id: u32, f: &mut Flight, wind: Vec3, dt: f32) {
        let Some(h) = self.bodies.get(&id).copied() else { return };
        // Wer fliegt, hat ein Ziel und wartet nicht, bis jemand hinsieht
        self.free_far(h);
        let gravity = self.rules.gravity;
        let Some(b) = self.w.bodies.get_mut(h) else { return };
        // Den Widerstand rechnen die Flügel, auch den im Wind eines Raums, siehe `field.rs`
        b.user_data |= WINGS;
        b.set_linear_damping(0.0);
        let r = b.rotation();
        let q = Quat::from_xyzw(r.x, r.y, r.z, r.w);
        let (vel, spin) = f.step(q, (g(b.linvel()), g(b.angvel())), wind, gravity * b.gravity_scale(), dt);
        let awake = f.stick.throttle != 0.0 || vel.length() > 0.5;
        b.set_linvel(v(vel), awake);
        b.set_angvel(v(spin), awake);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::ColliderDesc;
    const DT: f32 = 1.0 / 60.0;
    struct Sky {
        p: Phys,
        f: Flight,
        at: Vec3,
        q: Quat,
    }
    impl Sky {
        fn new(d: PlaneDesc, speed: f32) -> Self {
            let mut p = Phys::default();
            let c = ColliderDesc { shape: "box".into(), size: vec![0.6, 0.6, 3.0], ..Default::default() };
            let at = Vec3::Y * 1000.0;
            p.dynamic(1, &c, "", at, Quat::IDENTITY, Vec3::ONE, 900.0).unwrap();
            p.impulse(1, Vec3::NEG_Z * speed, Vec3::ZERO);
            Self { p, f: Flight::new(Arc::new(d)), at, q: Quat::IDENTITY }
        }
        fn run(&mut self, seconds: f32, stick: Stick) -> Vec3 {
            self.f.stick = stick;
            for _ in 0..(seconds / DT) as usize {
                self.p.fly(1, &mut self.f, Vec3::ZERO, DT);
                let Self { p, at, q, .. } = self;
                p.step(DT, |_, p, r| (*at, *q) = (p, r));
            }
            self.p.velocity(1).unwrap().0
        }
    }
    #[test]
    fn hands_off_it_flies_straight_at_its_top_speed() {
        let mut s = Sky::new(PlaneDesc::default(), 45.0);
        let v = s.run(60.0, Stick { throttle: 1.0, ..Default::default() });
        assert!((v.length() - 60.0).abs() < 5.0 && v.y.abs() < 4.0 && v.x.abs() < 0.5, "{v}");
        assert!((s.f.now.load - 1.0).abs() < 0.1 && !s.f.now.stalled, "{:?}", s.f.now);
    }
    #[test]
    fn a_glider_trades_height_for_distance() {
        let mut s = Sky::new(PlaneDesc { accel: 0.0, ..Default::default() }, 30.0);
        s.run(15.0, Stick::default());
        let a = s.at;
        s.run(20.0, Stick::default());
        let way = s.at - a;
        let ratio = way.with_y(0.0).length() / -way.y;
        assert!((5.0..13.0).contains(&ratio), "{ratio} {way}");
    }
    #[test]
    fn it_turns_to_the_side_it_leans_to() {
        let mut s = Sky::new(PlaneDesc { steady: 0.0, ..Default::default() }, 50.0);
        s.run(0.6, Stick { throttle: 1.0, roll: 1.0, ..Default::default() });
        assert!((s.q * Vec3::X).y < -0.4, "{}", s.q * Vec3::X);
        let v = s.run(4.0, Stick { throttle: 1.0, pitch: 0.3, ..Default::default() });
        assert!(v.x > 12.0, "{v}");
    }
    #[test]
    fn it_stalls_when_pulled_too_slow_and_recovers_when_let_go() {
        let mut s = Sky::new(PlaneDesc::default(), 40.0);
        let mut fell = false;
        for _ in 0..100 {
            s.run(0.1, Stick { pitch: 1.0, ..Default::default() });
            fell |= s.f.now.stalled;
        }
        assert!(fell, "{:?}", s.f.now);
        s.run(15.0, Stick { throttle: 1.0, ..Default::default() });
        assert!(!s.f.now.stalled && s.f.now.speed > 20.0 && (s.q * Vec3::Y).y > 0.5, "{:?}", s.f.now);
    }
}
