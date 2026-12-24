//! Ein Stück Stadt oder Fabrik zum Mitnehmen: Straßen, Zonen, Häuser und Teile um eine Mitte, mit denselben Angaben
//! wie `[[start.…]]`.
//! Es besteht nur aus Namen und Orten, darum passt es in Spielstände, auf die Leitung und in jede andere Stadt.
use super::{plan::corners, travel::ahead, undo::inside, *};
use crate::{
    desc::{StartBuilding, StartPart, StartRoad, StartZone},
    roads::Curve,
    table::HEADING,
};
use anyhow::ensure;
use serde::{Deserialize, Serialize};

/// So viele Häuser, Straßen und Zonen zusammen fasst eines höchstens
const MOST: usize = 1000;
/// So viele Teile einer Fabrik. Ein Meter Band ist schon eines
const PARTS: usize = 8000;
/// So viele Punkte hat eine Straße oder Fläche höchstens
const POINTS: usize = 256;
/// Kürzere Reste einer Straße am Rand bleiben weg, Meter
const SHORT: f32 = 6.0;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Piece {
    pub roads: Vec<StartRoad>,
    pub zones: Vec<StartZone>,
    pub buildings: Vec<StartBuilding>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<StartPart>,
}
impl Piece {
    pub fn len(&self) -> usize {
        self.roads.len() + self.zones.len() + self.buildings.len() + self.parts.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Sind alle Zahlen darin Zahlen?
    pub fn is_real(&self) -> bool {
        let lines = self.roads.iter().map(|r| &r.points).chain(self.zones.iter().map(|z| &z.area));
        let one = |b: &StartBuilding| Vec2::from(b.pos).is_finite() && b.yaw.unwrap_or(0.0).is_finite();
        let part = |p: &StartPart| Vec2::from(p.pos).is_finite() && p.yaw.is_finite();
        let all = self.buildings.iter().all(one) && self.parts.iter().all(part);
        all && lines.flatten().flatten().all(|v| v.is_finite())
    }
    /// Skripte und Gäste schicken, was sie wollen
    pub fn check(&self) -> Result<()> {
        ensure!(self.is_real(), "this is no place: something was divided by zero");
        let parts = self.parts.len();
        ensure!(parts <= PARTS, "too much at once: a copy takes at most {PARTS} parts");
        ensure!(
            self.len() - parts <= MOST,
            "too much at once: a copy takes at most {MOST} buildings, streets and zones"
        );
        let roads = self.roads.iter().all(|r| (2..=POINTS).contains(&r.points.len()));
        let zones = self.zones.iter().all(|z| (3..=POINTS).contains(&z.area.len()));
        ensure!(roads && zones, "a street takes 2 to {POINTS} points, an area at least 3");
        Ok(())
    }
    /// Dasselbe Stück, jeder Ort durch `f` geschickt
    pub(crate) fn map(&self, f: impl Fn(Vec2) -> Vec2) -> Self {
        let mut p = self.clone();
        let to = |p: &mut [f32; 2]| *p = f(Vec2::from(*p)).into();
        p.roads.iter_mut().flat_map(|r| &mut r.points).for_each(to);
        p.zones.iter_mut().flat_map(|z| &mut z.area).for_each(to);
        p.buildings.iter_mut().for_each(|b| to(&mut b.pos));
        p.parts.iter_mut().for_each(|b| to(&mut b.pos));
        p
    }
    /// Um seine Mitte gedreht und mit ihr nach `at` gelegt
    pub(crate) fn turned(&self, at: Vec2, yaw: f32) -> Self {
        let f = ahead(yaw);
        let right = Vec2::new(-f.y, f.x);
        let mut p = self.map(|p| at + right * p.x - f * p.y);
        p.buildings.iter_mut().for_each(|b| b.yaw = Some((b.yaw.unwrap_or(0.0) + yaw).rem_euclid(360.0)));
        p.parts.iter_mut().for_each(|b| b.yaw = (b.yaw + yaw).rem_euclid(360.0));
        p
    }
    /// In Stücken von etwa so vielen Bytes Text, Straßen zuerst: Häuser brauchen sie
    pub(crate) fn parts(&self, most: usize) -> Vec<Self> {
        let (mut out, mut size) = (vec![Self::default()], 0);
        let mut add = |bytes: usize, put: &dyn Fn(&mut Self)| {
            if size > 0 && size + bytes > most {
                out.push(Self::default());
                size = 0;
            }
            size += bytes;
            out.last_mut().into_iter().for_each(put);
        };
        for r in &self.roads {
            add(40 + r.kind.len() + r.points.len() * 28, &|p| p.roads.push(r.clone()));
        }
        for z in &self.zones {
            add(40 + z.kind.len() + z.area.len() * 28, &|p| p.zones.push(z.clone()));
        }
        for b in &self.buildings {
            add(80 + b.kind.len(), &|p| p.buildings.push(b.clone()));
        }
        for b in &self.parts {
            let bytes = 60 + b.kind.len() + b.recipe.len() + b.only.len();
            add(bytes, &|p| p.parts.push(b.clone()));
        }
        out
    }
    /// Noch eines dazu, mit derselben Mitte. `false`: Das würde zu viel
    pub(crate) fn join(&mut self, o: &Self) -> bool {
        let parts = self.parts.len() + o.parts.len();
        let fits = parts <= PARTS && self.len() + o.len() - parts <= MOST;
        if fits {
            self.roads.extend_from_slice(&o.roads);
            self.zones.extend_from_slice(&o.zones);
            self.buildings.extend_from_slice(&o.buildings);
            self.parts.extend_from_slice(&o.parts);
        }
        fits
    }
}
impl Town {
    /// Alles, was in dieser Fläche steht. Eine Straße, die hinausführt, endet am Rand
    pub fn copy(&self, s: &Stage, area: &[Vec2]) -> Piece {
        let mut out = Piece::default();
        if area.len() < 3 {
            return out;
        }
        let all = || area.iter().copied();
        let (lo, hi) = (all().fold(Vec2::MAX, Vec2::min), all().fold(Vec2::MIN, Vec2::max));
        let mid = ((lo + hi) * 0.5).round();
        // Zentimeter reichen, und so bleibt der Text kurz
        let to = |p: Vec2| (((p - mid) * 100.0).round() / 100.0).to_array();
        for (_, g) in self.roads.live() {
            for part in within(&g.curve, area) {
                let points = corners(&part).into_iter().map(to).collect();
                out.roads.push(StartRoad { kind: self.roads.names[g.kind as usize].clone(), points });
            }
        }
        let there = |c: usize| {
            let p = s.ground.mid(c);
            p.cmpge(lo).all() && p.cmple(hi).all() && inside(area, p)
        };
        let zones = self.zones.iter().enumerate().map(|(c, z)| if *z != 0 && there(c) { *z } else { 0 }).collect();
        for (k, a, b) in self.fields(s, zones) {
            let area = [a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)].map(to).to_vec();
            out.zones.push(StartZone { kind: self.list.zones[k].0.clone(), area });
        }
        let h = &s.tables[HOUSES];
        for r in h.each() {
            let at = self.at(s, HOUSES, r);
            if inside(area, at) {
                let yaw = Some((h.f(HEADING)[r] * 100.0).round() / 100.0);
                out.buildings.push(StartBuilding { kind: self.works(s, r).name.clone(), pos: to(at), yaw });
            }
        }
        out
    }
}
/// Die Teile einer Straße in dieser Fläche
fn within(c: &Curve, area: &[Vec2]) -> Vec<Curve> {
    let there: Vec<bool> = c.pts.iter().map(|p| inside(area, (*p).into())).collect();
    let (mut at, mut out) = (0, vec![]);
    for run in there.chunk_by(|a, b| a == b) {
        let end = at + run.len() - 1;
        if run[0] && (end - at) as f32 * c.step >= SHORT {
            out.push(c.part(at as f32 * c.step, end as f32 * c.step));
        }
        at = end + 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn house(x: f32, z: f32) -> StartBuilding {
        StartBuilding { kind: "hut".into(), pos: [x, z], yaw: Some(90.0) }
    }
    #[test]
    fn a_piece_turns_and_travels_in_parts() {
        let road = StartRoad { kind: "lane".into(), points: vec![[0.0, 0.0], [10.0, 0.0]] };
        let buildings = (0..40).map(|k| house(k as f32, 2.0)).collect();
        let p = Piece { roads: vec![road], buildings, ..Piece::default() };
        assert_eq!(p.turned(Vec2::ZERO, 0.0), p);
        // Ein Haus, das nach vorn schaut, schaut danach dorthin, wohin sich auch sein Ort gedreht hat
        let (t, f) = (p.turned(Vec2::new(5.0, 5.0), 90.0), ahead(90.0));
        let front = ahead(0.0) * 3.0;
        let one = Piece { buildings: vec![house(front.x, front.y)], ..Piece::default() }.turned(Vec2::ZERO, 90.0);
        assert!(Vec2::from(one.buildings[0].pos).distance(f * 3.0) < 1e-4);
        assert_eq!((t.buildings[0].yaw, t.len()), (Some(180.0), 41));
        let mut all = p.parts(500).into_iter();
        let mut first = all.next().unwrap();
        assert!(first.roads.len() == 1 && first.buildings.len() < 40);
        assert!(all.all(|o| first.join(&o)) && first == p);
        let text = serde_json::to_vec(&p).unwrap().len();
        assert!(p.parts(text).len() <= 3, "the guess is far off");
        assert!(Piece { buildings: vec![house(f32::NAN, 0.0)], ..Piece::default() }.check().is_err());
        assert!(Piece { buildings: vec![house(0.0, 0.0); MOST + 1], ..Piece::default() }.check().is_err());
    }
    #[test]
    fn a_street_ends_at_the_edge() {
        let c = Curve::along(&[Vec2::new(-50.0, 0.0), Vec2::new(50.0, 0.0)]);
        let area = [Vec2::new(-20.0, -9.0), Vec2::new(30.0, -9.0), Vec2::new(30.0, 9.0), Vec2::new(-20.0, 9.0)];
        let p = within(&c, &area);
        assert!(p.len() == 1 && (p[0].len() - 50.0).abs() < 4.1, "{}", p[0].len());
        assert!(within(&c, &area.map(|p| p + Vec2::Y * 30.0)).is_empty());
    }
}
