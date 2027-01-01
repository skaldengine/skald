mod belts;
mod body;
mod drive;
mod feel;
mod gears;
mod help;
mod hurt;
mod lean;
mod led;
mod make;
mod mend;
mod out;
mod pose;
mod rider;
mod shot;
mod step;
mod stock;
mod wheel;

pub use feel::Feel;
pub use help::Help;
pub use hurt::Hurt;
pub use out::{Out, Scrape, WheelOut};
pub use shot::Shot;

use crate::{
    desc::{CarDesc, TyreDesc},
    tyre::{Heat, Tyre},
};
use glam::{DVec3, Mat3, Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pedals {
    pub throttle: f32,
    pub brake: f32,
    pub steer: f32,
    pub hand: f32,
    pub clutch: f32,
    #[serde(default)]
    pub pilot: bool,
    #[serde(default)]
    pub direct: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Air {
    pub wind: Vec3,
    pub draft: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wheel {
    pub travel: f32,
    pub rate: f32,
    pub spin: f32,
    pub turn: f32,
    pub bend: Vec2,
    pub heat: Heat,
    pub abs: f32,
    pub steer: f32,
    #[serde(default)]
    pub flat: f32,
    #[serde(default)]
    pub leak: f32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub pos: DVec3,
    pub rot: Quat,
    pub vel: Vec3,
    pub spin: Vec3,
    pub wheels: [Wheel; 4],
    pub engine: f32,
    pub boost: f32,
    pub gear: i32,
    pub next: i32,
    pub shift: f32,
    pub since: f32,
    pub hold: f32,
    pub push: f32,
    pub steer: f32,
    pub cut: bool,
    pub traction: f32,
    pub air: f32,
    #[serde(default)]
    pub fuel: f32,
    #[serde(default)]
    pub lean: f32,
    #[serde(default)]
    pub down: bool,
    #[serde(default)]
    pub body: Vec3,
}

#[derive(Clone, Debug)]
struct Fixed {
    inertia: Vec3,
    sprung: f32,
    hub: [Vec3; 4],
    rest: [f32; 2],
    free: [f32; 2],
    damp: [[f32; 2]; 2],
    wheel_inertia: [f32; 2],
    up: Vec<f32>,
    tyre_size: [f32; 2],
    peak: f32,
    twist: f32,
}
#[derive(Clone, Debug)]
pub struct Car {
    pub desc: Arc<CarDesc>,
    pub tyres: [Tyre; 2],
    fixed: Fixed,
    pub s: State,
    pub pedals: Pedals,
    pub help: Help,
    pub auto: bool,
    pub out: Out,
    pub thirst: f32,
    pub cap: f32,
    pub grip: [f32; 4],
    pub hurt: Hurt,
    pub feel: Feel,
    safe: (Vec3, Quat),
}

impl Car {
    pub fn new(desc: Arc<CarDesc>, tyres: &[TyreDesc; 2], pos: Vec3, rot: Quat) -> Self {
        let mid = desc.middle();
        let (fixed, rubber) = make::fixed(&desc, tyres);
        let wheel = |a: usize| Wheel {
            travel: 0.0,
            rate: 0.0,
            spin: 0.0,
            turn: 0.0,
            bend: Vec2::ZERO,
            heat: Heat::warm(&tyres[a]),
            abs: 1.0,
            steer: 0.0,
            flat: 0.0,
            leak: 0.0,
        };
        let s = State {
            pos: (pos + rot * mid).as_dvec3(),
            rot,
            vel: Vec3::ZERO,
            spin: Vec3::ZERO,
            wheels: [wheel(0), wheel(0), wheel(1), wheel(1)],
            engine: desc.engine.idle * RPM,
            boost: 0.0,
            gear: 1,
            next: 1,
            shift: 0.0,
            since: 1.0,
            hold: 0.0,
            steer: 0.0,
            cut: false,
            traction: 1.0,
            air: 0.0,
            push: 0.0,
            fuel: desc.tank,
            lean: 0.0,
            down: false,
            body: Vec3::ZERO,
        };
        let help = Help::level(0.5);
        Self {
            tyres: rubber,
            fixed,
            s,
            pedals: Pedals::default(),
            help,
            auto: true,
            out: Out::default(),
            thirst: 1.0,
            cap: f32::MAX,
            grip: [0.0; 4],
            hurt: Hurt::default(),
            feel: Feel::default(),
            safe: if pos.is_finite() && rot.is_finite() { (pos, rot) } else { (Vec3::ZERO, Quat::IDENTITY) },
            desc,
        }
    }
    pub fn origin(&self) -> Vec3 {
        (self.s.pos - (self.s.rot * self.desc.middle()).as_dvec3()).as_vec3()
    }
    pub fn forward(&self) -> Vec3 {
        self.s.rot * Vec3::NEG_Z
    }
    pub fn speed(&self) -> f32 {
        self.s.vel.dot(self.forward())
    }
    pub fn rpm(&self) -> f32 {
        self.s.engine / RPM
    }
    pub fn bump(&mut self, vel: Vec3, spin: Vec3) {
        self.s.vel += vel;
        self.s.spin += spin;
    }
    pub fn kick(&mut self, j: Vec3, at: Option<Vec3>) {
        let arm = at.map_or(Vec3::ZERO, |a| a - self.s.pos.as_vec3());
        self.struck(j.length() / self.desc.mass);
        self.s.vel += j / self.desc.mass;
        self.swirl(arm.cross(j));
    }
    pub fn swirl(&mut self, j: Vec3) {
        self.s.spin += self.s.rot * (self.s.rot.inverse() * j / self.fixed.inertia);
    }
    pub fn shift_to(&mut self, origin: Vec3, rot: Quat) {
        self.s.rot = rot;
        self.s.pos = (origin + rot * self.desc.middle()).as_dvec3();
    }
    pub fn renew(&mut self) {
        for i in 0..4 {
            self.fresh(i);
        }
        self.s.fuel = self.desc.tank;
    }
    fn basis(&self) -> Mat3 {
        Mat3::from_quat(self.s.rot)
    }
}
pub const RPM: f32 = std::f32::consts::TAU / 60.0;
