//! Alle Wege zu einem Ort auf einmal. Lohnt sich, wenn viele dorthin wollen oder ein Geräusch sich ausbreitet.
use super::{
    Filter, Leg, Path, Scratch, Via,
    search::Order,
};
use crate::mesh::{Mesh, NONE, Ref, Spot};
use glam::Vec3;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Field {
    pub from: Spot,
    /// Vieleck → Kosten bis dorthin, Eintrittsort, voriges Vieleck, Übergang
    steps: BTreeMap<Ref, (f32, Vec3, Ref, Via)>,
    pub version: u32,
}
impl Mesh {
    /// Von `from` aus alles, was höchstens `far` entfernt ist
    pub fn field(&self, s: &mut Scratch, from: Spot, f: &Filter, far: f32) -> Field {
        let mut steps = BTreeMap::new();
        if self.get(from.poly).is_some() {
            // Rückwärts springt niemand hinauf, wo es nur hinunter geht
            self.search(s, from, f, &Order { goal: None, far, most: 20_000, narrow: false });
            let all = s.node.iter().filter(|n| n.poly != NONE && s.known(self, n.poly).is_some());
            steps.extend(all.map(|n| (n.poly, (n.cost, n.at, n.from, n.via))));
        }
        Field { from, steps, version: self.version }
    }
}
impl Field {
    /// Entfernung auf dem Weg, `None` = zu weit oder nicht erreichbar
    pub fn distance(&self, s: Spot) -> Option<f32> {
        let (c, at, ..) = self.steps.get(&s.poly)?;
        Some(c + at.distance(s.at))
    }
    pub fn polys(&self) -> impl Iterator<Item = Ref> {
        self.steps.keys().copied()
    }
    /// Von `at` aus gesehen: durch welche Öffnung kommt man von dort? Für die Richtung, aus der ein Geräusch dringt.
    pub fn door(&self, s: Spot, m: &Mesh) -> Vec3 {
        let p = self.path(s);
        m.corners(&p, 0, s.at, 1, false).first().map_or(self.from.at, |c| c.at)
    }
    /// Weg von hier zum Ursprung des Felds
    pub fn path(&self, s: Spot) -> Path {
        let mut legs = vec![Leg { poly: s.poly, via: Via::Start }];
        let mut r = s.poly;
        while let Some((_, _, back, via)) = self.steps.get(&r).filter(|e| e.2 != NONE) {
            let via = match *via {
                Via::Walk(a, b) => Via::Walk(b, a),
                Via::Jump(j) => Via::Jump(crate::Jump { from: j.to, to: j.from, ..j }),
                v => v,
            };
            legs.push(Leg { poly: *back, via });
            r = *back;
        }
        let whole = r == self.from.poly;
        Path { legs, end: self.from.at, whole, cost: self.distance(s).unwrap_or(f32::MAX) }
    }
}
