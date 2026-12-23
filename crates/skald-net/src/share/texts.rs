//! Texte als Nummern, damit ein Zustand nur aus ganzen Zahlen besteht. Jede Seite hat ihre eigene Liste.
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Default)]
pub struct Texts {
    list: Vec<Arc<str>>,
    map: HashMap<Arc<str>, i32>,
}
impl Texts {
    /// 0 ist der leere Text
    pub fn id(&mut self, t: &str) -> i32 {
        if t.is_empty() {
            return 0;
        }
        if let Some(i) = self.map.get(t) {
            return *i;
        }
        let t: Arc<str> = t.into();
        self.list.push(t.clone());
        let i = self.list.len() as i32;
        self.map.insert(t, i);
        i
    }
    pub fn get(&self, id: i32) -> &str {
        usize::try_from(id - 1).ok().and_then(|i| self.list.get(i)).map_or("", |t| t)
    }
}
