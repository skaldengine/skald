//! Texte als Nummern, damit ein Zustand nur aus ganzen Zahlen besteht. Jede Seite hat ihre eigene Liste.
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

#[derive(Clone, Default)]
pub struct Texts {
    list: Vec<Option<Arc<str>>>,
    map: HashMap<Arc<str>, i32>,
    free: Vec<i32>,
    /// So viele waren nach dem letzten Aufräumen noch da
    rest: usize,
}
/// Vorher lohnt sich Aufräumen nicht
const FEW: usize = 256;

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
        let i = self.free.pop().unwrap_or_else(|| {
            self.list.push(None);
            self.list.len() as i32
        });
        self.list[i as usize - 1] = Some(t.clone());
        self.map.insert(t, i);
        i
    }
    pub fn get(&self, id: i32) -> &str {
        usize::try_from(id - 1).ok().and_then(|i| self.list.get(i)?.as_deref()).unwrap_or("")
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    /// Wird es Zeit, nach Texten zu sehen, die niemand mehr hat?
    pub(super) fn is_crowded(&self) -> bool {
        self.map.len() > FEW + self.rest * 2
    }
    /// Alle bis auf diese vergessen, ihre Nummern werden wieder frei
    pub(super) fn retain(&mut self, used: &HashSet<i32>) {
        for (k, t) in self.list.iter_mut().enumerate().filter(|(k, _)| !used.contains(&(*k as i32 + 1))) {
            if let Some(t) = t.take() {
                self.map.remove(&t);
                self.free.push(k as i32 + 1);
            }
        }
        self.rest = self.map.len();
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    /// Ein Wert, der jede Sekunde ein anderer Text ist, füllt den Speicher auch nach Tagen nicht
    #[test]
    fn texts_nobody_has_any_more_are_forgotten() {
        let mut p = Plan::new("a");
        let f = p.add("name", Kind::Text(40));
        let mut s = Shelf::new(vec![p.clone()], 60.0);
        let mut m = Mirror::new(vec![p.clone()], 60.0);
        let ids: Vec<u16> = (0..3).map(|k| s.add(0, Birth::Scene(k)).unwrap()).collect();
        let mut v = View::new(0);
        for step in 1..5000u32 {
            s.now = step * 4;
            for (k, id) in ids.iter().enumerate() {
                let t = if k == 0 { "always".into() } else { format!("{k} {step}") };
                let mut c = p.blank();
                p.fields[f].kind.pack(&Value::Text(t), &mut s.texts, &mut c[p.fields[f].span()]).unwrap();
                s.put(*id, &c);
            }
            s.tidy();
            for (tag, b) in v.pack(&s, glam::Vec3::ZERO, b"", 4000) {
                m.read(&b).unwrap();
                v.fate(tag, true);
            }
            let name = |id: u16| m.value(m.get(id).unwrap(), f);
            assert_eq!((name(ids[0]), name(ids[2])), (Value::Text("always".into()), Value::Text(format!("2 {step}"))));
        }
        assert!(s.texts.len() < 1500 && m.texts.len() < 1500, "{} {}", s.texts.len(), m.texts.len());
    }
}
