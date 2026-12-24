//! Zahlen der ganzen Fabrik: Geld, und je Ware, wie viel davon in der Minute entsteht und verschwindet.
use super::{Part, col::*};
use crate::table::Table;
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
