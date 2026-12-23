//! Der Weg am Boden: wo die Figur steht und wohin sie schaut. Geglättet, damit nur die Hüfte schwankt, nicht der Weg.
use super::fit::Placed;
use glam::{Quat, Vec3};
use serde::Deserialize;
use skald_asset::motion::{Human as H, Spot};
use std::f32::consts::{PI, TAU};

/// Woher die Blickrichtung kommt
#[derive(Clone, Copy, Deserialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Face {
    /// Hüfte und Schultern, geglättet
    #[default]
    Body,
    /// Gerade von der ersten zur letzten Richtung, für Rollen und Stürze
    Line,
    /// Bleibt, wie sie am Anfang war
    First,
    /// Ist von Anfang an, wie sie am Ende ist, zum Aufstehen
    Last,
    /// Immer +z der Datei, wie glTF es vorsieht, für Spielanimationen mit eigenem Ursprung
    File,
}
pub fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
fn yaw(q: Quat) -> f32 {
    let v = q * Vec3::NEG_Z;
    (-v.x).atan2(-v.z)
}
/// Gewichtetes Mittel über die Nachbarn, `s` in Bildern. An den Enden zählt nur, was da ist
fn smooth(v: &[Vec3], s: f32) -> Vec<Vec3> {
    let r = (s * 3.0).ceil() as isize;
    let n = v.len() as isize;
    let g = |k: isize| (-0.5 * (k as f32 / s.max(1e-3)).powi(2)).exp();
    (0..n)
        .map(|i| {
            // Über die Enden hinaus geht es gerade weiter, sonst zöge die Mitte den Weg zurück
            let at = |j: isize| match j {
                j if j < 0 => v[0] * 2.0 - v[(-j).min(n - 1) as usize],
                j if j >= n => v[n as usize - 1] * 2.0 - v[(2 * n - 2 - j).max(0) as usize],
                j => v[j as usize],
            };
            let (mut sum, mut w) = (Vec3::ZERO, 0.0);
            (-r..=r).for_each(|k| (sum, w) = (sum + at(i + k) * g(k), w + g(k)));
            sum / w
        })
        .collect()
}
/// `soft`: Glättung in Sekunden
pub fn way(p: &[Placed], rate: f32, face: Face, still: bool, soft: f32) -> Vec<Spot> {
    let hips: Vec<Vec3> = p.iter().map(|p| p.root.with_y(0.0)).collect();
    let mut pos = smooth(&hips, soft * rate);
    if still {
        let mid = hips.iter().sum::<Vec3>() / hips.len() as f32;
        pos.fill(mid);
    }
    // Hüfte und Brust drehen sich beim Gehen gegeneinander, die Mitte bleibt ruhig
    let mut own: Vec<f32> = vec![];
    for p in p {
        let (a, b) = (yaw(p.rot[H::HIPS]), yaw(p.rot[H::CHEST]));
        let y = a + wrap(b - a) * 0.45;
        own.push(own.last().map_or(y, |l| l + wrap(y - l)));
    }
    let as_vec: Vec<Vec3> = own.iter().map(|y| Vec3::X * *y).collect();
    let mut turn: Vec<f32> = smooth(&as_vec, soft * 1.6 * rate).iter().map(|v| v.x).collect();
    let n = turn.len();
    match face {
        Face::Body if still => {
            let mid = turn.iter().sum::<f32>() / n as f32;
            turn.fill(mid);
        }
        Face::Body => {}
        Face::First | Face::Last => {
            let a = turn[if face == Face::First { 0 } else { n - 1 }];
            turn.fill(a);
        }
        Face::File => turn.fill(PI),
        Face::Line => {
            let (a, b) = (turn[0], turn[0] + wrap(turn[n - 1] - turn[0]));
            turn.iter_mut().enumerate().for_each(|(i, t)| *t = a + (b - a) * i as f32 / (n - 1) as f32);
        }
    }
    pos.into_iter().zip(turn).map(|(pos, yaw)| Spot { pos, yaw }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_straight_way_stays_straight() {
        let v: Vec<Vec3> = (0..40).map(|i| Vec3::X * i as f32).collect();
        let s = smooth(&v, 4.0);
        assert!(s.iter().zip(&v).all(|(a, b)| a.distance(*b) < 1e-3), "{s:?}");
    }
}
