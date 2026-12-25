//! Was die Engine von einem Ding teilt: Ort, Drehung, Animation, Aussehen. Hinein in Zellen und wieder heraus.
mod drawn;
mod seat;

pub use drawn::Art;
pub use seat::Seat;

use super::rules::Make;
use crate::{
    scene::object::Place,
    world::{AttachTo, Entity, Link, Look},
};
use glam::{EulerRot, Quat, Vec3};
use skald_net::share::{Copy, Kind, Mirror, Span, Value};

macro_rules! parts {
    ($($id:ident $name:literal $word:literal),* $(,)?) => {
        /// Ein Feld der Engine
        #[derive(Clone, std::marker::Copy, Debug, PartialEq)]
        pub enum F { $($id),* }
        impl F {
            pub const ALL: [F; PARTS] = [$(F::$id),*];
            pub fn name(self) -> &'static str { match self { $(F::$id => $name),* } }
            /// Wort in `send`, das es einschaltet
            pub fn word(self) -> &'static str { match self { $(F::$id => $word),* } }
        }
    };
}
pub const PARTS: usize = 44;
parts! {
    Pos "pos" "pos", Vel "vel" "pos", Leap "leap" "pos", On "on" "pos", Spot "spot" "pos", Off "off" "pos",
    Twist "twist" "pos", Turn "turn" "turn", Air "air" "clip", Clip "clip" "clip", Since "since" "clip",
    Rate "rate" "clip", Hold "hold" "clip", Base "base" "clip", Lean "lean" "clip", LookOn "look_on" "look", LookAt "look_at" "look",
    Shown "shown" "visible", Fade "dissolve" "visible", Scale "scale" "scale", Glow "glow" "glow", Tint "tint" "tint",
    Light "light" "light", Solid "solid" "solid",
    Image "image" "clip", Flip "flip" "turn", Alpha "alpha" "visible",
    Over "over" "clip", OverSince "over_since" "clip", OverRate "over_rate" "clip", Worn "parts" "bones",
    Bone1 "bone_1" "bones", Bone2 "bone_2" "bones", Bone3 "bone_3" "bones", Bone4 "bone_4" "bones",
    Bone5 "bone_5" "bones", Bone6 "bone_6" "bones", Reach1 "reach_1" "bones", Reach2 "reach_2" "bones",
    Reach3 "reach_3" "bones", Reach4 "reach_4" "bones",
    Horse "horse" "pos", Sat "sat" "pos", Way "way" "pos",
}
/// Zeiten von Animationen: Schritte je Sekunde
const FINE: f64 = 128.0;
/// Nach so vielen, anderthalb Tagen, beginnt ihre Zahl von vorn
const TURN: i64 = 1 << 24;
/// Kein Blick
const NOWHERE: Vec3 = Vec3::new(0.0, -5000.0, 0.0);

impl F {
    pub const WORDS: [&str; 11] =
        ["pos", "turn", "scale", "clip", "look", "visible", "glow", "tint", "light", "solid", "bones"];
    /// Hat ein Ding dieser Art so etwas?
    pub fn suits(self, m: Make) -> bool {
        match self {
            F::Air | F::Base | F::Lean | F::LookOn | F::LookAt | F::Horse | F::Sat | F::Way => m == Make::Figure,
            F::Clip | F::Since | F::Rate | F::Hold => m != Make::Thing,
            F::Image | F::Flip | F::Alpha => matches!(m, Make::Picture | Make::Puppet),
            F::Over | F::OverSince | F::OverRate | F::Worn => m == Make::Puppet,
            F::Bone1 | F::Bone2 | F::Bone3 | F::Bone4 | F::Bone5 | F::Bone6 => m == Make::Puppet,
            F::Reach1 | F::Reach2 | F::Reach3 | F::Reach4 => m == Make::Puppet,
            F::Light => m != Make::Figure,
            _ => true,
        }
    }
    pub fn kind(self, step: f32, m: Make) -> Kind {
        match self {
            F::Pos => Kind::Grid(step),
            F::Off => Kind::Grid(0.004),
            F::Vel | F::LookAt => Kind::Grid(0.02),
            F::Tint => Kind::Grid(0.01),
            F::Scale => Kind::Grid(0.001),
            F::Leap => Kind::Whole(0, 15),
            F::On | F::LookOn | F::Horse => Kind::Thing,
            F::Sat => Kind::Step(0.0, 0.02, 50),
            F::Way => Kind::Whole(0, 15),
            F::Spot => Kind::Whole(0, 1023),
            F::Twist | F::Lean => Kind::Turn,
            F::Turn => {
                if m == Make::Figure {
                    Kind::Angle
                } else {
                    Kind::Turn
                }
            }
            F::Air | F::Hold | F::Shown | F::Solid => Kind::Bool,
            F::Clip | F::Base | F::Over => Kind::Text(64),
            F::Image => Kind::Text(200),
            F::Worn => Kind::Text(400),
            F::Since | F::OverSince => Kind::Whole(0, TURN as i32 - 1),
            F::Rate if m == Make::Figure => Kind::Step(0.0, 0.05, 200),
            F::Fade | F::Alpha => Kind::Step(0.0, 0.01, 100),
            F::Glow | F::Light | F::Rate | F::OverRate => Kind::Number,
            F::Flip => Kind::Whole(0, 3),
            F::Bone1 | F::Bone2 | F::Bone3 | F::Bone4 | F::Bone5 | F::Bone6 => Kind::Grid(0.1),
            F::Reach1 | F::Reach2 | F::Reach3 | F::Reach4 => Kind::Grid(0.01),
        }
    }
}
/// Laufende Animation: Name, Sekunde des Servers, in der sie bei 0 war, Tempo, bleibt sie am Ende stehen?
#[derive(Clone, Debug, PartialEq)]
pub struct Playing {
    pub name: String,
    pub since: f64,
    pub rate: f32,
    pub hold: bool,
}
/// Wert eines Felds für die Leitung. `None`: bleibt, wie er war. `net`: Nummer eines Dings im Netz, `now`: Sekunden
pub fn value(
    f: F,
    e: &Entity,
    link: Option<Link>,
    (vel, leap): (Vec3, u8),
    now: f64,
    net: &dyn Fn(u32) -> Option<u16>,
) -> Option<Value> {
    let c = e.char.as_deref();
    let on = link.filter(|l| l.parent.and_then(net).is_some());
    let thing = |id: Option<u32>| id.and_then(net).map_or(Value::None, Value::Thing);
    let clip = || c.and_then(|c| c.anim.running());
    if c.is_none()
        && let Some(s) = &e.sprite
        && !f.suits(Make::Thing)
    {
        return drawn::value(f, s, now);
    }
    Some(match f {
        // Was an etwas hängt, folgt ihm von selbst
        F::Pos | F::Vel if on.is_some() => return None,
        F::Pos => Value::Vector(e.pos),
        F::Vel => Value::Vector(vel),
        F::Leap => Value::Number(leap as f64),
        F::On => thing(on.and_then(|l| l.parent)),
        F::Spot => Value::Number(match on?.socket {
            AttachTo::Root | AttachTo::Fixed => 0.0,
            AttachTo::Hand(k) => 1.0 + k as f64,
            AttachTo::Bone(k) => 3.0 + k as f64,
        }),
        F::Off => Value::Vector(on?.local.pos),
        F::Twist => Value::Turn(on?.local.rot),
        F::Turn => match c {
            Some(c) => Value::Number(c.yaw as f64),
            None => Value::Turn(e.rot),
        },
        F::Air => Value::Bool(c.is_some_and(|c| !c.grounded)),
        F::Clip => Value::Text(clip().map_or(String::new(), |p| p.name.into())),
        F::Since => {
            // Am Ende angekommen und stehen geblieben: Es bleibt beim ersten Beginn
            let p = clip().filter(|p| !p.over)?;
            let steps = ((now - (p.t / p.speed.max(0.05)) as f64) * FINE).round();
            Value::Number((steps as i64).rem_euclid(TURN) as f64)
        }
        F::Rate => Value::Number(clip()?.speed as f64),
        F::Hold => Value::Bool(clip()?.hold),
        F::Base => Value::Text(c?.anim.base.name.clone()),
        F::Lean => Value::Turn(c?.marks.lean.unwrap_or(Quat::IDENTITY)),
        F::LookOn => match c?.look {
            Look::Entity(id) => thing(Some(id)),
            _ => Value::None,
        },
        F::LookAt => Value::Vector(match c?.look {
            Look::At(p) => p,
            _ => NOWHERE,
        }),
        F::Shown => Value::Bool(e.visible),
        F::Fade => Value::Number(e.dissolve as f64),
        F::Scale => Value::Vector(e.scale),
        F::Glow => Value::Number(e.glow as f64),
        F::Tint => {
            // Stärke und Farbe in einem: Die Farbe selbst bleibt unter 10
            let [r, g, b, a] = e.tint;
            Value::Vector(
                Vec3::new(r.clamp(0.0, 9.9), g.clamp(0.0, 9.9), b.clamp(0.0, 9.9)) + (a * 100.0).round() * 10.0,
            )
        }
        F::Light => Value::Number(e.light.as_ref()?.strength() as f64),
        F::Solid => Value::Bool(c.map_or(is_solid(e).unwrap_or(false), |c| c.solid)),
        F::Horse => thing(seat::mount(c?).map(|m| m.on)),
        F::Sat => Value::Number(seat::mount(c?)?.k as f64),
        F::Way => Value::Number(seat::way(&seat::mount(c?)?) as f64),
        // Nur an Bildern in 2D
        _ => return None,
    })
}
/// Ist sein Körper an? In 2D liegt er woanders
pub fn is_solid(e: &Entity) -> Option<bool> {
    e.body.as_ref().map(|b| b.on).or(e.body2.as_ref().map(|b| b.wish))
}
/// Beginn einer Animation: Kleine Unterschiede sind nur Rundung und keine Nachricht wert
pub fn same_since(old: i32, new: i32) -> bool {
    let d = (new as i64 - old as i64).rem_euclid(TURN);
    d <= 5 || d >= TURN - 5
}
/// Liest die Felder eines Dings aus dem Spiegel, gemischt für einen Augenblick
pub struct Seen<'a> {
    pub mirror: &'a Mirror,
    pub copy: &'a Copy,
    pub span: &'a Span<'a>,
    pub parts: &'a [Option<usize>; PARTS],
}
impl Seen<'_> {
    fn get(&self, f: F) -> Option<Value> {
        Some(self.mirror.mix(self.copy, self.parts[f as usize]?, self.span))
    }
    /// Ohne Mischen: Zwischen zwei Farben oder Blickzielen läge nichts Sinnvolles
    fn last(&self, f: F) -> Option<Vec3> {
        let at = &self.mirror.plans[self.copy.plan].fields[self.parts[f as usize]?];
        let v = at.kind.unpack(&self.span.b[at.span()], &self.mirror.texts);
        if let Value::Vector(v) = v { Some(v) } else { None }
    }
    pub fn vector(&self, f: F) -> Option<Vec3> {
        self.get(f).and_then(|v| if let Value::Vector(v) = v { Some(v) } else { None })
    }
    pub fn number(&self, f: F) -> Option<f64> {
        self.get(f).and_then(|v| if let Value::Number(v) = v { Some(v) } else { None })
    }
    pub fn flag(&self, f: F) -> Option<bool> {
        self.get(f).and_then(|v| if let Value::Bool(v) = v { Some(v) } else { None })
    }
    pub fn text(&self, f: F) -> Option<String> {
        self.get(f).and_then(|v| if let Value::Text(v) = v { Some(v) } else { None })
    }
    /// `None`: wird nicht geteilt. `Some(None)`: kein Ding
    pub fn thing(&self, f: F) -> Option<Option<u16>> {
        self.get(f).map(|v| if let Value::Thing(v) = v { Some(v) } else { None })
    }
    pub fn turn(&self) -> Option<Quat> {
        match self.get(F::Turn)? {
            Value::Turn(q) => Some(q),
            Value::Number(yaw) => Some(Quat::from_rotation_y((yaw as f32).to_radians())),
            _ => None,
        }
    }
    /// Lage des Leibs, `None`: aufrecht
    pub fn lean(&self) -> Option<Quat> {
        let q = if let Value::Turn(q) = self.get(F::Lean)? { q } else { return None };
        (q.angle_between(Quat::IDENTITY) > 0.02).then_some(q)
    }
    pub fn yaw(&self) -> Option<f32> {
        match self.get(F::Turn)? {
            Value::Number(y) => Some(y as f32),
            Value::Turn(q) => Some(q.to_euler(EulerRot::YXZ).0.to_degrees()),
            _ => None,
        }
    }
    /// `now`: gezeigter Augenblick in Sekunden
    pub fn clip(&self, now: f64) -> Option<Option<Playing>> {
        let name = self.text(F::Clip)?;
        let n = (now * FINE) as i64;
        let off = (self.number(F::Since)? as i64 - n + TURN / 2).rem_euclid(TURN) - TURN / 2;
        let since = (n + off) as f64 / FINE;
        let rate = self.number(F::Rate)? as f32;
        let hold = self.flag(F::Hold)?;
        Some((!name.is_empty()).then_some(Playing { name, since, rate, hold }))
    }
    pub fn tint(&self) -> Option<[f32; 4]> {
        let v = self.last(F::Tint)?;
        let a = (v.x / 10.0).floor().max(0.0);
        let c = v - a * 10.0;
        Some([c.x, c.y, c.z, a / 100.0])
    }
    /// Woran es hängt und wo dort
    pub fn attach(&self, parent: u32, scale: Vec3) -> Option<Link> {
        let socket = match self.number(F::Spot)? as usize {
            0 => AttachTo::Fixed,
            k @ (1 | 2) => AttachTo::Hand(k - 1),
            k => AttachTo::Bone(k - 3),
        };
        let rot = match self.get(F::Twist)? {
            Value::Turn(q) => q,
            _ => Quat::IDENTITY,
        };
        let local = Place { pos: self.vector(F::Off)?, rot, scale };
        Some(Link { parent: Some(parent), local, socket, active: true })
    }
    pub fn look(&self, ent: impl Fn(u16) -> Option<u32>) -> Option<Look> {
        if let Some(id) = self.thing(F::LookOn)?.and_then(ent) {
            return Some(Look::Entity(id));
        }
        let p = self.last(F::LookAt)?;
        Some(if p.y < -4000.0 { Look::None } else { Look::At(p) })
    }
}
