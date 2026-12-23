//! Der Bewegungszustand einer Figur und der Ablauf eines Bildes: Haltung, Gang, Rumpf, Arme, Beine, Stoff.
use super::{
    beast::Beast,
    clip::{Clip, EventDesc},
    cloth::SheetSim,
    hold::Hold,
    layers::Playing,
    legs::Step,
    math::damp,
    motion::{Go, Motion, Warp},
    rig::Rig,
    saddle::{Bounce, Ride},
    settle::{FOOT, Settle},
    tread::{Probe, Treads},
};
use glam::{Mat4, Quat, Vec3};
use std::{collections::BTreeMap, sync::Arc};

/// Eine Bewegung der Füße, für Schritte, Spuren und Geräusche.
#[derive(Clone, Copy, Debug)]
pub struct Footfall {
    pub pos: Vec3,
    pub yaw: f32,
    pub right: bool,
    pub force: f32,
    /// Ding, auf dem er steht, 0 = Gelände
    pub on: u32,
}
#[derive(Clone, Debug, Default)]
pub struct Input {
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
    /// Geschwindigkeit in der Welt
    pub vel: Vec3,
    pub look: Option<Vec3>,
    pub wind: Vec3,
    /// Wie stark das Gelände die Füße kippt
    pub airborne: bool,
    /// Abstand der linken Hand von der rechten an der Waffe, Meter
    pub second: f32,
    /// Ding, auf dem die Figur steht, 0 = Gelände
    pub on: u32,
    /// Was sie will, für Knochenbewegungen
    pub go: Go,
    /// Hände und Füße haben Halt an der Welt, statt auf dem Boden zu gehen
    pub hold: Option<Hold>,
    /// So viel vom Körper ist unter Wasser, 0..1: Stoff schwebt
    pub afloat: f32,
    /// Setzt die Füße voreinander statt nebeneinander, 0..1
    pub narrow: f32,
}
/// Linie, der ein freier Körper folgt, und was Skripte dazu drehen
#[derive(Default)]
pub struct Line {
    pub at: Vec<Vec3>,
    pub up: Vec<Vec3>,
    pub turn: BTreeMap<usize, Quat>,
}
pub struct Animator {
    pub line: Line,
    pub rig: Arc<Rig>,
    pub base: Arc<Clip>,
    pub(super) old_base: Option<(Arc<Clip>, f32)>,
    pub(super) layers: Vec<Playing>,
    pub phase: f32,
    pub(super) walk: f32,
    pub(super) gait: Vec3,
    pub(super) feet: [Step; 2],
    pub(super) treads: Treads,
    pub(super) sheets: Vec<SheetSim>,
    pub(super) look: Vec3,
    /// Vom Gesicht: zusätzliche Haltung des Kopfes und sein Anteil an einem Blick
    pub nod: Quat,
    pub share: f32,
    pub(super) lean: Vec3,
    pub(super) last_vel: Vec3,
    pub(super) hurt: Vec3,
    pub(super) hurt_v: Vec3,
    pub(super) time: f32,
    pub(super) fresh: bool,
    /// War im letzten Bild in der Luft
    pub(super) air: bool,
    pub(super) moved: Vec3,
    /// Etwas anderes zieht der Figur die fertige Haltung an, siehe `wear`
    pub worn: bool,
    /// Knochen im letzten Bild
    past: Vec<(Quat, Vec3)>,
    /// Drehung aus dem Weg einer Aufnahme seit dem letzten Abholen, Bogenmaß
    pub turned: f32,
    pub warp: Option<Warp>,
    /// Nur für Figuren mit Knochenbewegungen
    pub motion: Option<Box<Motion>>,
    /// Sekunden, in denen nach einer Landung noch der Gang die Beine führt
    pub(super) lands: f32,
    /// Wohin Ellenbogen und Knie zuletzt knickten, in Figurachsen
    pub(super) bent: [Option<Vec3>; 4],
    /// So weit hält der Fels die Füße gerade ab
    pub(super) push: [Vec3; 2],
    pub(super) settle: Settle,
    pub(super) last_pos: Vec3,
    pub beast: Beast,
    /// Sitzt auf einem Tier
    pub saddle: Option<Ride>,
    pub(super) bounce: Bounce,
    /// Ergebnis: Knochen in der Welt
    pub global: Vec<(Quat, Vec3)>,
    pub skin: Vec<[[f32; 4]; 3]>,
    pub weapon: [Mat4; 2],
    pub falls: Vec<Footfall>,
    pub fired: Vec<EventDesc>,
    pub finished: Option<String>,
}

/// Höhe und Normale des Bodens an einer Stelle
pub(super) type Ground<'a> = &'a dyn Fn(f32, f32) -> (f32, Vec3);
/// Was in einem Bild für alle Körperteile gilt
pub(super) struct Frame<'a> {
    pub rig: &'a Rig,
    pub i: &'a Input,
    pub dt: f32,
    pub ground: Ground<'a>,
    /// Ertastet feste Körper unter den Füßen. Fehlt, wo keine in der Nähe sind
    pub probe: Option<Probe<'a>>,
    /// Meter in der Welt je Meter in der Pose
    pub u: f32,
    /// Blickrichtung der Figur
    pub ry: Quat,
}
impl Frame<'_> {
    /// Von Figurachsen in die Welt
    pub fn root(&self, v: Vec3) -> Vec3 {
        self.i.pos + self.ry * v
    }
    /// Knochen `c` in Ruhe, von Knochen `p` aus gesehen
    pub fn off(&self, c: usize, p: usize) -> Vec3 {
        (self.rig.bind[c] - self.rig.bind[p]) * self.i.scale
    }
}

impl Animator {
    pub fn new(rig: Arc<Rig>, base: Arc<Clip>) -> Self {
        let n = rig.bind.len();
        Self {
            line: Line::default(),
            sheets: vec![SheetSim::default(); rig.sheets.len()],
            rig,
            base,
            old_base: None,
            layers: vec![],
            phase: 0.0,
            walk: 0.0,
            gait: Vec3::ZERO,
            feet: Default::default(),
            treads: Treads::default(),
            look: Vec3::ZERO,
            nod: Quat::IDENTITY,
            share: 1.0,
            lean: Vec3::ZERO,
            last_vel: Vec3::ZERO,
            hurt: Vec3::ZERO,
            hurt_v: Vec3::ZERO,
            time: 0.0,
            fresh: true,
            air: false,
            moved: Vec3::ZERO,
            worn: false,
            past: vec![],
            turned: 0.0,
            warp: None,
            motion: None,
            lands: 0.0,
            bent: [None; 4],
            push: [Vec3::ZERO; 2],
            settle: Settle::default(),
            last_pos: Vec3::ZERO,
            beast: Beast::default(),
            saddle: None,
            bounce: Bounce::default(),
            global: vec![(Quat::IDENTITY, Vec3::ZERO); n],
            skin: vec![[[0.0; 4]; 3]; n],
            weapon: [Mat4::IDENTITY; 2],
            falls: vec![],
            fired: vec![],
            finished: None,
        }
    }
    /// Treffer: Oberkörper federt in Schlagrichtung (Welt) weg.
    pub fn flinch(&mut self, dir: Vec3) {
        self.hurt_v += dir;
        self.beast.flinch(dir);
    }
    pub fn is_fresh(&self) -> bool {
        self.fresh
    }
    /// Nach einem Ortswechsel: Füße und Stoff neu ansetzen.
    pub fn reset(&mut self) {
        self.fresh = true;
    }
    /// Gleich ändert sich die Haltung sprunghaft: Der Körper holt den Sprung weich ein.
    pub fn glide(&mut self) {
        self.settle.ask();
    }
    /// Kopf, wie immer er im Skelett heißt
    pub fn head_pos(&self) -> Option<Vec3> {
        let head = self.rig.beast.as_ref().and_then(|p| p.head);
        head.or_else(|| self.rig.bone("head")).map(|b| self.global[b].1)
    }
    pub fn bone_pos(&self, n: &str) -> Option<Vec3> {
        self.rig.bone(n).map(|b| self.global[b].1)
    }

    /// Pose berechnen. `ground(x, z)` liefert Höhe und Normale des Bodens, `probe` auch feste Körper darauf.
    pub fn solve(&mut self, i: &Input, dt: f32, ground: &dyn Fn(f32, f32) -> (f32, Vec3), probe: Option<Probe>) {
        self.falls.clear();
        self.past.clone_from(&self.global);
        if self.motion.is_some() {
            return self.solve_bones(i, dt, ground, probe);
        }
        let rig = self.rig.clone();
        let leib = i.hold.filter(|h| !h.walks);
        let ry = leib.map_or_else(|| Quat::from_rotation_y(i.yaw.to_radians()), |h| h.body);
        let f = Frame { rig: &rig, i, dt, ground, probe, u: rig.unit() * i.scale, ry };
        if let Some(plan) = rig.beast.as_deref() {
            return self.solve_beast(&f, plan);
        }
        self.notice(&f);
        if self.air && !i.airborne {
            // Gelandet: die Füße gleiten aus dem Flug unter den Körper
            self.settle.ask();
        }
        if self.fresh {
            self.bent = [None; 4];
        }
        self.settle.begin(dt, i.pos - self.last_pos, self.fresh);
        self.last_pos = i.pos;
        let mut mix = self.blend(dt);
        if let Some(r) = self.saddle {
            self.sit(&f, &r, &mut mix);
        }
        let gait = self.step_gait(&f, mix.full);
        gait.sway(&mut mix.pose, mix.act);
        self.spring(&f, &mut mix.pose);
        let mut feet = match &leib {
            Some(h) => self.hold_feet(&f, &mix.pose, h),
            None => self.plan_feet(&f, &mix.pose, &gait),
        };
        for (k, foot) in feet.iter_mut().enumerate() {
            let firm = leib.map_or(0.0, |h| h.foot[k].w);
            (foot.rot, foot.ankle) = self.settle.ease(FOOT + k, (foot.rot, foot.ankle), firm);
            let rock = leib.and_then(|h| h.rock[k]);
            let out = rock.map_or(Vec3::ZERO, |r| r.before(foot.ankle, 0.06 * f.u) - foot.ankle);
            self.push[k] = self.push[k].lerp(out, damp(28.0, dt));
            foot.ankle += self.push[k] * (1.0 - firm);
        }
        self.solve_torso(&f, &mix.pose, &feet);
        self.solve_arms(&f, &mix.pose);
        self.solve_legs(&f, &mix.pose, &feet);
        if !self.worn {
            self.cloth(&f);
        }
        self.fresh = false;
        self.air = i.airborne;
        self.hang_rest(&f);
        if !self.worn {
            self.write_skin(i.scale);
        }
    }
    /// Haltung für `moving` merken, wenn in diesem Bild keine Animation gerechnet wurde
    pub fn remember(&mut self) {
        self.past.clone_from(&self.global);
    }
    /// Geschwindigkeit und Drehung eines Knochens seit dem letzten Bild
    pub fn moving(&self, bone: usize, dt: f32) -> (Vec3, Vec3) {
        let (Some((q0, p0)), (q1, p1)) = (self.past.get(bone).copied(), self.global[bone]) else {
            return Default::default();
        };
        let v = (p1 - p0) / dt;
        // Nach einem Ortswechsel sagt der Unterschied nichts
        if v.length() > 40.0 {
            return Default::default();
        }
        let q = q1 * q0.inverse();
        (v, (if q.w < 0.0 { -q } else { q }).to_scaled_axis() / dt)
    }
    /// Übrige Knochen hängen an ihren Eltern
    pub(super) fn hang_rest(&mut self, f: &Frame) {
        let rig = f.rig;
        for b in (0..rig.bind.len()).filter(|b| !rig.posed(*b)) {
            self.global[b] = if rig.parent[b] < 0 {
                (f.ry, f.i.pos + f.ry * (rig.bind[b] * f.i.scale))
            } else {
                let p = rig.parent[b] as usize;
                let (q, t) = self.global[p];
                (q, t + q * f.off(b, p))
            };
        }
    }
    pub(super) fn write_skin(&mut self, scale: f32) {
        (0..self.rig.bind.len()).for_each(|b| self.skin_bone(b, scale));
    }
    pub(super) fn skin_bone(&mut self, b: usize, scale: f32) {
        let (q, p) = self.global[b];
        self.skin[b] = skin_bone(q, p, self.rig.bind[b], scale);
    }
}
/// Knochen für die Karte: Drehung, Verschiebung, Größe als duale Quaternion. `bind`: Ruhelage im Modell
pub(super) fn skin_bone(q: Quat, p: Vec3, bind: Vec3, scale: f32) -> [[f32; 4]; 3] {
    let t = p - q * (bind * scale);
    let d = Quat::from_xyzw(t.x, t.y, t.z, 0.0) * q;
    [q.into(), [d.x * 0.5, d.y * 0.5, d.z * 0.5, d.w * 0.5], [scale, 0.0, 0.0, 0.0]]
}
