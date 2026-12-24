//! Seile, Ketten und Hängebrücken: eine Reihe von Gliedern, jedes ein eigenes Ding, mit Gelenken dazwischen.
use crate::{
    phys::End,
    scene::{ChainDesc, ColliderDesc, EntityDesc, JointDesc, Scale},
    world::World,
};
use anyhow::{Context, Result, ensure};
use glam::{EulerRot, Quat, Vec3};

/// So viele Glieder hat ein Seil höchstens
const MOST: usize = 400;

impl World {
    /// Glieder und Gelenke anlegen. Gibt die Glieder vom Anfang zum Ende zurück.
    pub fn rope(&mut self, d: &ChainDesc) -> Result<Vec<u32>> {
        d.check()?;
        let (a, b) = (self.end(&d.a)?, self.end(&d.b)?);
        let gone = "the entity no longer exists";
        let (pa, pb) = (self.end_at(a).context(gone)?, self.end_at(b).context(gone)?);
        let (p0, p1) = (pa.0 + pa.1 * d.from, pb.0 + pb.1 * d.to);
        let way = p0.distance(p1);
        ensure!(way > d.link, "it is shorter than one link");
        let n = ((way * d.slack / d.link).round() as usize).max(1);
        ensure!(n <= MOST, "it would have {n} links, at most {MOST} are possible. Make 'link' longer");
        let points = sag(p0, p1, way * d.slack, n);
        let mut links = vec![];
        for (i, w) in points.windows(2).enumerate() {
            links.push(self.link(d, w[0], w[1], i)?);
        }
        let half = Vec3::X * points[0].distance(points[1]) * 0.5;
        let sides: &[f32] = if d.pair > 0.0 { &[-0.5, 0.5] } else { &[0.0] };
        let end = |k: usize| format!("#{}", links[k]);
        let mut joints = vec![];
        for (i, s) in (0..=links.len()).flat_map(|i| sides.iter().map(move |s| (i, *s))) {
            let z = Vec3::Z * d.pair * s;
            let (a, b, at) = match i {
                0 => (end(0), d.a.clone(), z - half),
                i if i < links.len() => (end(i), end(i - 1), z - half),
                _ if d.loose => continue,
                _ => (end(i - 1), d.b.clone(), z + half),
            };
            let (friction, strength, name) = (d.damping * d.mass * 0.02, d.strength, d.name.clone());
            let ball = JointDesc { kind: "ball".into(), a, b, at, friction, strength, name, ..Default::default() };
            joints.push(self.join(&ball)?);
        }
        // Lange Ketten dehnen sich unter Last. Ein Seil vom Anfang zum Ende hält dagegen
        let mut whole = 0;
        if !d.loose && b != End::default() && a != b {
            whole = self.join(&JointDesc {
                kind: "rope".into(),
                a: d.b.clone(),
                b: d.a.clone(),
                at: d.to,
                to: Some(d.from),
                length: Some(way * d.slack * 1.01),
                contacts: true,
                name: d.name.clone(),
                strength: d.strength * 1.5,
                ..Default::default()
            })?;
        }
        self.phys.tie_rope(&joints, whole);
        Ok(links)
    }
    fn link(&mut self, d: &ChainDesc, p: Vec3, q: Vec3, i: usize) -> Result<u32> {
        let dir = q - p;
        let long = dir.length();
        let flat = Vec3::new(dir.x, 0.0, dir.z).length();
        // Bretter bleiben waagrecht zur Seite, Kettenglieder drehen sich abwechselnd
        let turn = if flat > 0.02 * long {
            Quat::from_rotation_y((-dir.z).atan2(dir.x)) * Quat::from_rotation_z(dir.y.atan2(flat))
        } else {
            Quat::from_rotation_arc(Vec3::X, dir / long)
        };
        let turn = turn * Quat::from_rotation_x((d.twist * (i % 2) as f32).to_radians());
        let (y, x, z) = turn.to_euler(EulerRot::YXZ);
        let thin = d.radius * 0.8;
        let half = d.plank.unwrap_or(Vec3::new((long * 0.5 - d.radius * 0.3).max(d.radius), thin, thin));
        self.spawn(&EntityDesc {
            origin: d.origin.clone(),
            model: d.model.clone(),
            pos: p + dir * 0.5,
            rot: [y, x, z].map(f32::to_degrees),
            scale: Scale::One(d.scale),
            collider: Some(ColliderDesc {
                shape: "box".into(),
                size: (half / d.scale).to_array().into(),
                material: d.material.clone(),
                carries: d.plank.is_some(),
                ..Default::default()
            }),
            mass: d.mass,
            tags: if d.name.is_empty() { vec![] } else { vec![d.name.clone()] },
            ..Default::default()
        })
    }
}
/// Durchhängende Linie der Länge `len` mit `n` gleich langen Stücken
fn sag(a: Vec3, b: Vec3, len: f32, n: usize) -> Vec<Vec3> {
    let arc = |h: f32| {
        // Parabel mit Durchhang h
        let at = |t: f32| a.lerp(b, t) - Vec3::Y * (4.0 * h * t * (1.0 - t));
        let fine: Vec<Vec3> = (0..=256).map(|k| at(k as f32 / 256.0)).collect();
        let l: f32 = fine.windows(2).map(|w| w[0].distance(w[1])).sum();
        (fine, l)
    };
    let (mut lo, mut hi) = (0.0, len);
    for _ in 0..30 {
        let m = (lo + hi) * 0.5;
        if arc(m).1 < len { lo = m } else { hi = m }
    }
    let (fine, l) = arc(lo);
    let (mut out, mut gone, mut k) = (vec![a], 0.0, 0);
    for i in 1..n {
        let want = l * i as f32 / n as f32;
        while k + 2 < fine.len() && gone + fine[k].distance(fine[k + 1]) < want {
            gone += fine[k].distance(fine[k + 1]);
            k += 1;
        }
        let d = fine[k].distance(fine[k + 1]).max(1e-6);
        out.push(fine[k].lerp(fine[k + 1], (want - gone) / d));
    }
    out.push(b);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_slack_rope_has_even_links_and_hangs_down() {
        let p = sag(Vec3::ZERO, Vec3::X * 10.0, 11.0, 40);
        let l: Vec<f32> = p.windows(2).map(|w| w[0].distance(w[1])).collect();
        assert!(l.iter().all(|x| (x - 0.275).abs() < 0.01), "{l:?}");
        assert!(p[20].y < -1.5 && p[0] == Vec3::ZERO && p[40] == Vec3::X * 10.0);
    }
}
