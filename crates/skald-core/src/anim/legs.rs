//! Beine: Füße stehen fest, bis sie nachsetzen müssen, folgen beim Laufen dem Gang und passen sich dem Boden an.
use super::{
    animator::{Animator, Footfall, Frame},
    gait::{Gait, Swing},
    math::{FWD, OrElse, mix, smooth, turn_to, two_bone, wrap},
    pose::Pose,
    rock::follow,
    tread::Sole,
};
use glam::{Quat, Vec3};
use std::f32::consts::PI;

/// Stand eines Fußes, auch während er einen einzelnen Schritt nachsetzt
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Step {
    pos: Vec3,
    yaw: f32,
    from: Vec3,
    from_yaw: f32,
    /// 0..1 während eines Schritts, sonst ≥ 1
    t: f32,
    lift: f32,
}
impl Step {
    pub fn at(pos: Vec3, yaw: f32) -> Self {
        Self { pos, yaw, from: pos, from_yaw: yaw, t: 1.0, lift: 0.0 }
    }
    pub fn shift(&mut self, by: Vec3) {
        self.pos += by;
        self.from += by;
    }
    /// Schritt fortsetzen. `true`, wenn er in diesem Bild endet.
    fn advance(&mut self, want: Vec3, want_yaw: f32, dt: f32, u: f32) -> bool {
        self.t = (self.t + dt / (0.20 + 0.05 * u)).min(1.0);
        let q = smooth(self.t);
        self.pos = self.from.lerp(want, q);
        self.yaw = self.from_yaw + wrap(want_yaw - self.from_yaw) * q;
        self.lift = (self.t * PI).sin() * (0.05 + 0.18 * self.from.distance(want) / u).min(0.16);
        self.t >= 1.0
    }
    /// Mit der Plattform fahren, auf der er steht
    pub fn ride(&mut self, carry: &dyn Fn(Vec3) -> Vec3, turn: f32) {
        (self.pos, self.from) = (carry(self.pos), carry(self.from));
        (self.yaw, self.from_yaw) = (self.yaw + turn, self.from_yaw + turn);
    }
}
/// Wohin ein Fuß in diesem Bild will
struct Goal {
    /// Im Stand
    want: Vec3,
    yaw: f32,
    /// Im Gang
    walk: Vec3,
    /// Wo er aufsetzen wird, wenn er im Gang gerade in der Luft ist
    land: Vec3,
    /// Setzt im Gang gerade auf
    lands: bool,
}
/// Fertig hingestellter Fuß
#[derive(Clone, Copy)]
pub(super) struct Foot {
    pub ankle: Vec3,
    /// Höhe des Bodens unter ihm
    pub level: f32,
    pub rot: Quat,
    /// Ausrichtung am Boden, ohne das Abrollen
    pub flat: Quat,
    /// Neigung in Grad, negativ = Ferse oben
    pub heel: f32,
    /// Wohin das Knie knickt, ohne Angabe nach vorn
    pub pole: Option<Vec3>,
}

impl Foot {
    /// Fuß, dessen Lage schon feststeht
    pub fn placed(ankle: Vec3, level: f32, rot: Quat) -> Self {
        Self { ankle, level, rot, flat: rot, heel: 0.0, pole: None }
    }
}

impl Animator {
    /// Beide Füße hinstellen, noch ohne die Beine: die Hüfte richtet sich danach.
    pub(super) fn plan_feet(&mut self, f: &Frame, pose: &Pose, gait: &Gait) -> [Foot; 2] {
        [0, 1].map(|k| {
            let s = if k == 0 { -1.0 } else { 1.0 };
            let at = Vec3::new(pose.foot[k].x, 0.0, pose.foot[k].z);
            let swing = gait.swing(k);
            let wide = 1.0 - 0.9 * f.i.narrow;
            let mid = Vec3::new(mix(at.x, s * mix(0.085, 0.05, gait.run), 0.7) * wide, 0.0, at.z * 0.3);
            let walk = mid + gait.dir * swing.along * gait.stride();
            let goal = Goal {
                want: f.root(at * f.u),
                yaw: f.i.yaw + pose.foot_yaw[k],
                walk: f.root(walk * f.u),
                land: f.root((mid + gait.dir * 0.5 * gait.stride()) * f.u) + f.i.vel * swing.left,
                lands: swing.lands,
            };
            self.step_foot(f, k, &goal, gait, pose.exact > 0.5);
            let pitch = swing.pitch * (-gait.dir.z).max(0.2);
            self.place_foot(
                f,
                k,
                &goal,
                gait.w,
                &Swing { pitch, lift: swing.lift * self.life.lift(), ..swing },
                pose.foot[k].y,
            )
        })
    }
    /// Ohne Boden: Von hier aus tritt der Fuß wieder auf, sobald es welchen gibt.
    pub(super) fn land_later(&mut self, k: usize, at: Vec3, high: f32, yaw: f32) {
        self.feet[k] = Step::at(at, yaw);
        self.treads.lift(k, at.y - high);
    }
    pub(super) fn solve_legs(&mut self, f: &Frame, pose: &Pose, feet: &[Foot; 2]) {
        for (k, s) in [(0, -1.0), (1, 1.0)] {
            self.solve_leg(f, k, &feet[k], (pose.knee[k] * s).to_radians());
        }
    }
    /// Stand: Fuß bleibt am Boden, bis er zu weit weg ist, dann macht er einen Schritt.
    /// `exact`: Füße folgen genau der Pose.
    fn step_foot(&mut self, f: &Frame, k: usize, goal: &Goal, gait: &Gait, exact: bool) {
        let (w, right) = (gait.w, k == 1);
        let st = &mut self.feet[k];
        let landed = self.air && !f.i.airborne;
        if landed {
            self.falls.push(Footfall { pos: goal.want, yaw: goal.yaw, right, force: 1.0, on: 0 });
        }
        if self.fresh || landed || f.i.airborne || exact {
            *st = Step::at(goal.want, goal.yaw);
        }
        if st.t < 1.0 && st.advance(goal.want, goal.yaw, f.dt, f.u) && w < 0.5 {
            self.falls.push(Footfall { pos: st.pos, yaw: st.yaw, right, force: 0.6, on: 0 });
        }
        if w > 0.6 {
            // Beim Laufen führt der Gang, der Stand läuft unsichtbar mit
            *st = Step::at(goal.walk, goal.yaw);
            if goal.lands {
                self.falls.push(Footfall { pos: goal.walk, yaw: goal.yaw, right, force: 0.6 + 0.5 * gait.run, on: 0 });
            }
        } else if w <= 0.01 && st.t >= 1.0 {
            let far = Vec3::new(st.pos.x - goal.want.x, 0.0, st.pos.z - goal.want.z).length() / f.u;
            if far > 0.17 || wrap(st.yaw - goal.yaw).abs() > 38.0 {
                (st.from, st.from_yaw, st.t) = (st.pos, st.yaw, 0.0);
            }
        }
    }
    /// Stand und Gang mischen und den Fuß an den Boden anpassen. `swing`: Höhe und Neigung aus dem Gang.
    fn place_foot(&mut self, f: &Frame, k: usize, goal: &Goal, w: f32, swing: &Swing, above: f32) -> Foot {
        let (st, lift, pitch) = (self.feet[k], swing.lift, swing.pitch);
        let mut pos = st.pos.lerp(goal.walk, w);
        let yaw = st.yaw + wrap(goal.yaw - st.yaw) * w;
        let (move_, to) = match swing.way() {
            Some(q) if w > 0.5 => (Some(q), goal.land),
            _ if w <= 0.5 && st.t < 1.0 => (Some(st.t), goal.want),
            _ => (None, pos),
        };
        let g = self.tread(f, k, &Sole { at: pos, yaw, move_, to });
        for s in self.falls.iter_mut().filter(|s| s.right == (k == 1)) {
            (s.pos.y, s.on) = (g.y, g.entity);
        }
        pos.y = if f.i.airborne { f.i.pos.y } else { g.y } + (mix(st.lift, lift, w) + above) * f.u;
        let up = if f.i.airborne || lift * w > 0.02 { 0.35 } else { 1.0 };
        let gn = Vec3::Y.lerp(g.normal, up).normalize();
        let heel = mix(-st.lift * 160.0, pitch, w);
        // In der Luft hängt die Spitze, je höher das Bein angezogen ist
        let hang = if f.i.airborne { -36.0 * (above / 0.2).clamp(0.0, 1.0) } else { 0.0 };
        // Um den Ballen kippen: beim Abrollen hebt sich die Ferse
        let flat = Quat::from_rotation_arc(Vec3::Y, gn) * Quat::from_rotation_y(yaw.to_radians());
        let roll = Quat::from_rotation_x((heel + hang).to_radians());
        let ankle = Vec3::new(0.0, f.rig.ankle * f.i.scale, 0.0);
        let pivot = Vec3::new(0.0, 0.0, if heel + hang < 0.0 { -0.13 } else { 0.05 } * f.u);
        Foot {
            ankle: pos + flat * (pivot + roll * (ankle - pivot)),
            level: g.y,
            rot: flat * roll,
            flat,
            heel,
            pole: None,
        }
    }
    /// Knie und Knochen zwischen Hüfte und Fuß. `out`: Knie nach außen drehen, im Bogenmaß.
    fn solve_leg(&mut self, f: &Frame, k: usize, foot: &Foot, out: f32) {
        let l = &f.rig.leg[k];
        let hi = f.rig.spine[0];
        let (rh, hips) = self.global[hi];
        let hip = hips + rh * f.off(l.a, hi);
        let ahead = || (foot.flat * Quat::from_rotation_y(-out) * Vec3::new(0.0, 0.25, -1.0)).lerp(rh * FWD, 0.35);
        let pole = foot.pole.unwrap_or_else(ahead);
        let long = (l.la * f.i.scale, l.lb * f.i.scale);
        let (kn, an) = two_bone(hip, foot.ankle, long.0, long.1, pole);
        let side = rh * Vec3::X * if k == 0 { -1.0 } else { 1.0 };
        let clear = f.i.hold.and_then(|h| h.rock[2 + k]).and_then(|r| r.bend(hip, kn, an, side, 0.085 * f.u));
        let pole = f.ry
            * follow(&mut self.bent[2 + k], f.ry.inverse() * (an - hip), f.ry.inverse() * clear.unwrap_or(pole), f.dt);
        let kn = if f.i.hold.is_some() || self.settle.busy() {
            two_bone(hip, foot.ankle, long.0, long.1, pole).0
        } else {
            kn
        };
        let d0 = f.rig.bind[l.b] - f.rig.bind[l.a];
        let d1 = f.rig.bind[l.c] - f.rig.bind[l.b];
        let hinge0 = d0.cross(FWD).normalize();
        let side = (kn - hip).cross(pole).normalize_or_else(|| rh * Vec3::X);
        self.global[l.a] = (turn_to((kn - hip, side), (d0, hinge0)), hip);
        self.global[l.b] = (turn_to((an - kn, side), (d1, hinge0)), kn);
        self.global[l.c] = (foot.rot, an);
        if let Some(t) = f.rig.toe[k] {
            let heel = foot.heel;
            let bend = if heel < 0.0 { Quat::from_rotation_x((-heel * 0.75).to_radians()) } else { Quat::IDENTITY };
            self.global[t] = (foot.rot * bend, an + foot.rot * f.off(t, l.c));
        }
    }
}
