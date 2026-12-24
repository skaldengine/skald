//! Wo ein Ding steht, ohne jedes Mal alle Dateien abzusuchen. Was hier steht, ist nur ein Hinweis und wird vor jedem
//! Gebrauch geprüft: Wer Dateien ändert, muss von diesem Verzeichnis nichts wissen.
use super::{
    Project,
    file::{Blocks, same},
};
use crate::ThingId;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    sync::Arc,
};

/// So oft wird einzeln gesucht, bevor sich ein neues Verzeichnis lohnt
const MISSES: u32 = 8;

#[derive(Default)]
pub struct Index {
    places: RefCell<HashMap<ThingId, (Arc<str>, usize)>>,
    missed: Cell<u32>,
    lines: RefCell<HashMap<String, Lines>>,
}
/// Zeilen über jedem Stück einer Datei
#[derive(Default)]
struct Lines {
    revision: u64,
    of: Blocks,
    above: Vec<usize>,
}

impl Project {
    /// Datei und Stelle eines Dings
    pub(super) fn at(&self, id: ThingId) -> Option<(&str, usize)> {
        let hint = self.index.places.borrow().get(&id).cloned();
        let known = hint.and_then(|(f, i)| {
            let (name, f) = self.files.get_key_value(&*f)?;
            f.blocks.get(i).filter(|b| b.id == id && b.is_thing()).map(|_| (name.as_str(), i))
        });
        if known.is_some() {
            return known;
        }
        let found = self.files.iter().find_map(|(n, f)| Some((n.as_str(), f.position(id)?)));
        let missed = self.index.missed.get() + 1;
        self.index.missed.set(missed % MISSES);
        let mut places = self.index.places.borrow_mut();
        if missed < MISSES {
            places.extend(found.map(|(f, i)| (id, (f.into(), i))));
            return found;
        }
        places.clear();
        for (n, f) in &self.files {
            let name: Arc<str> = n.as_str().into();
            let things = f.blocks.iter().enumerate().filter(|b| b.1.is_thing());
            places.extend(things.map(|(i, b)| (b.id, (name.clone(), i))));
        }
        found
    }
    /// Zeile, in der das Stück `i` einer geöffneten Datei beginnt, ab 0
    pub(super) fn first_line(&self, file: &str, i: usize) -> usize {
        let f = &self.files[file];
        let mut all = self.index.lines.borrow_mut();
        if !all.contains_key(file) {
            all.insert(file.into(), Lines::default());
        }
        let l = all.get_mut(file).unwrap();
        // In einem offenen Vorgang kann sich etwas ändern, ohne dass die Nummer steigt
        let sure = l.revision == self.revision && !self.is_open();
        if l.above.is_empty() || !sure && !same(&l.of, &f.blocks) {
            let mut line = 0;
            let mut before = |n: usize| {
                line += n;
                line - n
            };
            l.above = f.blocks.iter().map(|b| before(b.lines())).collect();
            l.of = f.blocks.clone();
        }
        l.revision = self.revision;
        l.above.get(i).copied().unwrap_or(0)
    }
}
