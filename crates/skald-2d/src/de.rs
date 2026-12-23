//! Zahlen, wie man sie in 2D schreibt: Orte mit zwei Werten, Drehungen mit einem. Mit drei Werten geht es weiter wie
//! in 3D, deshalb benutzen die gemeinsamen Beschreibungen in `skald-scene` dieselben Funktionen.
use glam::Vec3;
use serde::{
    Deserialize, Deserializer,
    de::{Error, SeqAccess, Visitor},
};
use std::fmt;

struct Few {
    /// So viele Werte dürfen es mindestens sein
    least: usize,
    /// Eine Zahl allein bedeutet diesen Platz
    single: Option<usize>,
}
impl<'de> Visitor<'de> for Few {
    type Value = [f32; 3];
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.single {
            Some(_) => write!(f, "one number (2D) or [{} to 3 numbers]", self.least),
            None => write!(f, "[x, y] or [x, y, z]"),
        }
    }
    fn visit_f64<E: Error>(self, v: f64) -> Result<[f32; 3], E> {
        let mut a = [0.0; 3];
        match self.single {
            Some(i) => a[i] = v as f32,
            None => return Err(E::invalid_type(serde::de::Unexpected::Float(v), &self)),
        }
        Ok(a)
    }
    fn visit_i64<E: Error>(self, v: i64) -> Result<[f32; 3], E> {
        self.visit_f64(v as f64)
    }
    fn visit_u64<E: Error>(self, v: u64) -> Result<[f32; 3], E> {
        self.visit_f64(v as f64)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut s: A) -> Result<[f32; 3], A::Error> {
        let (mut a, mut n) = ([0.0f32; 3], 0);
        while let Some(v) = s.next_element::<f32>()? {
            if n == 3 {
                return Err(A::Error::invalid_length(4, &self));
            }
            a[n] = v;
            n += 1;
        }
        if n < self.least { Err(A::Error::invalid_length(n, &self)) } else { Ok(a) }
    }
}
/// `[x, y]` oder `[x, y, z]`
pub fn point<'de, D: Deserializer<'de>>(d: D) -> Result<Vec3, D::Error> {
    d.deserialize_any(Few { least: 2, single: None }).map(Vec3::from)
}
/// Drei Winkel, oder ein einziger: gegen den Uhrzeiger in der Bildebene
pub fn turn<'de, D: Deserializer<'de>>(d: D) -> Result<[f32; 3], D::Error> {
    d.deserialize_any(Few { least: 3, single: Some(2) })
}

/// Eine Farbe aus drei Zahlen oder vier. Ohne die vierte wirkt sie ganz
pub fn color<'de, D: Deserializer<'de>>(d: D) -> Result<[f32; 4], D::Error> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum C {
        Four([f32; 4]),
        Three([f32; 3]),
    }
    Ok(match C::deserialize(d).map_err(|_| D::Error::custom("a colour is [red, green, blue] or four numbers"))? {
        C::Four(c) => c,
        C::Three([r, g, b]) => [r, g, b, 1.0],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Deserialize, Debug)]
    struct T {
        #[serde(default, deserialize_with = "point")]
        pos: Vec3,
        #[serde(default, deserialize_with = "turn")]
        rot: [f32; 3],
    }
    #[test]
    fn two_or_three_numbers() {
        let t: T = toml::from_str("pos = [1, 2.5]\nrot = 90").unwrap();
        assert_eq!((t.pos, t.rot), (Vec3::new(1.0, 2.5, 0.0), [0.0, 0.0, 90.0]));
        let t: T = toml::from_str("pos = [1, 2, 3]\nrot = [10, 0, 5]").unwrap();
        assert_eq!((t.pos.z, t.rot[0]), (3.0, 10.0));
        for bad in ["pos = [1]", "pos = [1, 2, 3, 4]", "pos = 3", "rot = [1, 2]"] {
            assert!(toml::from_str::<T>(bad).is_err(), "{bad}");
        }
    }
}
