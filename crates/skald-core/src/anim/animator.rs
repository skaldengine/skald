pub use super::frame::Footfall;
pub(super) use super::frame::{Frame, Ground};
use super::{
    beast::Beast,
    bounce::Bounce,
    breath::Breath,
    clip::{Clip, EventDesc},
    cloth::{Drape, SheetSim},
    far::{Far, Stand},
    hold::Hold,
    layers::Playing,
    legs::Step,
    life::Life,
    math::damp,
    motion::{Aim, Go, Motion, Warp},
    own::Player,
    rig::Rig,
    saddle::Ride,
    settle::{FOOT, Settle},
    side::Side,
    tread::{Probe, Treads},
};
use glam::{Mat4, Quat, Vec2, Vec3};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Debug, Default)]
pub struct Input {
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub vel: Vec3,
    pub look: Option<Vec3>,
    pub wind: Vec3,
    pub airborne: bool,
    pub second: f32,
    pub on: u32,
    pub go: Go,
    pub hold: Option<Hold>,
    pub afloat: f32,
    pub flies: bool,
    pub narrow: f32,
    pub coarse: f32,
    pub bare: bool,
}
#[derive(Clone, Default)]
pub struct Line {
    pub at: Vec<Vec3>,
    pub up: Vec<Vec3>,
    pub turn: BTreeMap<usize, Quat>,
}
#[derive(Clone)]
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
    pub(super) drapes: Vec<Drape>,
    pub(super) look: Vec3,
    pub nod: Quat,
    pub share: f32,
    pub(super) lean: Vec3,
    pub(super) last_vel: Vec3,
    pub(super) hurt: Vec3,
    pub(super) hurt_v: Vec3,
    pub(super) time: f32,
    pub(super) fresh: bool,
    pub(super) air: bool,
    pub(super) moved: Vec3,
    pub worn: bool,
    pub(super) past: Vec<(Quat, Vec3)>,
    pub turned: f32,
    pub aim: Option<Aim>,
    pub(super) aims: Vec2,
    pub(super) far: Option<Box<Far>>,
    pub(super) stand: Option<Stand>,
    pub warp: Option<Warp>,
    pub motion: Option<Box<Motion>>,
    pub(super) own: Player,
    pub(super) lands: f32,
    pub(super) bent: [Option<Vec3>; 4],
    pub(super) push: [Vec3; 4],
    pub(super) settle: Settle,
    pub side: Side,
    pub breath: Breath,
    pub life: Life,
    pub(super) last_pos: Vec3,
    last_turn: Quat,
    pub beast: Beast,
    pub saddle: Option<Ride>,
    pub(super) bounce: Bounce,
    pub global: Vec<(Quat, Vec3)>,
    pub skin: Vec<[[f32; 4]; 3]>,
    pub weapon: [Mat4; 2],
    pub falls: Vec<Footfall>,
    pub fired: Vec<EventDesc>,
    pub finished: Option<String>,
    pub mirrored: bool,
}

impl Animator {
    pub fn new(rig: Arc<Rig>, base: Arc<Clip>) -> Self {
        let n = rig.bind.len();
        Self {
            line: Line::default(),
            sheets: vec![],
            drapes: vec![Drape::default(); rig.sheets.len()],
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
            aim: None,
            aims: Vec2::ZERO,
            far: None,
            stand: None,
            warp: None,
            motion: None,
            own: Player::default(),
            lands: 0.0,
            bent: [None; 4],
            push: [Vec3::ZERO; 4],
            settle: Settle::default(),
            side: Side::default(),
            breath: Breath::default(),
            life: Life::default(),
            last_pos: Vec3::ZERO,
            last_turn: Quat::IDENTITY,
            beast: Beast::default(),
            saddle: None,
            bounce: Bounce::default(),
            global: vec![(Quat::IDENTITY, Vec3::ZERO); n],
            skin: vec![[[0.0; 4]; 3]; n],
            weapon: [Mat4::IDENTITY; 2],
            falls: vec![],
            fired: vec![],
            finished: None,
            mirrored: false,
        }
    }
    pub fn flinch(&mut self, dir: Vec3) {
        self.hurt_v += dir;
        self.beast.flinch(dir);
    }
    pub fn is_fresh(&self) -> bool {
        self.fresh
    }
    pub fn is_posed(&self) -> bool {
        self.global.iter().any(|(_, at)| *at != Vec3::ZERO)
    }
    pub fn reset(&mut self) {
        self.fresh = true;
        self.still();
    }
    pub fn glide(&mut self) {
        self.settle.ask();
    }
    pub fn head_pos(&self) -> Option<Vec3> {
        let head = self.rig.beast.as_ref().and_then(|p| p.head);
        head.or_else(|| self.rig.bone("head")).map(|b| self.global[b].1)
    }
    pub fn bone_pos(&self, n: &str) -> Option<Vec3> {
        self.rig.bone(n).map(|b| self.global[b].1)
    }
    pub(super) fn solve_keyed(&mut self, i: &Input, dt: f32, ground: Ground, probe: Option<Probe>) {
        let rig = self.rig.clone();
        let mut own = None;
        if let Some(h) = self.steer(rig.unit() * i.scale, dt).filter(|_| i.hold.is_none()) {
            own = Some(Input { hold: Some(h), ..i.clone() });
        }
        let i = own.as_ref().unwrap_or(i);
        let held = i.hold.filter(|h| !h.walks);
        let ry = held.map_or_else(|| Quat::from_rotation_y(i.yaw.to_radians()), |h| h.body);
        let f = Frame { rig: &rig, i, dt, ground, probe, u: rig.unit() * i.scale, ry };
        if let Some(plan) = rig.beast.as_deref() {
            return self.solve_beast(&f, plan);
        }
        self.notice(&f);
        if self.air && !i.airborne {
            self.settle.ask();
        }
        if self.fresh {
            self.bent = [None; 4];
        }
        let mid = f.root(Vec3::Y * rig.bind[rig.spine[0]].y * i.scale);
        if self.settle.begin(dt, mid - self.last_pos, self.fresh) {
            let back = ry.inverse() * self.last_turn;
            self.bent.iter_mut().flatten().for_each(|b| *b = back * *b);
        }
        (self.last_pos, self.last_turn) = (mid, ry);
        let mut mix = self.blend(dt);
        if let Some(r) = self.saddle {
            self.sit(&f, &r, &mut mix);
        }
        let gait = self.step_gait(&f, mix.full);
        gait.sway(&mut mix.pose, mix.act);
        self.leap(&f, &gait, &mut mix);
        self.spring(&f, &mut mix.pose);
        if let Some(h) = self.breathe(&f) {
            let p = &mut mix.pose;
            (p.spine, p.chest, p.head) = (h.spine * p.spine, h.chest * p.chest, h.head * p.head);
        }
        let stands = [0, 1].map(|k| gait.w < 0.5 || gait.swing(k).way().is_none());
        self.live_keys(&f, &mut mix.pose, stands);
        let mut feet = match &held {
            Some(h) => self.hold_feet(&f, &mix.pose, h),
            None => self.plan_feet(&f, &mix.pose, &gait),
        };
        for (k, foot) in feet.iter_mut().enumerate() {
            let firm = held.map_or(0.0, |h| h.foot[k].w);
            (foot.rot, foot.ankle) = self.settle.ease(FOOT + k, (foot.rot, foot.ankle), firm);
            let rock = held.and_then(|h| h.rock[2 + k]);
            let out = rock.map_or(Vec3::ZERO, |r| r.before(foot.ankle, 0.06 * f.u) - foot.ankle);
            let push = &mut self.push[2 + k];
            *push = push.lerp(out, damp(28.0, dt));
            foot.ankle += *push * (1.0 - firm);
        }
        self.feel_ground(&f, &feet, stands);
        self.solve_torso(&f, &mix.pose, &feet);
        self.solve_arms(&f, &mix.pose);
        self.solve_legs(&f, &mix.pose, &feet);
        if !self.worn {
            self.cloth(&f);
        }
        self.fresh = false;
        self.air = i.airborne;
        self.hang_rest(&f);
        if !self.worn && !self.mixes() {
            self.write_skin(i.scale);
        }
    }
}
