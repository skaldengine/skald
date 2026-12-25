//! Geteilte Dinge in Zonen. Ihre Nummern in der Welt sind bei jedem andere, deshalb heißen sie auf der Leitung nach
//! ihrer Zone und ihrer Stelle in deren Datei.
use super::Stage;
use crate::world::World;
use skald_net::{
    bits::{Got, Reader, Writer},
    share::Birth,
};
use std::collections::HashMap;

const MARK: u32 = 1 << 31;
/// Bits für die Stelle in der Datei
const PLACE: u32 = 20;

/// Name eines Dings auf der Leitung. `None`: Dafür sind es zu viele
fn key(zone: usize, place: u32) -> Option<u32> {
    (zone < 1 << (31 - PLACE) && place < 1 << PLACE).then_some(MARK | (zone as u32) << PLACE | place)
}
/// Zone und Stelle, `None`: aus der Szene selbst. Stelle 0 meint die ganze Zone
pub fn zone_of(key: u32) -> Option<(usize, u32)> {
    (key & MARK != 0).then_some((((key & !MARK) >> PLACE) as usize, key & ((1 << PLACE) - 1)))
}
/// Ein Ding aus der Szene oder einer Zone, falls es gerade da ist
pub fn thing_of(w: &World, key: u32) -> Option<u32> {
    let id = match zone_of(key) {
        None => key,
        Some((_, 0)) => return None,
        Some((zone, place)) => {
            let all = w.zone_things(zone);
            all[all.binary_search_by_key(&place, |t| t.1).ok()?].0
        }
    };
    w.get(id).map(|e| e.id)
}
/// Ein Ding, das jeder hat, auch wenn es sonst nicht geteilt wird
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Name {
    /// Aus der Szene oder einer Zone
    Scene(u32),
    /// Geteilt und erst im Spiel entstanden
    Net(u16),
}
impl Name {
    pub fn write(self, w: &mut Writer) {
        let (net, n) = match self {
            Name::Net(n) => (true, n as u32),
            Name::Scene(n) => (false, n),
        };
        w.bit(net);
        w.small(n);
    }
    pub fn read(r: &mut Reader) -> Got<Self> {
        let (net, n) = (r.bit()?, r.small()?);
        Ok(if net { Name::Net(n as u16) } else { Name::Scene(n) })
    }
}
/// Name jedes Dings aus einer Zone, die da ist
pub(super) fn names(w: &World) -> HashMap<u32, u32> {
    let all = (0..w.zones.len()).flat_map(|z| w.zone_things(z).iter().map(move |t| (z, *t)));
    // Stelle 0: Räder und Seile, sie stehen in keiner Zeile
    all.filter(|t| t.1.1 > 0).filter_map(|(z, (id, place))| Some((id, key(z, place)?))).collect()
}
/// Namen dessen, was aus der Szene und ihren Zonen schon fehlt. Die anderen haben es noch
pub(super) fn missing(w: &World, first: u32) -> Vec<u32> {
    let names = names(w);
    let name = |id: u32| names.get(&id).copied().or((id < first).then_some(id));
    w.missing().into_iter().filter_map(name).collect()
}
impl Stage {
    pub fn names(&self, w: &World) -> HashMap<u32, u32> {
        names(w)
    }
    /// `names`: aus [`Stage::names`]
    pub fn name(&self, names: &HashMap<u32, u32>, id: u32) -> Option<Name> {
        let scene = names.get(&id).copied().or((id < self.first).then_some(id));
        scene.map(Name::Scene).or_else(|| self.live.get(&id).map(|l| Name::Net(l.net)))
    }
    /// Name eines einzelnen Dings, ohne alle Zonen durchzugehen, wenn es ohne geht
    pub fn name_of(&self, w: &World, id: u32) -> Option<Name> {
        if id < self.first {
            return Some(Name::Scene(id));
        }
        let live = self.live.get(&id).map(|l| Name::Net(l.net));
        live.or_else(|| names(w).get(&id).copied().map(Name::Scene))
    }
    pub fn find(&self, w: &World, n: Name) -> Option<u32> {
        match n {
            Name::Scene(k) => thing_of(w, k),
            Name::Net(n) => self.nets.get(&n).copied(),
        }
    }
    /// Auf der Seite, die entscheidet: Was mit einer Zone kommt, wird geteilt, was mit ihr geht, ist nicht tot
    pub(super) fn tend_zones(&mut self, w: &mut World) {
        let zones = w.others.zones.as_mut().map(std::mem::take).unwrap_or_default();
        self.learn_homes(w, &zones);
        for (zone, here) in zones {
            if !here {
                self.leave_zone(zone);
                continue;
            }
            // Alles darin lebt wieder
            self.gone.extend(key(zone, 0));
            for (id, place) in w.zone_things(zone).to_vec() {
                let Some(n) = key(zone, place).filter(|_| place > 0) else { continue };
                let Some(e) = w.get(id) else {
                    // Der Spielstand hat es schon wieder fortgenommen
                    self.gone.push(n);
                    continue;
                };
                if let Some(sort) = self.rules.sort_of(e).filter(|_| !self.live.contains_key(&id)) {
                    self.track(w, id, sort, Birth::Scene(n));
                }
            }
        }
    }
    pub fn learn_homes(&mut self, w: &World, zones: &[(usize, bool)]) {
        if !zones.is_empty() {
            self.homes = w.first_links();
        }
    }
    fn leave_zone(&mut self, zone: usize) {
        for id in self.in_zone(zone) {
            if let Some(l) = self.forget(id) {
                self.shelf.remove(l.net);
            }
        }
    }
    /// Geteilte Dinge dieser Zone
    pub fn in_zone(&self, zone: usize) -> Vec<u32> {
        let of = |b: Birth| if let Birth::Scene(n) = b { zone_of(n).map(|z| z.0) } else { None };
        self.live.iter().filter(|l| of(l.1.birth) == Some(zone)).map(|l| *l.0).collect()
    }
    /// Die Liste der Toten kürzen: Was vor der Rückkehr seiner Zone starb, lebt längst wieder
    pub fn tidy_gone(&mut self) {
        let mut back = std::collections::HashSet::new();
        let mut list: Vec<u32> = vec![];
        for n in self.gone.drain(..).rev() {
            match zone_of(n) {
                Some((z, 0)) if back.insert(z) => list.push(n),
                Some((z, _)) if back.contains(&z) => {}
                _ => list.push(n),
            }
        }
        list.reverse();
        self.gone = list;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_of_things_in_zones_are_their_own() {
        assert_eq!(zone_of(key(5, 77).unwrap()), Some((5, 77)));
        assert_eq!(zone_of(key(2047, (1 << 20) - 1).unwrap()), Some((2047, (1 << 20) - 1)));
        assert!(zone_of(77).is_none() && key(2048, 1).is_none() && key(0, 1 << 20).is_none());
    }
}
