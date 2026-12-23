//! Umgefärbte Dinge fragen, ohne jedes zu fragen: Was gleich aussieht, bekommt dieselbe Antwort.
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
}
