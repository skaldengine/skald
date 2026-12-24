//! Das Netz der Wege festhalten und zurückholen, wenn ein Spiel ein paar Schritte zurückspult. Es muss danach nicht nur
//! am Ende gleich sein, sondern in jedem Bild: Käme eine Kachel bei einem Mitspieler später, ginge dort jemand anders.
//! Festgehalten wird deshalb auch, worauf es noch wartet und woran nebenher gebaut wird. Was fertig ist, wird nicht
//! noch einmal gebaut.
use super::{Door, Nav, air, cover::Covers, tend::Job};
use crate::{assets::Height, world::Grove};
use skald_nav::Stock;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, OnceLock, PoisonError},
    thread::JoinHandle,
};

/// Arbeit auf einem anderen Thread. Wer sich eine Kopie davon behält, bekommt dasselbe Ergebnis, auch später noch einmal
pub(super) struct Work<T>(Arc<Oven<T>>);
struct Oven<T> {
    run: Mutex<Option<JoinHandle<T>>>,
    out: OnceLock<T>,
}
impl<T> Clone for Work<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T: Default + Send + 'static> Work<T> {
    pub fn start(name: &str, work: impl FnOnce() -> T + Send + 'static) -> std::io::Result<Self> {
        let run = std::thread::Builder::new().name(name.into()).spawn(work)?;
        Ok(Self(Arc::new(Oven { run: Mutex::new(Some(run)), out: OnceLock::new() })))
    }
    /// Wartet, wenn sie noch nicht fertig ist
    pub fn get(&self) -> &T {
        self.0.out.get_or_init(|| {
            let run = self.0.run.lock().unwrap_or_else(PoisonError::into_inner).take();
            run.and_then(|r| r.join().ok()).unwrap_or_default()
        })
    }
}

/// Alle Kacheln und ihr Inhalt. Solange keine dazukommt, teilen sich alle Stände einen
pub(super) struct Shelf {
    keys: BTreeMap<(usize, (i32, i32)), u128>,
    nets: Vec<Stock>,
}
pub(crate) struct Mark {
    shelf: Arc<Shelf>,
    dirty: BTreeMap<(i32, i32), u32>,
    job: Option<Job>,
    land: Option<Arc<Height>>,
    grove: Option<Arc<Grove>>,
    marks: Arc<Vec<skald_nav::Mark>>,
    covers: Covers,
    doors: Vec<Door>,
    shut: Vec<bool>,
    sky: Option<air::Mark>,
}
impl Nav {
    pub(crate) fn keep(&self) -> Mark {
        let all = || Shelf { keys: self.keys.clone(), nets: self.nets.iter().map(|n| n.mesh.stock()).collect() };
        Mark {
            shelf: self.shelf.get_or_init(|| Arc::new(all())).clone(),
            dirty: self.dirty.clone(),
            job: self.job.clone(),
            land: self.land.clone(),
            grove: self.grove.clone(),
            marks: self.marks.clone(),
            covers: self.covers.clone(),
            doors: self.doors.clone(),
            shut: self.shut.clone(),
            sky: self.sky.as_ref().map(|s| s.keep()),
        }
    }
    /// Wasser fehlt hier: Es ändert sich in einer Runde nur um die Kamera, und das geht das Netz nichts an
    pub(crate) fn go_back(&mut self, k: &Mark) {
        if !self.shelf.get().is_some_and(|s| Arc::ptr_eq(s, &k.shelf)) {
            self.keys = k.shelf.keys.clone();
            self.nets.iter_mut().zip(&k.shelf.nets).for_each(|(n, s)| n.mesh.put_back(s));
            self.shelf = OnceLock::from(k.shelf.clone());
        }
        (self.dirty, self.job) = (k.dirty.clone(), k.job.clone());
        (self.land, self.grove, self.marks) = (k.land.clone(), k.grove.clone(), k.marks.clone());
        (self.covers, self.doors, self.shut) = (k.covers.clone(), k.doors.clone(), k.shut.clone());
        if let (Some(s), Some(k)) = (&mut self.sky, &k.sky) {
            s.go_back(k);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn work_is_done_once_however_often_somebody_asks() {
        let count = Arc::new(Mutex::new(0));
        let c = count.clone();
        let work = Work::start("test", move || {
            *c.lock().unwrap() += 1;
            vec![7]
        });
        let work = work.unwrap();
        let again = work.clone();
        assert_eq!((work.get(), again.get(), work.get()), (&vec![7], &vec![7], &vec![7]));
        assert_eq!(*count.lock().unwrap(), 1);
        let lost = Work::start("test", || -> Vec<u8> { panic!("on purpose") }).unwrap();
        assert!(lost.get().is_empty());
    }
}
