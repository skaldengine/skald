use crate::world::World;
use serde_json::{Map, Value, json};

const HOME: &str = "_home";
type Store = Map<String, Value>;

pub(crate) fn settled(mut store: Store, example_of: Option<&str>) -> Store {
    let (mut of, mut game) = (String::new(), None);
    if let Some(Value::Object(mut home)) = store.remove(HOME) {
        of = home.get("of").and_then(Value::as_str).unwrap_or_default().into();
        if let Some(Value::Object(all)) = home.remove("store") {
            game = Some(all);
        }
    }
    let Some(package) = example_of else { return game.unwrap_or(store) };
    let game = game.unwrap_or_else(|| std::mem::take(&mut store));
    let mut own = if of == package { store } else { Map::new() };
    own.insert(HOME.into(), json!({"of": package, "store": game}));
    own
}
pub(crate) fn without_home(store: &Store) -> Store {
    let mut own = store.clone();
    own.remove(HOME);
    own
}
impl World {
    pub fn store_of_game(&self) -> &Store {
        let home = self.store.get(HOME).and_then(|h| h.get("store")?.as_object());
        home.unwrap_or(&self.store)
    }
    pub(crate) fn lend_home(&self, store: &mut Store) {
        if let Some(home) = self.store.get(HOME) {
            store.insert(HOME.into(), home.clone());
        }
    }
    pub(crate) fn restarted(&self, mut store: Store, example_of: Option<&str>) -> Store {
        if example_of.is_none() {
            return store;
        }
        if self.store.contains_key(HOME) {
            self.lend_home(&mut store);
            return store;
        }
        self.store.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(v: Value) -> Store {
        v.as_object().unwrap().clone()
    }
    #[test]
    fn an_example_begins_empty_and_gives_the_store_of_the_game_back() {
        let game = store(json!({"gold": 7, "_home_town": "x"}));
        assert_eq!(settled(game.clone(), None), game);
        let mut own = settled(game.clone(), Some("rpg"));
        assert!(!own.contains_key("gold"));
        own.insert("gold".into(), json!(1));
        assert_eq!(settled(own.clone(), Some("rpg")), own);
        assert_eq!(without_home(&own), store(json!({"gold": 1})));
        let other = settled(own.clone(), Some("story"));
        assert!(!other.contains_key("gold"));
        assert_eq!([settled(own, None), settled(other, None)], [game.clone(), game]);
    }
}
