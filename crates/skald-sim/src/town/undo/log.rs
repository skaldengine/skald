//! Die Liste der Schritte: was sich zurücknehmen lässt und was wieder tun. Sie steht auch im Spielstand.
use super::Town;
use crate::{roads::Curve, table::Id};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const MOST: usize = 200;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// Haus: Art, Ort, Drehung, Kennung, gebaut oder abgerissen
    House {
        kind: usize,
        at: Vec2,
        yaw: f32,
        id: Id,
        built: bool,
    },
    Road {
        kind: usize,
        curve: Curve,
        built: bool,
    },
    /// Zelle, vorher, nachher
    #[serde(with = "runs")]
    Zone(Vec<(u32, u8, u8)>),
    /// Mehreres auf einmal, etwa ein eingefügtes Viertel
    Many(Vec<Step>),
}
/// Zonen liegen in Streifen: im Text eine Zeile je Streifen statt je Zelle
mod runs {
    use crate::Ground;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    type Cells = Vec<(u32, u8, u8)>;
    pub fn serialize<S: Serializer>(v: &Cells, s: S) -> Result<S::Ok, S::Error> {
        let same = |a: &(u32, u8, u8), b: &(u32, u8, u8)| b.0 == a.0 + 1 && (a.1, a.2) == (b.1, b.2);
        let all: Vec<(u32, u32, u8, u8)> = v.chunk_by(same).map(|c| (c[0].0, c.len() as u32, c[0].1, c[0].2)).collect();
        all.serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Cells, D::Error> {
        let all = Vec::<(u32, u32, u8, u8)>::deserialize(d)?;
        let each = all.into_iter().flat_map(|(c, n, a, b)| (c..c.saturating_add(n)).map(move |c| (c, a, b)));
        Ok(each.take(Ground::MOST).collect())
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Log {
    pub(super) done: VecDeque<Step>,
    pub(super) undone: Vec<Step>,
    /// Bis das Ganze fertig ist, sammeln sich hier seine Teile
    #[serde(skip)]
    open: Option<Vec<Step>>,
}
impl Log {
    pub(crate) fn add(&mut self, st: Step) {
        if let Some(all) = &mut self.open {
            return all.push(st);
        }
        self.done.push_back(st);
        self.undone.clear();
        if self.done.len() > MOST {
            self.done.pop_front();
        }
    }
    /// Von hier bis [`Log::close`] ist alles ein Schritt
    pub(crate) fn begin(&mut self) {
        self.open.get_or_insert_default();
    }
    pub(crate) fn close(&mut self) {
        match self.open.take() {
            Some(all) if !all.is_empty() => self.add(Step::Many(all)),
            _ => {}
        }
    }
    /// Dasselbe Haus steht wieder, nur unter einer anderen Kennung: Auch die Schritte davor meinen jetzt dieses
    pub(super) fn rename(&mut self, old: Id, new: Id) {
        self.done.iter_mut().chain(&mut self.undone).for_each(|st| st.rename(old, new));
    }
    pub fn len(&self) -> (usize, usize) {
        (self.done.len(), self.undone.len())
    }
    pub fn is_empty(&self) -> bool {
        self.len() == (0, 0)
    }
    /// Nach dem Laden: `works` und `roads` sind die Arten von damals, `zones` sagt zu jeder alten Zone die neue.
    /// `false`: Von etwas darin gibt es heute nichts mehr
    pub(crate) fn sorted(&mut self, works: &[String], roads: &[String], zones: &[u8], same: bool, t: &Town) -> bool {
        fn find<'a>(old: &[String], k: usize, mut now: impl Iterator<Item = &'a String>) -> Option<usize> {
            let n = old.get(k)?;
            now.position(|w| w == n)
        }
        let work = |k: usize| find(works, k, t.list.works.iter().map(|w| &w.name));
        let road = |k: usize| find(roads, k, t.roads.names.iter());
        let zone = |z: u8| zones.get(z as usize).copied().filter(|n| same && (*n > 0) == (z > 0));
        let mut all = self.done.iter_mut().chain(&mut self.undone);
        all.all(|st| st.sorted(&work, &road, &zone, t.zones.len()).is_some())
    }
}
impl Step {
    fn rename(&mut self, old: Id, new: Id) {
        match self {
            Step::House { id, .. } if *id == old => *id = new,
            Step::Many(all) => all.iter_mut().for_each(|st| st.rename(old, new)),
            _ => {}
        }
    }
    fn sorted(
        &mut self,
        work: &dyn Fn(usize) -> Option<usize>,
        road: &dyn Fn(usize) -> Option<usize>,
        zone: &dyn Fn(u8) -> Option<u8>,
        cells: usize,
    ) -> Option<()> {
        match self {
            Step::House { kind, .. } => *kind = work(*kind)?,
            Step::Road { curve, .. } if !curve.is_sound() => return None,
            Step::Road { kind, .. } => *kind = road(*kind)?,
            Step::Zone(all) => {
                for c in all {
                    (c.1, c.2) = (zone(c.1)?, zone(c.2)?);
                    if c.0 as usize >= cells {
                        return None;
                    }
                }
            }
            Step::Many(all) => all.iter_mut().try_for_each(|st| st.sorted(work, road, zone, cells))?,
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn house(id: u32) -> Step {
        Step::House { kind: 1, at: Vec2::new(0.1, 3.0), yaw: 90.0, id: Id(id), built: true }
    }
    #[test]
    fn a_group_is_one_step_and_comes_back_from_text() {
        let mut l = Log::default();
        l.add(house(7));
        l.begin();
        l.add(house(8));
        l.add(Step::Zone(vec![(4, 0, 1), (5, 0, 1), (9, 0, 1), (10, 2, 1)]));
        l.close();
        l.begin();
        l.close();
        assert_eq!(l.len(), (2, 0));
        l.rename(Id(8), Id(80));
        let text = serde_json::to_string(&l).unwrap();
        assert!(text.contains("[[4,2,0,1],[9,1,0,1],[10,1,2,1]]") && text.contains("80"), "{text}");
        assert_eq!(serde_json::from_str::<Log>(&text).unwrap(), l);
    }
}
