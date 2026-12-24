//! Ampeln: an jedem Arm einer Kreuzung ein Mast und drei Lampen, von denen eine leuchtet.
use super::{Streets, pose::facing};
use crate::{
    scene::{ColliderDesc, EntityDesc},
    world::World,
};
use anyhow::{Context, Result};
use glam::{EulerRot, Vec3};
use skald_drive::street::{Light, Net, Rule, TrafficDesc};

#[derive(Clone, Debug)]
pub(super) struct Lamp {
    node: usize,
    arm: usize,
    /// Rot, Gelb, Grün
    things: [u32; 3],
    shows: Option<Light>,
}
/// Halbe Dicke und Höhe des Masts, m
const POST: (f32, f32) = (0.1, 1.6);

/// Sie gehören zur Szene, nicht zum Spiel: Alle haben dieselben Nummern dafür
pub(super) fn plant(w: &mut World, net: &Net, d: &TrafficDesc) -> Result<Vec<Lamp>> {
    let l = &d.lamps;
    let mut out = vec![];
    if [&l.post, &l.red, &l.yellow, &l.green].iter().all(|m| m.is_empty()) {
        return Ok(out);
    }
    for (node, n) in net.nodes.iter().enumerate().filter(|(_, n)| n.rule == Rule::Lights) {
        for (arm, a) in n.arms.iter().enumerate().filter(|(_, a)| !a.into.is_empty()) {
            let ground = w.ground(a.stop.x, a.stop.z);
            let y = if (ground - a.stop.y).abs() < 1.5 { ground } else { a.stop.y };
            // Ihre Lampen schauen dorthin, woher die Autos kommen
            let look = Vec3::new(-a.look.x, 0.0, -a.look.z);
            let turn = facing(look, Vec3::Y).to_euler(EulerRot::YXZ).0.to_degrees();
            let mut put = |model: &str, solid: bool| -> Result<u32> {
                if model.is_empty() {
                    return Ok(0);
                }
                let collider = solid.then(|| ColliderDesc {
                    shape: "box".into(),
                    size: vec![POST.0, POST.1, POST.0],
                    offset: Vec3::Y * POST.1,
                    ..Default::default()
                });
                let pos = Vec3::new(a.stop.x, y, a.stop.z);
                let d = EntityDesc { model: model.into(), pos, rot: [turn, 0.0, 0.0], collider, ..Default::default() };
                w.spawn(&d).context("traffic.lamps")
            };
            put(&l.post, true)?;
            let things = [put(&l.red, false)?, put(&l.yellow, false)?, put(&l.green, false)?];
            out.push(Lamp { node, arm, things, shows: None });
        }
    }
    Ok(out)
}
impl Streets {
    pub(super) fn light(&mut self, w: &mut World) {
        let (net, now) = (&self.flow.net, self.flow.now);
        for l in &mut self.lamps {
            let shows = net.nodes[l.node].light(l.node, l.arm, now);
            if l.shows == Some(shows) {
                continue;
            }
            l.shows = Some(shows);
            for (thing, color) in l.things.into_iter().zip([Light::Red, Light::Yellow, Light::Green]) {
                if let Some(e) = w.get_mut(thing) {
                    e.glow = if color == shows { 1.0 } else { 0.0 };
                }
            }
        }
    }
}
