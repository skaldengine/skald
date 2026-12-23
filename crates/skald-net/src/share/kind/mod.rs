//! Arten von Werten: wie sie in `net.toml` heißen, wie sie gerundet werden und wie viele Bits ein neuer Wert kostet.
mod wire;

use super::Texts;
use glam::{Quat, Vec3};

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Bool,
    /// Ganze Zahl von, bis
    Whole(i32, i32),
    /// Kleinster Wert, Schritt, größte Nummer
    Step(f64, f64, i32),
    Word(Vec<String>),
    Number,
    Direction,
    /// Ort oder Geschwindigkeit in Schritten dieser Größe
    Grid(f32),
    Vector,
    /// Ding: seine Nummer im Netz + 1, 0 = keines
    Thing,
    Player,
    Text(usize),
    Turn,
    /// Grad, 4096 Schritte im Kreis
    Angle,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    None,
    Bool(bool),
    Number(f64),
    Text(String),
    Vector(Vec3),
    Turn(Quat),
    Thing(u16),
    Player(u8),
}
/// Kürzester Weg im Kreis
fn around(d: i32) -> i32 {
    (d + 2048).rem_euclid(4096) - 2048
}
const FINE: f32 = 2047.0;

impl Kind {
    /// Art aus dem Text in `net.toml`
    pub fn parse(t: &str) -> Result<Self, String> {
        let num =
            |s: &str| s.trim().parse::<f64>().map_err(|_| format!("'{}' in type '{t}' is not a number", s.trim()));
        Ok(match t.trim() {
            "yes/no" => Self::Bool,
            "number" => Self::Number,
            "direction" => Self::Direction,
            "position" => Self::Grid(0.004),
            "vector" => Self::Vector,
            "entity" => Self::Thing,
            "player" => Self::Player,
            "text" => Self::Text(64),
            s if s.starts_with("text ") => match num(&s[5..])? {
                n if (1.0..=4000.0).contains(&n) => Self::Text(n as usize),
                _ => return Err(format!("type '{t}': a text has 1 to 4000 bytes")),
            },
            s if s.contains("..") => {
                let (range, step) = s.split_once(" step ").map_or((s, None), |(a, b)| (a, Some(b)));
                let (a, b) = range.split_once("..").unwrap_or((range, ""));
                let (a, b) = (num(a)?, num(b)?);
                if a >= b || a.abs().max(b.abs()) > 1e9 {
                    return Err(format!("type '{t}': the first number must be smaller than the second"));
                }
                match step.map(num).transpose()? {
                    None if a.fract() == 0.0 && b.fract() == 0.0 => Self::Whole(a as i32, b as i32),
                    None => return Err(format!("type '{t}' needs a step, for example \"{s} step 0.01\"")),
                    Some(s) if s > 0.0 && (b - a) / s < 1e9 => Self::Step(a, s, ((b - a) / s).round() as i32),
                    Some(_) => return Err(format!("type '{t}': the step must be larger than 0")),
                }
            }
            s if s.contains('|') => {
                let w: Vec<String> = s.split('|').map(|w| w.trim().to_string()).collect();
                if w.iter().any(String::is_empty) || w.len() > 256 {
                    return Err(format!("type '{t}': write words with | between them, for example \"red|blue\""));
                }
                Self::Word(w)
            }
            _ => {
                return Err(format!(
                    "unknown type '{t}'. Possible: yes/no, 0..100, -1..1 step 0.1, red|blue, number, direction, \
                     position, vector, entity, player, text, text 40"
                ));
            }
        })
    }
    pub fn cells(&self) -> usize {
        match self {
            Self::Grid(_) | Self::Vector => 3,
            Self::Turn => 4,
            _ => 1,
        }
    }
    /// Zellen eines Werts, den noch niemand gesetzt hat
    pub fn blank(&self, out: &mut [i32]) {
        out.fill(0);
        if *self == Self::Turn {
            out[0] = 3;
        }
    }
    /// Runden. Zu große Zahlen werden begrenzt, eine andere Art ist ein Fehler
    pub fn pack(&self, v: &Value, texts: &mut Texts, out: &mut [i32]) -> Result<(), String> {
        let all = |out: &mut [i32], v: Vec3, f: &dyn Fn(f32) -> i32| {
            out.iter_mut().zip(v.to_array()).for_each(|(o, x)| *o = f(x))
        };
        match (self, v) {
            (_, Value::None) => self.blank(out),
            (Self::Bool, Value::Bool(b)) => out[0] = *b as i32,
            (Self::Whole(a, b), Value::Number(n)) => out[0] = (n.round() as i32).clamp(*a, *b).wrapping_sub(*a),
            (Self::Step(a, s, n), Value::Number(x)) => out[0] = (((x - a) / s).round() as i32).clamp(0, *n),
            (Self::Word(w), Value::Text(t)) => {
                let k = w.iter().position(|w| w == t);
                out[0] = k.ok_or_else(|| format!("'{t}' is not one of {}", w.join(", ")))? as i32
            }
            (Self::Number, Value::Number(n)) if n.is_finite() => out[0] = (*n as f32).to_bits() as i32,
            (Self::Direction, Value::Vector(v)) => out[0] = octa(*v),
            (Self::Grid(s), Value::Vector(v)) if v.is_finite() => all(out, *v, &|x| (x / s).round() as i32),
            (Self::Vector, Value::Vector(v)) if v.is_finite() => all(out, *v, &|x| x.to_bits() as i32),
            (Self::Thing, Value::Thing(i)) => out[0] = *i as i32 + 1,
            (Self::Player, Value::Player(p)) => out[0] = *p as i32,
            (Self::Text(most), Value::Text(t)) => {
                if t.len() > *most {
                    return Err(format!("the text has {} bytes, allowed are {most}", t.len()));
                }
                out[0] = texts.id(t)
            }
            (Self::Turn, Value::Turn(q)) => {
                let q = q.to_array();
                let k = (0..4).max_by(|a, b| q[*a].abs().total_cmp(&q[*b].abs())).unwrap_or(3);
                let s = FINE * std::f32::consts::SQRT_2 * q[k].signum();
                out[0] = k as i32;
                (0..4).filter(|i| *i != k).zip(1..).for_each(|(i, o)| out[o] = (q[i] * s).round() as i32);
            }
            (Self::Angle, Value::Number(d)) if d.is_finite() => {
                out[0] = (d.rem_euclid(360.0) / 360.0 * 4096.0).round() as i32 % 4096
            }
            _ => return Err(format!("expected {}, got {}", self.name(), v.name())),
        }
        Ok(())
    }
    pub fn unpack(&self, c: &[i32], texts: &Texts) -> Value {
        let f = |v: i32| f32::from_bits(v as u32);
        match self {
            Self::Bool => Value::Bool(c[0] != 0),
            Self::Whole(a, _) => Value::Number(a.wrapping_add(c[0]) as f64),
            // Auf kurze Zahlen gerundet: 0.3 statt 0.30000000000000004
            Self::Step(a, s, _) => Value::Number(((a + s * c[0] as f64) * 1e6).round() / 1e6),
            Self::Word(w) => Value::Text(w.get(c[0] as usize).cloned().unwrap_or_default()),
            Self::Number => Value::Number(f(c[0]) as f64),
            Self::Direction => Value::Vector(unocta(c[0])),
            Self::Grid(s) => Value::Vector(Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) * *s),
            Self::Vector => Value::Vector(Vec3::new(f(c[0]), f(c[1]), f(c[2]))),
            Self::Thing => u16::try_from(c[0] - 1).map_or(Value::None, Value::Thing),
            Self::Player => {
                if c[0] == 0 {
                    Value::None
                } else {
                    Value::Player(c[0] as u8)
                }
            }
            Self::Text(_) => Value::Text(texts.get(c[0]).into()),
            Self::Turn => {
                let (mut q, mut rest) = ([0.0; 4], 1.0f32);
                let k = c[0] as usize & 3;
                for (i, o) in (0..4).filter(|i| *i != k).zip(1..) {
                    q[i] = c[o] as f32 / (FINE * std::f32::consts::SQRT_2);
                    rest -= q[i] * q[i];
                }
                q[k] = rest.max(0.0).sqrt();
                Value::Turn(Quat::from_array(q).normalize())
            }
            Self::Angle => Value::Number(c[0] as f64 * 360.0 / 4096.0),
        }
    }
    /// Zwischen zwei Ständen. Was sich nicht mischen lässt, bleibt bis zum Ende beim ersten
    pub fn mix(&self, a: &[i32], b: &[i32], k: f32, texts: &Texts) -> Value {
        let (x, y) = (self.unpack(a, texts), self.unpack(b, texts));
        match (self, x, y) {
            (Self::Angle, Value::Number(x), _) => {
                Value::Number(x + around(b[0] - a[0]) as f64 * 360.0 / 4096.0 * k as f64)
            }
            (Self::Step(..) | Self::Number, Value::Number(x), Value::Number(y)) => {
                Value::Number(x + (y - x) * k as f64)
            }
            (Self::Grid(_) | Self::Vector, Value::Vector(x), Value::Vector(y)) => Value::Vector(x.lerp(y, k)),
            (Self::Turn, Value::Turn(x), Value::Turn(y)) => Value::Turn(x.slerp(y, k)),
            (_, x, y) => {
                if k >= 1.0 {
                    y
                } else {
                    x
                }
            }
        }
    }
    fn name(&self) -> &'static str {
        match self {
            Self::Bool => "true or false",
            Self::Whole(..) | Self::Step(..) | Self::Number | Self::Angle => "a number",
            Self::Word(_) | Self::Text(_) => "a text",
            Self::Direction | Self::Grid(_) | Self::Vector => "a vector",
            Self::Thing => "a shared entity",
            Self::Player => "a player",
            Self::Turn => "a rotation",
        }
    }
}
impl Value {
    fn name(&self) -> &'static str {
        match self {
            Self::None => "nil",
            Self::Bool(_) => "a boolean",
            Self::Number(_) => "a number",
            Self::Text(_) => "a text",
            Self::Vector(_) => "a vector",
            Self::Turn(_) => "a rotation",
            Self::Thing(_) => "an entity",
            Self::Player(_) => "a player",
        }
    }
}
/// Richtung auf ein Oktaeder und dessen Fläche auf ein Quadrat geklappt, je 12 Bits
fn octa(v: Vec3) -> i32 {
    let v = v.normalize_or(Vec3::NEG_Z);
    let s = v.x.abs() + v.y.abs() + v.z.abs();
    let (mut x, mut y) = (v.x / s, v.y / s);
    if v.z < 0.0 {
        (x, y) = ((1.0 - y.abs()) * 1f32.copysign(x), (1.0 - x.abs()) * 1f32.copysign(y));
    }
    let q = |a: f32| ((a * 0.5 + 0.5) * 4095.0).round() as i32;
    q(x) | q(y) << 12
}
fn unocta(c: i32) -> Vec3 {
    let f = |a: i32| (a & 4095) as f32 / 4095.0 * 2.0 - 1.0;
    let (x, y) = (f(c), f(c >> 12));
    let z = 1.0 - x.abs() - y.abs();
    let t = (-z).max(0.0);
    Vec3::new(x - t.copysign(x), y - t.copysign(y), z).normalize_or(Vec3::NEG_Z)
}
