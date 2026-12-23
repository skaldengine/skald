//! Alte und neue Beschreibungen einander zuordnen: gleich, geändert, neu oder weg.
use std::{
    collections::HashMap,
    fmt::{Debug, Write},
    hash::{DefaultHasher, Hash, Hasher},
};

/// Eine Beschreibung und die Dinge, die aus ihr entstanden
#[derive(Default)]
pub struct Own {
    /// Inhalt ohne Herkunft: Zeilennummern verschieben sich, ohne dass sich etwas ändert
    pub key: u64,
    pub ids: Vec<u32>,
}

/// Welche alte Beschreibung zu welcher neuen gehört
pub struct Plan {
    old: Vec<Option<Own>>,
    /// Neue Stelle → alte Stelle mit demselben Inhalt
    same: Vec<Option<usize>>,
    /// Alte ohne Gegenstück, der Reihe nach
    rest: Vec<usize>,
    /// So viele neue ohne Gegenstück gibt es
    open: usize,
}
pub fn pair(old: Vec<Own>, new: &[u64]) -> Plan {
    let mut by: HashMap<u64, Vec<usize>> = HashMap::new();
    for (i, o) in old.iter().enumerate().rev() {
        by.entry(o.key).or_default().push(i);
    }
    let same: Vec<Option<usize>> = new.iter().map(|k| by.get_mut(k).and_then(|v| v.pop())).collect();
    let mut rest: Vec<usize> = by.into_values().flatten().collect();
    rest.sort_unstable();
    let open = same.iter().filter(|s| s.is_none()).count();
    Plan { old: old.into_iter().map(Some).collect(), same, rest, open }
}
impl Plan {
    /// Dinge ohne Zukunft. Nur wenn gleich viele neue wie alte offen sind, gelten sie paarweise als geändert
    pub fn gone(&mut self) -> Vec<u32> {
        if self.open == self.rest.len() {
            return vec![];
        }
        self.rest.drain(..).filter_map(|i| self.old[i].take()).flat_map(|o| o.ids).collect()
    }
    pub fn take(&mut self, i: usize) -> Was {
        if let Some(o) = self.same[i].and_then(|k| self.old[k].take()) {
            return Was::Same(o);
        }
        self.open -= 1;
        if self.rest.is_empty() {
            return Was::Nothing;
        }
        self.old[self.rest.remove(0)].take().map_or(Was::Nothing, Was::Other)
    }
}
/// Was an dieser Stelle bisher war
pub enum Was {
    Same(Own),
    /// Vermutlich dasselbe Ding, aber geändert
    Other(Own),
    Nothing,
}
impl Was {
    pub fn ids(self) -> Vec<u32> {
        match self {
            Self::Same(o) | Self::Other(o) => o.ids,
            Self::Nothing => vec![],
        }
    }
}

/// Inhalt einer Beschreibung als Zahl
pub fn hash(v: &impl Debug) -> u64 {
    struct Sink(DefaultHasher);
    impl Write for Sink {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            s.hash(&mut self.0);
            Ok(())
        }
    }
    let mut h = Sink(DefaultHasher::new());
    let _ = write!(h, "{v:?}");
    h.0.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn own(k: u64) -> Own {
        Own { key: k, ids: vec![k as u32] }
    }
    fn text(keys: &[u64], new: &[u64]) -> (Vec<u32>, String) {
        let mut p = pair(keys.iter().map(|k| own(*k)).collect(), new);
        let gone = p.gone();
        let one = |w: Was| match w {
            Was::Same(o) => format!("={}", o.key),
            Was::Other(o) => format!("~{}", o.key),
            Was::Nothing => "+".into(),
        };
        (gone, (0..new.len()).map(|i| one(p.take(i))).collect::<Vec<_>>().join(" "))
    }
    #[test]
    fn what_stays_what_changes_what_goes() {
        assert_eq!(text(&[1, 2, 3], &[1, 9, 3]), (vec![], "=1 ~2 =3".into()));
        assert_eq!(text(&[1, 2, 3], &[1, 3]), (vec![2], "=1 =3".into()));
        assert_eq!(text(&[1, 2], &[7, 1, 2]), (vec![], "+ =1 =2".into()));
        assert_eq!(text(&[1, 2, 3], &[8]), (vec![1, 2, 3], "+".into()));
        assert_eq!(text(&[5, 5], &[5, 5, 5]), (vec![], "=5 =5 +".into()));
    }
}
