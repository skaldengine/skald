use super::{Cooker, stamp};
use std::{
    collections::BTreeMap,
    sync::{Mutex, PoisonError},
};

const PARTS: [&str; 6] = ["base", "norm", "orm", "height", "mask", "alpha"];

#[derive(Default)]
pub(super) struct Known(Mutex<BTreeMap<String, String>>);
impl Known {
    pub fn read(&self, what: String, state: &str) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).entry(what).or_insert_with(|| state.into());
    }
    fn is_new(&self, what: String, state: Option<String>) -> bool {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match state {
            Some(now) => all.insert(what, now.clone()).is_none_or(|old| old != now),
            None => {
                all.remove(&what);
                true
            }
        }
    }
}
impl Cooker {
    pub fn is_new_model(&self, name: &str) -> bool {
        self.known.is_new(format!("models/{name}"), stamp(&self.mesh_files(name).0))
    }
    pub fn is_new_set(&self, name: &str) -> bool {
        self.known.is_new(format!("textures/{name}"), self.set_state(name))
    }
    pub fn set_flaws(&self, name: &str) -> Vec<String> {
        if self.set_state(name).is_none() { vec![] } else { skald_asset::set_flaws(&self.set_files(name).0, name) }
    }
    pub(super) fn set_state(&self, name: &str) -> Option<String> {
        let dir = self.set_files(name).0;
        let all: Vec<_> = PARTS.iter().filter_map(|k| stamp(&dir.join(format!("{name}_{k}.png")))).collect();
        (!all.is_empty()).then(|| all.join("-"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_file_is_new_when_it_differs_from_the_first_time_it_was_read() {
        let k = Known::default();
        let new = |s: Option<&str>| k.is_new("models/a".into(), s.map(String::from));
        k.read("models/a".into(), "1");
        assert!(!new(Some("1")), "a report without a change");
        k.read("models/a".into(), "2");
        assert!(new(Some("2")), "somebody read the change before its report came");
        assert!(!new(Some("2")));
        assert!(new(None) && new(Some("2")), "gone and back again");
        assert!(k.is_new("models/b".into(), Some("1".into())), "nobody has read it yet");
    }
}
