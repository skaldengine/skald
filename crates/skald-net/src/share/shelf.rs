//! Das Regal des Servers: der gerundete Stand aller geteilten Dinge und was sich zuletzt an ihnen geändert hat.
use super::{Plan, Texts};
use glam::Vec3;
use std::collections::VecDeque;

/// Woher ein Ding kommt
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Birth {
    /// Aus der Szene, steht bei allen schon da: seine Nummer dort
    Scene(u32),
    /// Vom Server erzeugt: Nummer der Beschreibung in der Liste, die über den sicheren Strom kommt
    Made(u32),
    /// Kein Ding, sondern die gemeinsamen Werte
    State,
}
#[derive(Clone)]
pub struct Thing {
    pub plan: usize,
    pub birth: Birth,
    pub born: u32,
    pub pos: Vec3,
    /// Wer es sehen darf, ein Bit je Platz
    pub who: u64,
    /// Wem es gehört. Ihm eilt es damit am meisten
    pub owner: Option<usize>,
    /// Änderungen: ab welchem Schritt galt was. Die letzte ist der jetzige Stand
    pub(super) past: VecDeque<(u32, Box<[i32]>)>,
}
impl Thing {
    pub fn now(&self) -> &[i32] {
        self.past.back().map_or(&[], |p| &p.1)
    }
    pub fn changed(&self) -> u32 {
        self.past.back().map_or(0, |p| p.0)
    }
    /// Stand am Schritt `t`, falls er noch bekannt ist
    pub(super) fn at(&self, t: u32) -> Option<&[i32]> {
        self.past.iter().rev().find(|p| p.0 <= t).map(|p| &p.1[..])
    }
}
/// So viele Änderungen bleiben. Wer noch ältere hat, bekommt alles neu
const PAST: usize = 48;
/// Erst nach so vielen Schritten bekommt ein neues Ding eine alte Nummer
const REST: u32 = 960;

#[derive(Clone)]
pub struct Shelf {
    pub plans: Vec<Plan>,
    pub things: Vec<Option<Thing>>,
    pub texts: Texts,
    free: VecDeque<(u16, u32)>,
    /// Schritte je Sekunde
    pub rate: f64,
    pub now: u32,
}
impl Shelf {
    pub fn new(plans: Vec<Plan>, rate: f64) -> Self {
        Self { plans, things: vec![], texts: Texts::default(), free: VecDeque::new(), rate, now: 1 }
    }
    /// `None`: Es sind schon 65535
    pub fn add(&mut self, plan: usize, birth: Birth) -> Option<u16> {
        let old = self.free.front().is_some_and(|f| self.now.saturating_sub(f.1) > REST);
        let id = if old {
            self.free.pop_front()?.0
        } else {
            u16::try_from(self.things.len()).ok().filter(|i| *i < u16::MAX)?
        };
        let first = (self.now, self.plans[plan].blank());
        let t =
            Thing { plan, birth, born: self.now, pos: Vec3::ZERO, who: u64::MAX, owner: None, past: [first].into() };
        if old {
            self.things[id as usize] = Some(t)
        } else {
            self.things.push(Some(t))
        }
        Some(id)
    }
    pub fn remove(&mut self, id: u16) {
        if self.things.get_mut(id as usize).and_then(Option::take).is_some() {
            self.free.push_back((id, self.now));
        }
    }
    pub fn get(&self, id: u16) -> Option<&Thing> {
        self.things.get(id as usize)?.as_ref()
    }
    pub fn get_mut(&mut self, id: u16) -> Option<&mut Thing> {
        self.things.get_mut(id as usize)?.as_mut()
    }
    /// Stand am jetzigen Schritt
    pub fn put(&mut self, id: u16, cells: &[i32]) {
        let now = self.now;
        let Some(t) = self.get_mut(id) else { return };
        match t.past.back_mut() {
            Some(p) if *p.1 == *cells => {}
            Some(p) if p.0 == now => p.1 = cells.into(),
            _ => {
                if t.past.len() >= PAST {
                    t.past.pop_front();
                }
                t.past.push_back((now, cells.into()));
            }
        }
    }
}
