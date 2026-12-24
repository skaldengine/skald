//! Preise, Löhne und Bücher. Geld und Waren entstehen und verschwinden nur dort, wo es hier aufgeschrieben wird.
use super::*;
use crate::exact::{exp, ln};
use serde::{Deserialize, Serialize};
use skald_work::gather;
use std::{collections::BTreeMap, ops::Range};

/// Vorrat in Tagen, bei dem ein Preis stehen bleibt
const COVER: f32 = 2.0;
/// So viele Leute zählt ein Kern am Stück. Die Stücke liegen fest, damit überall dieselbe Summe herauskommt
const PART: usize = 8192;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Books {
    /// Der Stadt
    pub money: f64,
    pub prices: Vec<f32>,
    pub wage: f32,
    /// Was die Stadt zurücklegt, ehe sie alle Stellen besetzt: drei Tageslöhne für jede. Davon lebt, wer keine hat
    #[serde(default)]
    pub reserve: f32,
    /// Verbrauch je Tag, gleitend
    pub daily: Vec<f32>,
    /// Lager aller Betriebe und Läden
    pub stock: Vec<f32>,
    /// Seit der letzten Stunde gebraucht oder vermisst
    pub wished: Vec<f32>,
    pub made: Vec<f64>,
    pub used: Vec<f64>,
    pub eaten: Vec<f64>,
    pub lost: Vec<f64>,
    pub built: Vec<f64>,
    pub to_out: Vec<f64>,
    pub from_out: Vec<f64>,
    /// Handel dieses Tages
    pub traded: Vec<f32>,
    pub brought: Vec<f32>,
    /// Geld von und nach draußen
    pub flows: BTreeMap<String, f64>,
    /// Was heute in die Kasse der Stadt kam und aus ihr ging
    #[serde(default)]
    pub today: BTreeMap<String, f64>,
    pub open: u32,
    pub beds: u32,
    pub idle: u32,
    pub mood: f32,
    pub born: u32,
    pub died: u32,
    pub starved: u32,
    pub came: u32,
    pub left: u32,
}
/// Was am Geld und an den Waren nicht aufgeht
#[derive(Clone, Debug, Default)]
pub struct Flow {
    pub name: String,
    pub have: f64,
    pub should: f64,
}
impl Books {
    pub fn new(l: &Lists, money: f32) -> Self {
        let n = l.goods.len();
        let mut b = Self { money: money as f64, prices: l.base.clone(), mood: 0.7, ..Self::default() };
        for v in [&mut b.daily, &mut b.stock, &mut b.wished, &mut b.traded, &mut b.brought] {
            *v = vec![0.0; n];
        }
        for v in [&mut b.made, &mut b.used, &mut b.eaten, &mut b.lost, &mut b.built, &mut b.to_out, &mut b.from_out] {
            *v = vec![0.0; n];
        }
        b.flow("start", money);
        b
    }
    /// Zahlen je Ware in der Reihenfolge, die jetzt gilt. Neue Waren haben ihren üblichen Preis
    pub(crate) fn sorted(mut self, old: &[String], l: &Lists) -> Self {
        let from: Vec<Option<usize>> = l.goods.iter().map(|g| old.iter().position(|o| o == g)).collect();
        let first = self.prices.clone();
        for v in
            [&mut self.prices, &mut self.daily, &mut self.stock, &mut self.wished, &mut self.traded, &mut self.brought]
        {
            *v = from.iter().map(|k| k.and_then(|k| v.get(k).copied()).unwrap_or(0.0)).collect();
        }
        for (g, k) in from.iter().enumerate().filter(|k| k.1.is_none_or(|k| k >= first.len())) {
            let _ = k;
            self.prices[g] = l.base[g];
        }
        for v in [
            &mut self.made,
            &mut self.used,
            &mut self.eaten,
            &mut self.lost,
            &mut self.built,
            &mut self.to_out,
            &mut self.from_out,
        ] {
            *v = from.iter().map(|k| k.and_then(|k| v.get(k).copied()).unwrap_or(0.0)).collect();
        }
        self
    }
    pub fn flow(&mut self, what: &str, sum: f32) {
        note(&mut self.flows, what, sum as f64);
    }
    /// Die Stadt nimmt ein oder gibt aus
    pub fn town(&mut self, what: &str, sum: f64) {
        self.money += sum;
        note(&mut self.today, what, sum);
    }
}
/// Über alle Zeilen in festen Stücken, auf allen Kernen
fn by_part<T: Send>(rows: usize, one: impl Fn(Range<usize>) -> T + Sync) -> Vec<T> {
    gather(rows.div_ceil(PART), 1, |some, out| {
        out.extend(some.map(|k| one(k * PART..((k + 1) * PART).min(rows))));
    })
}
fn note(all: &mut BTreeMap<String, f64>, what: &str, sum: f64) {
    match all.get_mut(what) {
        Some(v) => *v += sum,
        None => drop(all.insert(what.into(), sum)),
    }
}
impl Town {
    /// Jede Stunde: Preise folgen Vorrat und Verbrauch, Löhne den offenen Stellen
    pub(super) fn prices(&mut self, s: &Stage) {
        let t = &s.tables[HOUSES];
        let shop: Vec<usize> = t.each().filter(|h| self.works(s, *h).trades()).collect();
        // Mehr als die Hälfte der Regale steht nie voll, wenn sie klein sind: Auch das ist ein gewöhnlicher Vorrat
        let mut room = vec![0.0f32; self.list.goods.len()];
        // Ein voller Speicher macht nichts billig: Er liegt für schlechte Zeiten da
        let mut kept = room.clone();
        for h in &shop {
            let w = self.works(s, *h);
            w.keeps.iter().for_each(|g| kept[*g] += t.f(self.list.stock(*g))[*h]);
            w.makes.iter().chain(&w.buys).for_each(|g| room[*g] += w.store[*g]);
        }
        let b = &mut self.books;
        for g in 0..self.list.goods.len() {
            let col = t.f(self.list.stock(g));
            b.stock[g] = shop.iter().map(|h| col[*h]).sum();
            let per_day = std::mem::take(&mut b.wished[g]) * 24.0;
            b.daily[g] += (per_day - b.daily[g]) * 0.04;
            let usual = (b.daily[g] * COVER).min(room[g] * 0.5).max(0.01);
            // Knapp: bis zu einem Drittel am Tag teurer. Der übliche Preis zieht zurück, sonst liefe er bis ans Ende
            let short = ((usual + kept[g] - b.stock[g]) / usual).clamp(-1.0, 1.0);
            let base = self.list.base[g];
            let back = ln(base / b.prices[g]) * 0.012;
            // Kein `clamp`: Eine geschenkte Ware (Preis 0) ergibt hier 0/0, und das bliebe für immer keine Zahl
            b.prices[g] = (b.prices[g] * exp(short * 0.012 + back)).max(base * 0.2).min(base * 5.0);
        }
        let posts: u32 = shop.iter().map(|h| &self.works(s, *h).desc).filter(|d| d.public).map(|d| d.workers).sum();
        let t = &s.tables[PEOPLE];
        let one = |rows: Range<usize>| {
            let mut n = (0u32, 0u32, 0.0f64);
            for r in rows.filter(|r| t.is_live(*r)) {
                n.2 += t.f(MOOD)[r] as f64;
                if self.can_work(s, r) {
                    n = (n.0 + (t.u(JOB)[r] == 0) as u32, n.1 + 1, n.2);
                }
            }
            n
        };
        let (idle, all, mood) =
            by_part(t.rows(), one).into_iter().fold((0, 0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
        let b = &mut self.books;
        b.reserve = posts as f32 * b.wage * 3.0;
        b.idle = idle;
        b.mood = if t.count() > 0 { (mood / t.count() as f64) as f32 } else { 0.7 };
        // Ein paar suchen immer gerade etwas Neues
        let all = all as f32;
        let short = ((b.open as f32 - idle as f32 + all * 0.05) / (all * 0.1).max(3.0)).clamp(-1.0, 1.0);
        let base = self.people.wage;
        let back = ln(base / b.wage.max(0.01)) * 0.005;
        let next = b.wage * exp(short * 0.003 + back);
        b.wage = if b.wage == 0.0 { base } else { next.max(base * 0.4).min(base * 2.5) };
        if self.now.tick / self.now.per_hour % 24 == 0 {
            b.traded.iter_mut().for_each(|v| *v = 0.0);
            b.brought.iter_mut().for_each(|v| *v = 0.0);
            b.today.clear();
        }
    }
    /// Stimmen Geld und Waren mit dem überein, was aufgeschrieben ist?
    pub fn balance(&self, s: &Stage) -> Vec<Flow> {
        let (p, h, c) = (&s.tables[PEOPLE], &s.tables[HOUSES], &s.tables[CARTS]);
        let sum = |t: &crate::Table, c: usize| t.each().map(|r| t.f(c)[r] as f64).sum::<f64>();
        let b = &self.books;
        let mut out = vec![Flow {
            name: "money".into(),
            have: b.money + sum(p, MONEY) + sum(h, CASH),
            should: b.flows.values().sum(),
        }];
        for (g, n) in self.list.goods.iter().enumerate() {
            let loaded = |r: &usize| c.u(GOOD)[*r] == g as u32 + 1 && [BRING, UNLOAD].contains(&c.u(TASK)[*r]);
            let on_carts: f64 = c.each().filter(loaded).map(|r| c.f(AMOUNT)[r] as f64).sum();
            out.push(Flow {
                name: n.clone(),
                have: sum(h, self.list.stock(g)) + on_carts,
                should: b.made[g] + b.from_out[g] - b.used[g] - b.eaten[g] - b.lost[g] - b.built[g] - b.to_out[g],
            });
        }
        out
    }
    /// Zahlen dieser Stunde für die Zeitreihen
    pub fn numbers(&self, s: &Stage) -> Vec<(String, f32)> {
        let b = &self.books;
        let (p, needs) = (&s.tables[PEOPLE], self.list.needs.len());
        let n = p.count().max(1) as f32;
        // Je Bedürfnis eine Summe, dahinter Kranke und Geld
        let parts = by_part(p.rows(), |rows| {
            let live = || rows.clone().filter(|r| p.is_live(*r));
            let sum = |c: usize| live().map(|r| p.f(c)[r] as f64).sum::<f64>();
            let sick = live().filter(|r| p.u(SICK)[*r] > 0).count() as f64;
            (0..needs).map(|k| sum(NEEDS + k)).chain([sick, sum(MONEY)]).collect::<Vec<_>>()
        });
        let sum = |k: usize| parts.iter().map(|v| v[k]).sum::<f64>() as f32;
        let mut v: Vec<(String, f32)> = [
            ("money", b.money as f32),
            ("mood", b.mood),
            ("idle", b.idle as f32),
            ("open", b.open as f32),
            ("beds", b.beds as f32),
            ("wage", b.wage),
            ("born", b.born as f32),
            ("died", b.died as f32),
            ("starved", b.starved as f32),
            ("arrived", b.came as f32),
            ("left", b.left as f32),
            ("sick", sum(needs)),
            ("purse", sum(needs + 1) / n),
            ("jam", self.traffic.jam.iter().copied().fold(0.0, f32::max)),
        ]
        .map(|(n, v)| (n.to_string(), v))
        .into();
        for (k, need) in self.list.needs.iter().enumerate() {
            v.push((format!("need.{}", need.name), sum(k) / n));
        }
        for (g, name) in self.list.goods.iter().enumerate() {
            v.push((format!("price.{name}"), b.prices[g]));
            v.push((format!("stock.{name}"), b.stock[g]));
            v.push((format!("made.{name}"), b.made[g] as f32));
            v.push((format!("used.{name}"), (b.used[g] + b.eaten[g]) as f32));
        }
        v
    }
}
