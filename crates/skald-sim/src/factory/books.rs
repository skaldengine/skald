//! Zahlen der ganzen Fabrik: Geld, und je Ware, wie viel davon in der Minute entsteht und verschwindet.
use super::{Factory, Part, col::*, on};
use crate::{rule::Stage, table::Table};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Books {
    /// `None`: In dieser Fabrik kostet nichts etwas
    pub money: Option<f64>,
    /// Stücke seit Beginn, je Ware
    pub made: Vec<u64>,
    pub used: Vec<u64>,
    pub sold: Vec<u64>,
    pub bought: Vec<u64>,
    /// Seit der letzten Zählung: entstanden und hereingekommen, verbraucht und verkauft
    plus: Vec<u32>,
    minus: Vec<u32>,
    /// Stück je Minute
    pub made_rate: Vec<f32>,
    pub used_rate: Vec<f32>,
}
impl Books {
    pub fn new(goods: usize, money: Option<f32>) -> Self {
        Self {
            money: money.map(f64::from),
            made: vec![0; goods],
            used: vec![0; goods],
            sold: vec![0; goods],
            bought: vec![0; goods],
            plus: vec![0; goods],
            minus: vec![0; goods],
            made_rate: vec![0.0; goods],
            used_rate: vec![0.0; goods],
        }
    }
    /// Hat jede Ware in jeder Liste ihren Platz? Von einem anderen Rechner könnte alles Mögliche kommen
    pub(crate) fn fits(&self, goods: usize) -> bool {
        let long = [&self.made, &self.used, &self.sold, &self.bought].iter().all(|v| v.len() == goods);
        let short = [&self.plus, &self.minus].iter().all(|v| v.len() == goods);
        long && short && self.made_rate.len() == goods && self.used_rate.len() == goods
    }
    pub fn has(&self, much: f32) -> bool {
        self.money.is_none_or(|m| m >= much as f64)
    }
    pub fn pay(&mut self, much: f32) {
        self.money.iter_mut().for_each(|m| *m -= much as f64);
    }
    pub fn make(&mut self, g: usize, n: u32) {
        self.made[g] += n as u64;
        self.plus[g] += n;
    }
    pub fn used(&mut self, g: usize, n: u32) {
        self.used[g] += n as u64;
        self.minus[g] += n;
    }
    pub fn buy(&mut self, g: usize, price: f32) {
        self.pay(price);
        self.bought[g] += 1;
        self.plus[g] += 1;
    }
    pub(super) fn sell_all(&mut self, t: &mut Table, r: usize, p: &Part) {
        if !p.sells_any() || t.u(MADE)[r] == 0 {
            return;
        }
        for (g, price) in p.sells.iter().enumerate().filter(|s| *s.1 > 0.0) {
            let n = std::mem::take(&mut t.u_mut(STOCK + g)[r]);
            self.pay(-price * n as f32);
            self.sold[g] += n as u64;
            self.minus[g] += n;
        }
        t.u_mut(MADE)[r] = 0;
    }
    pub(super) fn sample(&mut self, minutes: f32, k: f32) {
        for (n, v) in
            self.plus.iter_mut().zip(&mut self.made_rate).chain(self.minus.iter_mut().zip(&mut self.used_rate))
        {
            *v += (std::mem::take(n) as f32 / minutes - *v) * k;
        }
    }
    /// Nach dem Laden: Waren haben vielleicht andere Nummern. `new`: zu jeder heutigen die alte
    pub(crate) fn sorted(self, new: &[Option<usize>]) -> Self {
        fn pick<T: Copy + Default>(v: &[T], new: &[Option<usize>]) -> Vec<T> {
            new.iter().map(|o| o.and_then(|o| v.get(o)).copied().unwrap_or_default()).collect()
        }
        Self {
            money: self.money,
            made: pick(&self.made, new),
            used: pick(&self.used, new),
            sold: pick(&self.sold, new),
            bought: pick(&self.bought, new),
            plus: pick(&self.plus, new),
            minus: pick(&self.minus, new),
            made_rate: pick(&self.made_rate, new),
            used_rate: pick(&self.used_rate, new),
        }
    }
}
impl Factory {
    /// Je Ware: Name, was irgendwo liegt, und was dort liegen müsste, wenn nie etwas abgerissen wurde
    pub fn balance(&self, s: &Stage) -> Vec<(String, i64, i64)> {
        let mut have = vec![0i64; self.list.goods.len()];
        let mut add = |good: u32, n: u32| {
            if good > 0 {
                have[good as usize - 1] += n as i64;
            }
        };
        let t = &s.tables[BELTS];
        t.each().for_each(|r| (0..4).for_each(|k| add(on(t.u(LOAD)[r], k), 1)));
        let t = &s.tables[ARMS];
        t.each().for_each(|r| add(t.u(HAND)[r], 1));
        for (table, c) in [(LINKS, GOOD), (WAGONS, GOOD)] {
            let t = &s.tables[table];
            t.each().for_each(|r| add(t.u(c)[r], t.u(AMOUNT)[r]));
        }
        let t = &s.tables[MACHINES];
        t.each().for_each(|r| (0..self.list.goods.len()).for_each(|g| add(g as u32 + 1, t.u(STOCK + g)[r])));
        let b = &self.books;
        let should = |g: usize| (b.made[g] + b.bought[g]) as i64 - (b.used[g] + b.sold[g]) as i64;
        let one = |(g, n): (usize, &String)| (n.clone(), have[g], should(g));
        self.list.goods.iter().enumerate().map(one).collect()
    }
}
