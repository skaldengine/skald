//! Der Spiegel beim Mitspieler: was er vom Regal des Servers weiß, mit etwas Vergangenheit zum Mischen.
use super::{Birth, Plan, Texts, Value, shelf::Past};
use std::collections::{BTreeMap, VecDeque};

pub struct Copy {
    pub plan: usize,
    pub birth: Birth,
    /// Zuletzt ganz geschickt
    pub(super) born: u32,
    pub(super) past: Past,
    pub(super) gone: Option<u32>,
}
/// Zwei Stände und wie weit der Augenblick dazwischen liegt
pub struct Span<'a> {
    pub a: &'a [i32],
    pub b: &'a [i32],
    pub k: f32,
    /// Sekunden seit dem letzten bekannten Stand, wenn der Augenblick dahinter liegt
    pub over: f32,
}
pub struct Mirror {
    pub plans: Vec<Plan>,
    pub things: BTreeMap<u16, Copy>,
    /// Frühere Leben derselben Nummern: Verspätete Pakete sprechen noch von ihnen. Dazu, wann sie endeten
    pub(super) before: VecDeque<(u32, u16, Copy)>,
    pub texts: Texts,
    pub rate: f64,
    /// Neuester Schritt, von dem etwas ankam
    pub newest: u32,
    /// Dazugekommen und verschwunden seit dem letzten Abholen
    pub came: Vec<u16>,
    pub went: Vec<(u16, Birth)>,
}
impl Mirror {
    pub fn new(plans: Vec<Plan>, rate: f64) -> Self {
        let (things, texts) = (BTreeMap::new(), Texts::default());
        Self { plans, things, before: VecDeque::new(), texts, rate, newest: 0, came: vec![], went: vec![] }
    }
    /// Alles vergessen, etwa nach einer Unterbrechung. Was es gab, gilt als verschwunden
    pub fn reset(&mut self) {
        let gone = std::mem::take(&mut self.things).into_iter().filter(|(_, c)| c.gone.is_none());
        self.went.extend(gone.map(|(i, c)| (i, c.birth)));
        self.came.clear();
        self.before.clear();
        self.newest = 0;
    }
    pub fn get(&self, id: u16) -> Option<&Copy> {
        self.things.get(&id).filter(|c| c.gone.is_none())
    }
    /// Alle, die es gibt
    pub fn alive(&self) -> impl Iterator<Item = (u16, &Copy)> {
        self.things.iter().filter(|c| c.1.gone.is_none()).map(|(i, c)| (*i, c))
    }
    /// Neuester Wert eines Felds
    pub fn value(&self, c: &Copy, field: usize) -> Value {
        let Some(f) = self.plans[c.plan].fields.get(field) else { return Value::None };
        c.last().map_or(Value::None, |v| f.kind.unpack(&v[f.span()], &self.texts))
    }
    /// Wert zwischen zwei Ständen
    pub fn mix(&self, c: &Copy, field: usize, s: &Span) -> Value {
        let Some(f) = self.plans[c.plan].fields.get(field) else { return Value::None };
        f.kind.mix(&s.a[f.span()], &s.b[f.span()], s.k, &self.texts)
    }
}
impl Copy {
    pub fn last(&self) -> Option<&[i32]> {
        self.past.back().map(|p| &p.1[..])
    }
    pub fn newest(&self) -> u32 {
        self.past.back().map_or(0, |p| p.0)
    }
    /// Ist es in diesem Augenblick verborgen? Dann steht es nur dort, wo er es zuletzt sah
    pub fn veiled(&self, p: &Plan, s: &Span) -> bool {
        p.veil.is_some_and(|k| s.a[k] != 0)
    }
    /// Der Augenblick `t` in Schritten des Servers
    pub fn at(&self, t: f64, rate: f64) -> Option<Span<'_>> {
        let k = self.past.iter().position(|p| p.0 as f64 > t);
        let last = self.past.back()?;
        Some(match k {
            None => Span { a: &last.1, b: &last.1, k: 1.0, over: ((t - last.0 as f64) / rate) as f32 },
            Some(0) => Span { a: &self.past[0].1, b: &self.past[0].1, k: 0.0, over: 0.0 },
            Some(k) => {
                let (a, b) = (&self.past[k - 1], &self.past[k]);
                Span { a: &a.1, b: &b.1, k: ((t - a.0 as f64) / (b.0 - a.0) as f64) as f32, over: 0.0 }
            }
        })
    }
    /// Stand am Schritt `t` merken, der Reihe nach
    pub(super) fn keep(&mut self, t: u32, cells: Box<[i32]>) {
        let k = self.past.iter().rposition(|p| p.0 <= t).map_or(0, |k| k + 1);
        if k > 0 && self.past[k - 1].0 == t {
            self.past[k - 1].1 = cells;
        } else {
            self.past.insert(k, (t, cells));
        }
        if self.past.len() > 96 {
            self.past.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    #[test]
    fn a_field_the_plan_lacks_has_no_value() {
        let mut p = Plan::new("a");
        let f = p.add("name", Kind::Text(40));
        let mut s = Shelf::new(vec![p.clone()], 60.0);
        let mut m = Mirror::new(vec![p.clone()], 60.0);
        let id = s.add(0, Birth::Scene(0)).unwrap();
        s.now = 4;
        let mut c = p.blank();
        p.fields[f].kind.pack(&Value::Text("gate".into()), &mut s.texts, &mut c[p.fields[f].span()]).unwrap();
        s.put(id, &c);
        for (_, b) in View::new(0).pack(&s, glam::Vec3::ZERO, b"", 4000) {
            m.read(&b).unwrap();
        }
        let c = m.get(id).unwrap();
        let span = c.at(4.0, 60.0).unwrap();
        assert_eq!((m.value(c, f), m.value(c, f + 1)), (Value::Text("gate".into()), Value::None));
        assert_eq!(m.mix(c, f + 1, &span), Value::None);
    }
}
