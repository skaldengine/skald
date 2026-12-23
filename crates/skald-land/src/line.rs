//! Eine benannte Linie des Landes: Straße, Zaun, Fluss.
use crate::{
    desc::{SplineDesc, SplineKind},
    land::SPREAD,
    noise::smooth,
    way::Way,
};
use glam::Vec2;

#[derive(Clone, Debug)]
pub struct Line {
    pub name: String,
    pub kind: SplineKind,
    pub way: Way,
    pub widest: f32,
    /// Alles, was die Datei darüber sagt. Flüsse haben eine leere Beschreibung
    pub desc: SplineDesc,
    pub river: Option<River>,
    /// Fluss: alle [`EVERY`] Meter, wie eng er sich nach rechts biegt (−1 bis 1) und wie wild er ist (0 bis 1)
    pub flow: Vec<Vec2>,
    /// Strecken in Metern vom Anfang, auf denen sie über Wasser führt
    pub bridges: Vec<[f32; 2]>,
    /// Sie kommt sich selbst so nahe, dass sich ihre Böschungen treffen
    pub folds: bool,
}
/// Was ein Fluss mehr weiß als sein Lauf. Der Lauf liegt auf der Wasserfläche
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct River {
    pub depth: f32,
    pub valley: f32,
    /// Nummer der Ebene in der Datei
    pub layer: usize,
}
/// Abstand der Punkte in [`Line::flow`]
const EVERY: f32 = 2.0;

impl Line {
    pub fn new(name: &str, kind: SplineKind, way: Way, desc: SplineDesc) -> Self {
        let widest = way.widest();
        Self { name: name.into(), kind, way, widest, desc, river: None, flow: vec![], bridges: vec![], folds: false }
    }
    pub fn river(name: &str, way: Way, river: River) -> Self {
        let flow = flow(&way);
        Self { river: Some(river), flow, ..Self::new(name, SplineKind::River, way, SplineDesc::default()) }
    }
    fn flow_at(&self, s: f32) -> Vec2 {
        let Some(last) = self.flow.len().checked_sub(1) else { return Vec2::ZERO };
        let t = (s / EVERY).clamp(0.0, last as f32);
        let i = t as usize;
        self.flow[i].lerp(self.flow[(i + 1).min(last)], t - i as f32)
    }
    /// 1 = am äußeren Ufer einer engen Biegung, −1 = am inneren, 0 = in der Mitte und wo er gerade fließt. `side`: Meter
    /// rechts der Mitte, `half`: halbe Breite
    pub fn outer(&self, s: f32, side: f32, half: f32) -> f32 {
        -(side / half.max(0.1)).clamp(-1.0, 1.0) * self.flow_at(s).x
    }
    /// Wie sehr er hier schäumt, 0 = ruhig, 1 = Stromschnelle
    pub fn wild(&self, s: f32) -> f32 {
        self.flow_at(s).y
    }
    /// Gehört sie zu diesem Namen oder dieser Art?
    pub fn is(&self, name: &str) -> bool {
        self.name == name || self.kind.word() == name
    }
    /// Nur ein Lauf, nach dem sich Ebenen und Regeln richten: am Ort selbst ist nichts zu sehen
    pub fn bare(&self) -> bool {
        let d = &self.desc;
        self.river.is_none()
            && self.kind == SplineKind::Line
            && d.shape() <= 0.0
            && d.paint.is_empty()
            && d.surface.is_empty()
            && d.profile.is_empty()
            && d.place.is_empty()
    }
    /// Bis hierher ab der Mitte verändert sie den Boden
    pub fn reach(&self) -> f32 {
        match self.river {
            Some(_) => self.widest * 0.5 + 6.0,
            None if self.desc.shape() > 0.0 => self.widest * 0.5 + self.desc.shoulder() + self.desc.blend * SPREAD,
            None => 0.0,
        }
    }
}
/// Biegung und Gefälle eines Flusses. Das Wasser drängt erst ein Stück hinter dem Scheitel nach außen
fn flow(way: &Way) -> Vec<Vec2> {
    let count = (way.length() / EVERY).ceil() as usize;
    let one = |i: usize| {
        let s = i as f32 * EVERY;
        let width = way.at(s).width.max(0.5);
        let bend = (0..6).map(|k| way.at(s - width * k as f32 * 0.35).curve).sum::<f32>() / 6.0;
        let (a, b) = (way.wrap(s - 4.0), way.wrap(s + 4.0));
        let fall = (way.at(a).pos.y - way.at(b).pos.y) / (b - a).max(0.5);
        Vec2::new((bend * width * 2.5).clamp(-1.0, 1.0), smooth(0.045, 0.14, fall))
    };
    (0..=count).map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_river_knows_its_banks() {
        // Ein Bogen nach rechts mit 20 m Halbmesser, dahinter geht es steil hinab
        let arc = (0..=30).map(|k| {
            let a = k as f32 * 0.05;
            [20.0 - 20.0 * a.cos(), 10.0, -20.0 * a.sin(), 8.0]
        });
        let down = (1..=20).map(|k| [18.6 + k as f32 * 2.0, 10.0 - k as f32 * 0.5, -20.0, 8.0]);
        let way = Way::from_line(&arc.chain(down).collect::<Vec<_>>());
        let l = Line::river("brook", way, River { depth: 1.0, valley: 10.0, layer: 0 });
        assert!(l.outer(20.0, -4.0, 4.0) > 0.6, "left is outside: {}", l.outer(20.0, -4.0, 4.0));
        assert!(l.outer(20.0, 4.0, 4.0) < -0.6 && l.outer(20.0, 0.0, 4.0).abs() < 0.01);
        assert!(l.wild(15.0) < 0.05 && l.wild(50.0) > 0.95, "{} {}", l.wild(15.0), l.wild(50.0));
    }
}
