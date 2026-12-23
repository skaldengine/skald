//! Das Regal des Servers: der gerundete Stand aller geteilten Dinge und was sich zuletzt an ihnen geändert hat.
use super::{Kind, Plan, Texts, grid::Grid};
use glam::Vec3;
use std::collections::{HashSet, VecDeque};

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
    /// Ändert sich mit [`Shelf::place`], ebenso die beiden danach
    pub pos: Vec3,
    /// Wer es sehen darf, ein Bit je Platz
    pub who: u64,
    /// Wem es gehört. Ihm eilt es damit am meisten
    pub owner: Option<usize>,
    /// Vor wem es gerade verborgen ist, ein Bit je Platz: Der erfährt nur, was in [`Plan::open`] steht
    pub veiled: u64,
    /// Seit wann das gilt, was auch der erfährt
    pub(super) told: u32,
    /// Änderungen: ab welchem Schritt galt was. Die letzte ist der jetzige Stand
    pub(super) past: Past,
}
/// Stände mit dem Schritt, seit dem sie gelten
pub(super) type Past = VecDeque<(u32, Box<[i32]>)>;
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
/// So viele Neuigkeiten bleiben. Wer länger nicht nachsah, sieht sich alles an
const NEWS: usize = 1 << 14;

#[derive(Clone)]
pub struct Shelf {
    pub plans: Vec<Plan>,
    pub things: Vec<Option<Thing>>,
    pub texts: Texts,
    free: VecDeque<(u16, u32)>,
    /// Je Sorte
    grids: Vec<Grid>,
    /// Was jemandem gehört. Den kümmert es auch in der Ferne
    owned: Vec<u16>,
    /// Woran sich zuletzt etwas tat, der Reihe nach, und wie viele davor schon vergessen sind
    news: VecDeque<u16>,
    before: u64,
    /// Schritte je Sekunde
    pub rate: f64,
    pub now: u32,
}
impl Shelf {
    pub fn new(plans: Vec<Plan>, rate: f64) -> Self {
        let grids = plans.iter().map(|p| Grid::new(p.range)).collect();
        let (texts, free) = (Texts::default(), VecDeque::new());
        let (news, before) = (VecDeque::new(), 0);
        Self { plans, things: vec![], texts, free, grids, owned: vec![], news, before, rate, now: 1 }
    }
    fn touch(&mut self, id: u16) {
        if self.news.len() >= NEWS {
            self.news.pop_front();
            self.before += 1;
        }
        self.news.push_back(id);
    }
    /// Was seit der Stelle `at` geschah, und die Stelle danach. `None`: Das weiß hier niemand mehr
    pub(super) fn since(&self, at: u64) -> (Option<impl ExactSizeIterator<Item = u16> + '_>, u64) {
        let k = at.checked_sub(self.before).map(|k| k as usize).filter(|k| *k <= self.news.len());
        (k.map(|k| self.news.range(k..).copied()), self.before + self.news.len() as u64)
    }
    /// `None`: Es sind schon 65535
    pub fn add(&mut self, plan: usize, birth: Birth) -> Option<u16> {
        let old = self.free.front().is_some_and(|f| self.now.saturating_sub(f.1) > REST);
        let id = if old {
            self.free.pop_front()?.0
        } else {
            u16::try_from(self.things.len()).ok().filter(|i| *i < u16::MAX)?
        };
        if !old {
            self.things.push(None);
        }
        self.lay(id, plan, birth);
        Some(id)
    }
    fn lay(&mut self, id: u16, plan: usize, birth: Birth) {
        let past = [(self.now, self.plans[plan].blank())].into();
        let (pos, who, owner) = (Vec3::ZERO, u64::MAX, None);
        let (veiled, born) = (0, self.now);
        self.things[id as usize] = Some(Thing { plan, birth, born, pos, who, owner, veiled, told: born, past });
        let g = &mut self.grids[plan];
        g.add(id, g.cell(pos));
        self.touch(id);
    }
    /// Für ein leeres Regal: Dinge mit den Nummern, die sie bei einem anderen Server hatten
    pub fn revive(&mut self, all: impl IntoIterator<Item = (u16, usize, Birth)>) {
        for (id, plan, birth) in all {
            if self.things.len() <= id as usize {
                self.things.resize_with(id as usize + 1, || None);
            }
            if self.things[id as usize].is_none() && plan < self.plans.len() {
                self.lay(id, plan, birth);
            }
        }
        let gaps = self.things.iter().enumerate().filter(|t| t.1.is_none());
        self.free = gaps.map(|(k, _)| (k as u16, self.now)).collect();
    }
    pub fn remove(&mut self, id: u16) {
        if let Some(t) = self.things.get_mut(id as usize).and_then(Option::take) {
            let g = &mut self.grids[t.plan];
            g.remove(id, g.cell(t.pos));
            self.owned.retain(|o| *o != id);
            self.free.push_back((id, self.now));
            self.touch(id);
        }
    }
    pub fn get(&self, id: u16) -> Option<&Thing> {
        self.things.get(id as usize)?.as_ref()
    }
    /// Wo es ist, wer es sehen darf und wem es gehört
    pub fn place(&mut self, id: u16, pos: Vec3, who: u64, owner: Option<usize>) {
        let Some(t) = self.things.get_mut(id as usize).and_then(Option::as_mut) else { return };
        let g = &mut self.grids[t.plan];
        let (old, new) = (g.cell(t.pos), g.cell(pos));
        if old != new {
            g.remove(id, old);
            g.add(id, new);
        }
        if t.owner.is_some() != owner.is_some() {
            self.owned.retain(|o| *o != id);
            self.owned.extend(owner.map(|_| id));
        }
        let new = (t.pos, t.who, t.owner) != (pos, who, owner);
        (t.pos, t.who, t.owner) = (pos, who, owner);
        if new {
            self.touch(id);
        }
    }
    /// Vor diesen Plätzen ist es ab jetzt verborgen, ein Bit für jeden. Nur bei Sorten mit [`Plan::hide`]
    pub fn veil(&mut self, id: u16, from: u64) {
        let Some(t) = self.things.get_mut(id as usize).and_then(Option::as_mut) else { return };
        if t.veiled != from && self.plans[t.plan].veil.is_some() {
            t.veiled = from;
            self.touch(id);
        }
    }
    /// Alles, was jemand an der Stelle `eye` zu sehen bekommen könnte. Manches kommt zweimal
    pub(super) fn near(&self, eye: Vec3, f: &mut dyn FnMut(u16)) {
        self.owned.iter().for_each(|id| f(*id));
        self.grids.iter().for_each(|g| g.near(eye, f));
    }
    /// Texte vergessen, die in keinem Stand mehr vorkommen. Kostet nur dann etwas, wenn es viele geworden sind
    pub fn tidy(&mut self) {
        if self.texts.is_crowded() {
            let all = self.things.iter().flatten().map(|t| (t.plan, &t.past));
            let used = texts_in(&self.plans, all);
            self.texts.retain(&used);
        }
    }
    /// Stand am jetzigen Schritt
    pub fn put(&mut self, id: u16, cells: &[i32]) {
        let now = self.now;
        let Some(t) = self.things.get_mut(id as usize).and_then(Option::as_mut) else { return };
        if self.plans[t.plan].told().any(|f| t.now()[f.span()] != cells[f.span()]) {
            t.told = now;
        }
        match t.past.back_mut() {
            Some(p) if *p.1 == *cells => return,
            Some(p) if p.0 == now => p.1 = cells.into(),
            _ => {
                if t.past.len() >= PAST {
                    t.past.pop_front();
                }
                t.past.push_back((now, cells.into()));
            }
        }
        self.touch(id);
    }
}
/// Nummern aller Texte in diesen Ständen
pub(super) fn texts_in<'a>(plans: &[Plan], all: impl Iterator<Item = (usize, &'a Past)>) -> HashSet<i32> {
    let text = |p: &Plan| p.fields.iter().filter(|f| matches!(f.kind, Kind::Text(_))).map(|f| f.at).collect();
    let cells: Vec<Vec<usize>> = plans.iter().map(text).collect();
    let mut used = HashSet::new();
    for (plan, past) in all.filter(|a| !cells[a.0].is_empty()) {
        for (_, c) in past {
            used.extend(cells[plan].iter().map(|k| c[*k]));
        }
    }
    used
}
