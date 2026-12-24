//! Umgefärbte Dinge fragen, ohne jedes zu fragen: Was gleich aussieht, bekommt dieselbe Antwort.
use crate::Instance;
use skald_work::gather;
use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
};

/// Merkt sich, nach welchen Netzen mit welcher Umfärbung schon gefragt wurde
#[derive(Default)]
pub(crate) struct Once {
    /// Gleiche Dinge stehen meist hintereinander, das spart auch noch das Nachschlagen
    last: Option<(u32, usize)>,
    all: HashSet<(u32, usize)>,
}
impl Once {
    /// Gilt nur, solange es die Umfärbung gibt: Danach kann eine andere an ihrer Adresse liegen
    pub fn is_new(&mut self, mesh: u32, paint: &Arc<BTreeMap<String, String>>) -> bool {
        let who = (mesh, Arc::as_ptr(paint) as usize);
        if self.last == Some(who) {
            return false;
        }
        self.last = Some(who);
        self.all.insert(who)
    }
}

/// So viele Dinge sieht ein Kern am Stück durch
const GRAIN: usize = 1024;

/// Der Reihe nach aus jeder Folge von Dingen, die gleich aussehen, das erste. Wer nur nach Netz und Umfärbung fragt,
/// muss damit kaum noch eines ansehen, und das Suchen teilen sich die Kerne
pub(crate) fn looks(things: &[Instance]) -> Vec<&Instance> {
    gather(things.len(), GRAIN, |r, out| {
        let mut last = None;
        for i in &things[r] {
            let who = Some((i.mesh, i.paint.as_ref().map(|p| Arc::as_ptr(p) as usize)));
            if last != who {
                last = who;
                out.push(i);
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_same_look_is_new_only_once() {
        let (a, b) = (Arc::new(BTreeMap::new()), Arc::new(BTreeMap::new()));
        let mut o = Once::default();
        let all = [(1, &a), (1, &a), (2, &a), (1, &b), (1, &a), (1, &b)];
        assert_eq!(all.map(|(m, p)| o.is_new(m, p)), [true, false, true, true, false, false]);
    }
    #[test]
    fn a_row_of_equal_things_is_one_look() {
        let (a, b) = (Some(Arc::new(BTreeMap::new())), Some(Arc::new(BTreeMap::new())));
        let of = |(id, mesh, paint): (u32, u32, &Option<_>)| Instance {
            id,
            paint: paint.clone(),
            ..Instance::new(mesh, glam::Mat4::IDENTITY)
        };
        let all = [(1, 4, &None), (2, 4, &None), (3, 4, &a), (4, 4, &a), (5, 4, &b), (6, 5, &b), (7, 4, &None)].map(of);
        assert_eq!(looks(&all).iter().map(|i| i.id).collect::<Vec<_>>(), [1, 3, 5, 6, 7]);
        // Über die Grenze zweier Kerne hinweg darf eines doppelt sein, fehlen darf keines
        let many: Vec<_> = (0..5000).map(|k| of((k, k / 3000, &None))).collect();
        let found: Vec<_> = looks(&many).iter().map(|i| i.mesh).collect();
        assert!(found.len() < 10 && found.contains(&0) && found.contains(&1));
    }
}
