//! `world:shoot`: ein Schuss durch Wände und Körper, mit getroffener Stelle, Oberfläche und Restkraft.
use super::{CHAR, Char, Entity, World};
use crate::{
    phys::{Bore, hit_ground, ray_capsule},
    tally,
};
use glam::Vec3;
use skald_render::{GlassDesc, MaterialDesc};
use std::collections::BTreeSet;

/// Was ein Schuss darf
#[derive(Clone, Debug)]
pub struct Shot {
    pub from: Vec3,
    /// Länge 1
    pub dir: Vec3,
    pub range: f32,
    /// Diese Dinge trifft er nie
    pub skip: Vec<u32>,
    /// Halbe Dicke gegen Figuren
    pub width: f32,
    /// So viele Meter Holz durchschlägt er
    pub pierce: f32,
    /// Durch so viele Figuren
    pub bodies: u32,
}
#[derive(Clone, Debug)]
pub struct Struck {
    pub entity: u32,
    pub pos: Vec3,
    pub normal: Vec3,
    pub dist: f32,
    pub surface: String,
    /// Nur bei Figuren: head, body, arm, leg oder ein eigener Name
    pub zone: Option<String>,
    /// Anteil der Kraft, die hier ankommt
    pub left: f32,
    /// Wo er wieder herauskommt
    pub out: Option<Vec3>,
    pub depth: f32,
}
/// Mehr Dinge hintereinander durchschlägt nichts
const MOST: usize = 8;
/// So viel Kraft bleibt hinter einer Figur
const BEHIND: f32 = 0.7;

/// Ein Meter davon hält so viel ab wie so viele Meter Holz
fn hardness(surface: &str, strike: &str) -> f32 {
    match surface {
        "cloth" | "snow" | "leaves" => 0.3,
        "wood" => 1.0,
        "earth" | "sand" | "gravel" | "grass" => 2.0,
        "plaster" => 1.2,
        "water" => 1.5,
        "glass" => 1.5,
        "stone" | "brick" => 6.0,
        "metal" => 12.0,
        _ => match strike {
            "metal" => 12.0,
            "stone" => 6.0,
            "glass" => 1.5,
            _ => 1.0,
        },
    }
}
/// Welche Stelle ein Knochen ist
fn zone_of(bone: &str) -> &'static str {
    let b = bone.to_ascii_lowercase();
    let any = |w: &[&str]| w.iter().any(|w| b.contains(w));
    match () {
        _ if any(&["head", "neck", "jaw", "skull", "kopf"]) => "head",
        _ if any(&["thigh", "calf", "shin", "leg", "foot", "knee", "toe", "bein"]) => "leg",
        _ if any(&["arm", "hand", "elbow", "wrist", "clav", "shoulder", "finger"]) => "arm",
        _ => "body",
    }
}
impl Char {
    /// Erste getroffene Stelle auf dem Weg: Strecke und Nummer
    fn struck(&self, s: &Shot, scale: f32, limit: f32) -> Option<(f32, usize)> {
        let at = |i: usize| self.anim.global[i].1;
        let spots = self.hurt.iter().enumerate();
        let hits = spots
            .filter_map(|(k, (a, b, r))| Some((ray_capsule(s.from, s.dir, (at(*a), at(*b)), r * scale + s.width)?, k)));
        hits.filter(|h| h.0 <= limit).min_by(|a, b| a.0.total_cmp(&b.0))
    }
    fn zone(&self, spot: usize) -> String {
        let d = &self.desc.hurt[spot];
        if d.3.is_empty() { zone_of(&d.1).into() } else { d.3.clone() }
    }
}

/// Sieht man durch dieses Glas noch, wer dahinter steht?
fn clear(g: &GlassDesc) -> bool {
    g.rough < 0.25 && g.haze < 0.4
}
/// Namen der Materialien, durch die man sieht
pub(super) fn clear_ones(mats: &[(String, MaterialDesc)]) -> BTreeSet<String> {
    mats.iter().filter(|m| m.1.glass.as_ref().is_some_and(clear)).map(|m| m.0.clone()).collect()
}

impl World {
    /// Ist dieses Ding eine klare Scheibe? Nur, wenn alles daran aus klarem Glas ist
    pub(crate) fn is_clear(&self, id: u32) -> bool {
        let Some(e) = self.get(id).filter(|_| !self.clear_materials.is_empty()) else { return false };
        let all = self.materials_of(&e.model);
        let glass = |m: &String| self.clear_materials.contains(e.paint.as_ref().and_then(|p| p.get(m)).unwrap_or(m));
        !all.is_empty() && all.iter().all(glass)
    }
    /// Alles, was ein Schuss der Reihe nach trifft
    pub fn shoot(&self, s: &Shot) -> Vec<Struck> {
        let mut out: Vec<Struck> = vec![];
        // `range` kommt aus dem Skript: ohne Länge trifft er nichts
        if s.range.is_nan() || s.range < 0.0 {
            return out;
        }
        let (mut force, mut at) = (s.pierce.max(0.0), 0.0);
        let mut left = 1.0;
        let ground = self.height.as_deref().and_then(|h| hit_ground(s.from, s.dir.normalize_or_zero(), s.range, h));
        let limit = ground.as_ref().map_or(s.range, |g| g.dist);
        let mut bodies = self.bodies_on(s, limit).into_iter().peekable();
        let mut through = 0;
        for _ in 0..MOST {
            let wall = self.phys.bore(s.from, s.dir, at, limit, &s.skip);
            let near = wall.map_or(limit, |w| w.dist);
            while let Some((d, id, spot)) = bodies.next_if(|b| b.0 <= near) {
                if d < at {
                    continue;
                }
                out.push(self.flesh(s, d, id, spot, left));
                through += 1;
                if through >= s.bodies.max(1) {
                    return out;
                }
                left *= BEHIND;
            }
            let Some(w) = wall else { break };
            let (hit, cost) = self.wall(s, &w, left);
            let passes = cost < force;
            out.push(hit);
            if !passes {
                let l = out.last_mut().unwrap();
                (l.out, l.depth) = (None, l.depth * (force / cost.max(1e-4)).min(1.0));
                return out;
            }
            left *= (force - cost) / force;
            force -= cost;
            at = w.end + 1e-3;
        }
        if let Some(g) = ground.filter(|_| out.len() < MOST) {
            out.push(Struck {
                entity: 0,
                pos: g.pos,
                normal: g.normal,
                dist: g.dist,
                surface: self.soil_at(g.pos),
                zone: None,
                left,
                out: None,
                depth: 0.0,
            });
        }
        out
    }
    /// Figuren auf dem Weg, die nächsten zuerst
    fn bodies_on(&self, s: &Shot, limit: f32) -> Vec<(f32, u32, usize)> {
        let near = |e: &Entity, c: &Char| {
            let (h, k) = (c.desc.height * e.scale.y, 0.9);
            let m = e.pos + Vec3::Y * h * 0.5 - s.from;
            let t = m.dot(s.dir).clamp(0.0, limit);
            // Lange Leiber liegen nicht um ihren Ursprung
            c.anim.rig.free.is_some() || m.distance_squared(s.dir * t) < (h * k + s.width + 0.4).powi(2)
        };
        let mut v: Vec<_> = self
            .entities
            .of(CHAR)
            .inspect(|_| tally::add("figure in the way of a shot", 1))
            .filter(|e| e.visible && !s.skip.contains(&e.id))
            .filter_map(|e| {
                let c = e.char.as_ref().filter(|c| c.hurtable && !c.anim.is_fresh() && near(e, c))?;
                c.struck(s, e.scale.x, limit).map(|(d, k)| (d, e.id, k))
            })
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        v
    }
    fn flesh(&self, s: &Shot, d: f32, id: u32, spot: usize, left: f32) -> Struck {
        let c = self.get(id).and_then(|e| e.char.as_ref()).unwrap();
        let (a, b, _) = c.hurt[spot];
        let (p, a, b) = (s.from + s.dir * d, c.anim.global[a].1, c.anim.global[b].1);
        let k = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
        Struck {
            entity: id,
            pos: p,
            normal: (p - a.lerp(b, k)).normalize_or(-s.dir),
            dist: d,
            surface: "flesh".into(),
            zone: Some(c.zone(spot)),
            left,
            out: None,
            depth: 0.0,
        }
    }
    /// Treffer auf Festem und was es kostet, hindurchzukommen
    fn wall(&self, s: &Shot, w: &Bore, left: f32) -> (Struck, f32) {
        let known = &self.book.surfaces;
        let is = self.get(w.entity).and_then(|e| self.surface_of(known, e)).map(|i| known.get(i));
        let name = is.map_or_else(|| self.scene.sound.walls.clone(), |k| k.name.clone());
        let depth = w.end - w.dist;
        let cost = depth * hardness(&name, is.map_or("", |k| &k.strike));
        let hit = Struck {
            entity: w.entity,
            pos: s.from + s.dir * w.dist,
            normal: w.normal,
            dist: w.dist,
            surface: name,
            zone: None,
            left,
            out: Some(s.from + s.dir * w.end),
            depth,
        };
        (hit, cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc};
    #[test]
    fn bones_have_zones() {
        for (b, z) in [("head", "head"), ("forearm_l", "arm"), ("shin_r", "leg"), ("chest", "body"), ("tail_3", "body")]
        {
            assert_eq!(zone_of(b), z);
        }
    }
    #[test]
    fn only_glass_one_can_look_through_is_clear() {
        let of =
            |name: &str, glass: Option<GlassDesc>| (name.to_string(), MaterialDesc { glass, ..Default::default() });
        let pane = GlassDesc { rough: 0.0, haze: 0.0, ..Default::default() };
        let milk = GlassDesc { rough: 0.6, ..pane.clone() };
        let all = clear_ones(&[of("wall", None), of("pane", Some(pane)), of("milk", Some(milk))]);
        assert_eq!(all, BTreeSet::from(["pane".to_string()]));
    }
    #[test]
    fn a_shot_looks_only_at_figures() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        (0..500).for_each(|_| _ = w.add("", ""));
        let s = Shot { from: Vec3::Y, dir: Vec3::X, range: 50.0, skip: vec![], width: 0.0, pierce: 0.0, bodies: 1 };
        let looks = tally::count("figure in the way of a shot", || assert!(w.shoot(&s).is_empty()));
        assert_eq!((w.entities.len(), looks), (500, 0));
    }
    #[test]
    fn metal_stops_more_than_wood() {
        assert!(hardness("metal", "") > 5.0 * hardness("wood", ""));
        assert_eq!(hardness("bunker", "stone"), hardness("stone", ""));
    }
}
