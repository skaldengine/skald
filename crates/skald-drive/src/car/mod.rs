//! Ein fahrendes Auto: sein Zustand und ein Schritt. Es rechnet seinen Körper selbst und erfährt von außen nur, wenn es
//! irgendwo angestoßen ist (`bump`).
mod belts;
mod body;
mod drive;
mod gears;
mod help;
mod lean;
mod led;
mod mend;
mod out;
mod pose;
mod rider;
mod shot;
mod step;
mod stock;
mod wheel;

pub use help::Help;
pub use out::{Out, Scrape, WheelOut};
pub use shot::Shot;

use crate::{
    desc::{CarDesc, TyreDesc},
    tyre::{Heat, Tyre},
};
use glam::{DVec3, Mat3, Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Was der Fahrer tut
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pedals {
    pub throttle: f32,
    pub brake: f32,
    /// −1 links bis 1 rechts
    pub steer: f32,
    pub hand: f32,
    /// 1 = getreten
    pub clutch: f32,
    /// Ein Fahrer des Rechners: `steer` ist genau der Anteil des Einschlags, die Lenkhilfe lässt ihn in Ruhe, und das
    /// Auto bremst ein Schleudern immer etwas ab
    #[serde(default)]
    pub pilot: bool,
}
/// Luft um das Auto
#[derive(Clone, Copy, Debug, Default)]
pub struct Air {
    pub wind: Vec3,
    /// Windschatten, 0 bis 1
    pub draft: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wheel {
    /// Einfederung, positiv = eingetaucht, und ihr Tempo
    pub travel: f32,
    pub rate: f32,
    /// rad/s vorwärts und Drehwinkel fürs Bild
    pub spin: f32,
    pub turn: f32,
    /// Verformung des Reifens längs und quer, m
    pub bend: Vec2,
    pub heat: Heat,
    /// Was ABS vom Bremsdruck übrig lässt
    pub abs: f32,
    /// Lenkeinschlag im Bogenmaß, rechts positiv
    pub steer: f32,
    /// Wie platt der Reifen ist, 0 bis 1, und wie viel davon je Sekunde dazukommt
    #[serde(default)]
    pub flat: f32,
    #[serde(default)]
    pub leak: f32,
}
/// Alles, was sich an einem Auto bewegt. Damit lässt es sich merken, übertragen und zurückspulen
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    /// Schwerpunkt
    pub pos: DVec3,
    pub rot: Quat,
    pub vel: Vec3,
    /// Drehung in Weltachsen, rad/s
    pub spin: Vec3,
    pub wheels: [Wheel; 4],
    /// Motor, rad/s
    pub engine: f32,
    pub boost: f32,
    /// −1 rückwärts, 0 Leerlauf
    pub gear: i32,
    /// Dieser Gang kommt nach `shift` Sekunden
    pub next: i32,
    pub shift: f32,
    /// Sekunden seit dem letzten Gangwechsel und wie lange die Bremse im Stand schon gehalten wird
    pub since: f32,
    pub hold: f32,
    /// Wie eilig es zuletzt war: steigt sofort, sinkt langsam. Kurz vom Gas heißt noch nicht hochschalten
    pub push: f32,
    /// Lenkung am Rad, Bogenmaß, rechts positiv
    pub steer: f32,
    /// Begrenzer hat abgeschaltet
    pub cut: bool,
    /// Was die Schlupfregelung vom Gas übrig lässt
    pub traction: f32,
    /// Sekunden ohne Bodenkontakt
    pub air: f32,
    /// Liter im Tank. Zählt nur, wenn das Auto einen hat
    #[serde(default)]
    pub fuel: f32,
    /// Motorrad: Schräglage, die der Fahrer will, im Bogenmaß, und ob es liegt
    #[serde(default)]
    pub lean: f32,
    #[serde(default)]
    pub down: bool,
    /// Und wie der Fahrer sich verlagert hat, siehe [`Car::rider`]
    #[serde(default)]
    pub body: Vec3,
}

/// Feste Werte, aus der Beschreibung gerechnet
#[derive(Clone, Debug)]
struct Fixed {
    /// Trägheit im Auto und ihr Kehrwert
    inertia: Vec3,
    /// Gefederte Masse
    sprung: f32,
    /// Je Achse: Naben vom Schwerpunkt aus stehen in `hub`
    hub: [Vec3; 4],
    /// Last der Feder im Stand
    rest: [f32; 2],
    /// Freier Radius: im Stand steht die Nabe auf `radius`
    free: [f32; 2],
    /// Dämpfung in Ns/m, Druck und Zug
    damp: [[f32; 2]; 2],
    wheel_inertia: [f32; 2],
    /// Höchste Drehzahl je Gang beim Hochschalten, rad/s
    up: Vec<f32>,
    /// Größe des Reifens gegen den eines Autos
    tyre_size: [f32; 2],
    peak: f32,
}
#[derive(Clone, Debug)]
pub struct Car {
    pub desc: Arc<CarDesc>,
    pub tyres: [Tyre; 2],
    fixed: Fixed,
    pub s: State,
    pub pedals: Pedals,
    pub help: Help,
    /// Schaltet selbst
    pub auto: bool,
    pub out: Out,
    /// Wie schnell Reifen und Tank leer werden: 0 = nie, 1 = wie in Wirklichkeit
    pub thirst: f32,
    /// Schneller lässt der Begrenzer es nicht fahren, m/s
    pub cap: f32,
    /// Was die Reifen im letzten kleinen Schritt halten konnten, N
    pub grip: [f32; 4],
    /// Wo es zuletzt heil stand, vom Ursprung aus
    safe: (Vec3, Quat),
}

impl Car {
    /// Steht mit dem Ursprung bei `pos`, Blick nach −z gedreht um `rot`
    pub fn new(desc: Arc<CarDesc>, tyres: &[TyreDesc; 2], pos: Vec3, rot: Quat) -> Self {
        let mid = desc.middle();
        let axles = [&desc.front, &desc.rear];
        let share = [desc.balance, 1.0 - desc.balance];
        let sprung = (desc.mass - 2.0 * (axles[0].wheel_mass + axles[1].wheel_mass)).max(desc.mass * 0.4);
        // So verteilt, dass der Wagenkasten ohne Nicken steht
        let rest = share.map(|s| sprung * s * 0.5 * crate::G);
        let load = [0, 1].map(|a| rest[a] + axles[a].wheel_mass * crate::G);
        let normal = desc.mass * 0.25 * crate::G;
        let damp = [0, 1].map(|a| {
            let c = 2.0 * (axles[a].spring * 1000.0 * rest[a] / crate::G).sqrt();
            axles[a].damping.map(|d| c * d)
        });
        let tyre = |a: usize| Tyre::new(&tyres[a], axles[a].radius, normal);
        let fixed = Fixed {
            inertia: desc.turning(),
            sprung,
            hub: [0, 1, 2, 3].map(|i| desc.hub(i) - mid),
            rest,
            free: [0, 1].map(|a| axles[a].radius + load[a] / (tyres[a].spring * 1000.0)),
            damp,
            // Reifen und Felge: viel Masse außen. Ein Drittel gehört zur Aufhängung und dreht sich nicht
            wheel_inertia: [0, 1].map(|a| 0.62 * 0.8 * axles[a].wheel_mass * axles[a].radius.powi(2)),
            up: gears::points(&desc),
            tyre_size: [0, 1].map(|a| (axles[a].width * axles[a].radius / 0.08).clamp(0.1, 8.0)),
            peak: desc.engine.peak(),
        };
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
            tyres: [tyre(0), tyre(1)],
            fixed,
            s,
            pedals: Pedals::default(),
            help,
            auto: true,
            out: Out::default(),
            thirst: 1.0,
            cap: f32::MAX,
            grip: [0.0; 4],
            safe: if pos.is_finite() && rot.is_finite() { (pos, rot) } else { (Vec3::ZERO, Quat::IDENTITY) },
            desc,
        }
    }
    /// Ursprung des Autos: am Boden, mittig zwischen den Achsen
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
    /// Ein Stoß von außen hat Tempo und Drehung um so viel geändert
    pub fn bump(&mut self, vel: Vec3, spin: Vec3) {
        self.s.vel += vel;
        self.s.spin += spin;
    }
    /// Die Physik der Engine hat das Auto verschoben, etwa aus einer Wand heraus
    pub fn shift_to(&mut self, origin: Vec3, rot: Quat) {
        self.s.rot = rot;
        self.s.pos = (origin + rot * self.desc.middle()).as_dvec3();
    }
    /// Neue Reifen, voller Tank
    pub fn renew(&mut self) {
        for i in 0..4 {
            self.fresh(i);
        }
        self.s.fuel = self.desc.tank;
    }
    /// Rechts, oben, hinten in der Welt
    fn basis(&self) -> Mat3 {
        Mat3::from_quat(self.s.rot)
    }
}
/// rad/s je Umdrehung in der Minute
pub const RPM: f32 = std::f32::consts::TAU / 60.0;
