//! Zahlen über die Zeit. Wird es viel, bleibt nur noch jede zweite: Ein Jahrhundert braucht nicht mehr Platz als ein
//! Jahr.
use std::collections::BTreeMap;

/// So viele Werte hat eine Reihe höchstens
const MOST: usize = 2048;

#[derive(Clone, Debug, Default)]
pub struct Series {
    all: BTreeMap<String, Vec<f32>>,
    /// Einträge je Wert und wie viele seit dem letzten kamen
    every: u32,
    since: u32,
    pub len: usize,
}
impl Series {
    /// Ein neuer Zeitpunkt mit allen seinen Werten
    pub fn add(&mut self, now: impl IntoIterator<Item = (String, f32)>) {
        self.every = self.every.max(1);
        self.since += 1;
        if self.since < self.every {
            return;
        }
        self.since = 0;
        for (n, v) in now {
            let list = self.all.entry(n).or_default();
            // Was erst später dazukommt, war davor null
            list.resize(self.len, 0.0);
            // Was keine Zahl ist, stünde als null im Spielstand und ließe sich nicht mehr laden
            list.push(if v.is_finite() { v } else { 0.0 });
        }
        self.len += 1;
        self.all.values_mut().for_each(|l| l.resize(self.len, 0.0));
        if self.len >= MOST {
            for l in self.all.values_mut() {
                let mut k = 0;
                l.retain(|_| (k += 1, k % 2 == 1).1);
            }
            self.len = self.len.div_ceil(2);
            // Der letzte fiel weg, seit dem davor ist schon ein Abstand vergangen
            self.since = self.every;
            self.every *= 2;
        }
    }
    pub fn get(&self, name: &str) -> Option<&[f32]> {
        self.all.get(name).map(|v| &v[..])
    }
    pub fn last(&self, name: &str) -> Option<f32> {
        self.all.get(name)?.last().copied()
    }
    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.all.keys()
    }
    /// So viele Stunden liegen zwischen zwei Werten
    pub fn hours(&self) -> u32 {
        self.every.max(1)
    }
    pub(crate) fn parts(&self) -> (u32, u32, usize, &BTreeMap<String, Vec<f32>>) {
        (self.every, self.since, self.len, &self.all)
    }
    pub(crate) fn from_parts(every: u32, since: u32, len: usize, all: BTreeMap<String, Vec<f32>>) -> Self {
        Self { all, every, since, len }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_no_number_is_zero() {
        let mut s = Series::default();
        s.add([("a".to_string(), f32::NAN), ("b".to_string(), 2.0)]);
        assert_eq!((s.last("a"), s.last("b")), (Some(0.0), Some(2.0)));
    }
    #[test]
    fn a_long_time_stays_small() {
        let mut s = Series::default();
        for i in 0..20_000 {
            let mut v = vec![("a".to_string(), i as f32)];
            if i > 5000 {
                v.push(("late".into(), 1.0));
            }
            s.add(v);
        }
        let a = s.get("a").unwrap();
        assert!(a.len() < MOST && a.len() == s.get("late").unwrap().len());
        assert!(a.windows(2).all(|w| (w[1] - w[0] - s.hours() as f32).abs() < 1.0), "{:?}", &a[..5]);
    }
}
