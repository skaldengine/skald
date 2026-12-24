//! Woran hakt es gerade am meisten? Ein Satz: der Engpass, seine Ursache und was helfen würde. Für die Befehlszeile,
//! Agenten und Spiele. Rechnet nur, wenn jemand fragt.
use super::{chain::listed, *};
use crate::table::AGE;
use std::fmt;

/// Ab diesem Mittel fehlt den Leuten nichts Nennenswertes
const ENOUGH: f32 = 0.4;

#[derive(Clone, Debug, PartialEq)]
pub struct Stuck {
    /// 0 = kaum der Rede wert, 1 = daran geht alles zugrunde
    pub much: f32,
    pub what: String,
    pub why: String,
    pub help: String,
}
impl fmt::Display for Stuck {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} because {}: {}", self.what, self.why, self.help)
    }
}
/// Ursache und Vorschlag
pub(super) type Cause = (String, String);

fn stuck(much: f32, what: String, (why, help): Cause) -> Option<Stuck> {
    (much > 0.0).then_some(Stuck { much, what, why, help })
}
/// `3 bakeries`, `1 mill`
pub(super) fn many(n: usize, name: &str) -> String {
    format!("{n} {}", if n == 1 { name.replace('_', " ") } else { plural(name) })
}
/// `3 more bakeries`, `1 more mill`
pub(super) fn more(n: usize, name: &str) -> String {
    format!("{n} more {}", if n == 1 { name.replace('_', " ") } else { plural(name) })
}
pub(super) fn plural(name: &str) -> String {
    let n = name.replace('_', " ");
    let ends = |e: &[&str]| e.iter().any(|e| n.ends_with(e));
    match n.strip_suffix('y') {
        Some(stem) if !ends(&["ay", "ey", "oy", "uy"]) => format!("{stem}ies"),
        _ if ends(&["s", "x", "ch", "sh"]) => format!("{n}es"),
        _ => format!("{n}s"),
    }
}
impl Town {
    /// Das Schlimmste zuerst. `None` = nichts hält diese Stadt auf
    pub fn stuck(&self, s: &Stage) -> Option<Stuck> {
        if s.tables[PEOPLE].count() == 0 {
            let help = "build homes beside a street, or set start in [people]".into();
            return stuck(1.0, "Nothing happens".into(), ("nobody lives here".into(), help));
        }
        let all = [
            self.lacking(s),
            self.standing_still(s),
            self.homes(s),
            self.empty_posts(s),
            self.jobless(s),
            self.poor_town(),
            self.jammed(),
        ];
        all.into_iter().flatten().max_by(|a, b| a.much.total_cmp(&b.much))
    }
    /// Das Bedürfnis, das am schlechtesten gestillt wird
    fn lacking(&self, s: &Stage) -> Option<Stuck> {
        let t = &s.tables[PEOPLE];
        let mean = |k: usize, n: &works::Need| {
            let has = |r: &usize| (n.desc.from..n.desc.until).contains(&t.f(AGE)[*r]);
            let (sum, all) = t.each().filter(has).fold((0.0, 0u32), |(sum, all), r| (sum + t.f(NEEDS + k)[r], all + 1));
            if all == 0 { 1.0 } else { sum / all as f32 }
        };
        let much = |k: usize, n: &works::Need| {
            let weight = if n.desc.deadly > 0.0 { 1.0 } else { 0.6 * n.desc.weight.clamp(0.3, 1.0) };
            ((ENOUGH - mean(k, n)) / ENOUGH * weight).max(self.running_out(s, n))
        };
        let all = self.list.needs.iter().enumerate().map(|(k, n)| (much(k, n), k, n));
        let (much, k, n) = all.max_by(|a, b| a.0.total_cmp(&b.0)).filter(|w| w.0 > 0.0)?;
        let cause = if n.goods.is_empty() { self.no_seat(s, n) } else { self.not_sold(s, n) };
        let mean = mean(k, n);
        let what = if mean < ENOUGH { "People lack" } else { "People will soon lack" };
        stuck(much, format!("{what} {} ({:.0} % on average)", n.name, mean * 100.0), cause)
    }
    /// Lebenswichtiges geht aus: Nichts liegt mehr da, und was entsteht, reicht nicht. Wer das erst am Hunger merkt,
    /// merkt es zu spät, denn eine Mühle steht nicht an einem Tag
    fn running_out(&self, s: &Stage, n: &works::Need) -> f32 {
        let l = &self.list;
        // Was von draußen kommt, liegt oft nicht lange
        if n.goods.is_empty() || n.desc.deadly <= 0.0 || n.goods.iter().any(|g| l.sells_out[*g] > 0.0) {
            return 0.0;
        }
        let (t, p) = (&s.tables[HOUSES], &s.tables[PEOPLE]);
        let who = p.each().filter(|r| (n.desc.from..n.desc.until).contains(&p.f(AGE)[*r])).count();
        let day = who as f32 * n.desc.amount;
        // Was die Leute schon zu Hause haben, zählt nicht: Es täuscht über leere Läden hinweg, bis alle zugleich hungern
        let shops: Vec<usize> = t.each().filter(|h| self.works(s, *h).trades()).collect();
        let left: f32 = n.goods.iter().map(|g| shops.iter().map(|h| t.f(l.stock(*g))[*h]).sum::<f32>()).sum();
        let pace: f32 = n.goods.iter().map(|g| self.pace(s, *g)).sum();
        if day <= 0.0 || left > day * 0.25 || pace > day * 0.6 { 0.0 } else { 0.9 * (1.0 - pace / day) }
    }
    /// Was davon gerade an einem Tag entsteht
    fn pace(&self, s: &Stage, g: usize) -> f32 {
        let t = &s.tables[HOUSES];
        let one = |h: usize| {
            let r = &self.list.recipes[(t.u(RECIPE)[h] as usize).checked_sub(1)?];
            let n = r.makes.iter().find(|m| m.0 == g)?.1 / r.hours;
            // `BUSY` ist ein Mittel über Stunden. Wem gerade eine Zutat ausging, der hat nur noch zu tun gehabt
            if r.from.iter().any(|f| self.waits_for(s, h, f.0)) {
                return None;
            }
            let posts = self.works(s, h).desc.workers;
            let hands = if posts == 0 { 1.0 } else { t.u(STAFF)[h] as f32 / posts as f32 };
            Some(n * zone::HOURS * t.f(BUSY)[h] * hands.min(1.0))
        };
        t.each().filter_map(one).sum()
    }
    /// Betriebe, die auf eine Zutat warten
    fn standing_still(&self, s: &Stage) -> Option<Stuck> {
        let t = &s.tables[HOUSES];
        let shops: Vec<usize> = t.each().filter(|h| t.u(RECIPE)[*h] > 0).collect();
        let waits = |g: usize| shops.iter().filter(|h| t.f(BUSY)[**h] < 0.5 && self.waits_for(s, **h, g)).count();
        let (n, g) = (0..self.list.goods.len()).map(|g| (waits(g), g)).max_by_key(|w| w.0).filter(|w| w.0 > 0)?;
        let (mut why, help) = self.trace(s, g);
        why.insert(0, format!("they wait for {}", self.list.goods[g]));
        let share = n as f32 / shops.len() as f32;
        stuck(share * 0.5, format!("{n} of {} stand still", many(shops.len(), "workshop")), (listed(&why), help))
    }
    fn homes(&self, s: &Stage) -> Option<Stuck> {
        let (t, count) = (&s.tables[HOUSES], s.tables[PEOPLE].count());
        let beds: u32 = t.each().map(|h| self.free_beds(s, h)).sum();
        let lost = s.tables[PEOPLE].each().filter(|r| self.house(s, PEOPLE, *r, HOME).is_none()).count();
        if beds as usize > count / 100 {
            return None;
        }
        let help = self.more_homes(s, count as f32 * 0.05 + 6.0);
        let cause = ("every bed is taken".to_string(), help);
        if lost * 50 > count {
            return stuck(0.35 + lost as f32 / count as f32, format!("{lost} people have no home"), cause);
        }
        let come = self.people.arrive > 0.0 && self.books.mood > 0.45;
        stuck(if come { 0.25 } else { 0.0 }, "Nobody can move in".into(), cause)
    }
    /// Der Vorschlag, der Betten für so viele mehr schafft
    fn more_homes(&self, s: &Stage, people: f32) -> String {
        let all = self.list.works.iter().filter(|w| w.desc.homes > 0 && w.desc.workers == 0);
        let Some(w) = all.min_by(|a, b| a.desc.cost.money().total_cmp(&b.desc.cost.money())) else {
            return "give a building homes".into();
        };
        let free: u32 = s.tables[HOUSES].each().map(|h| self.free_beds(s, h)).sum();
        let n = ((people - free as f32) / w.desc.homes as f32).ceil().max(1.0);
        format!("{} would make room", more(n as usize, &w.name))
    }
    fn empty_posts(&self, s: &Stage) -> Option<Stuck> {
        let (open, idle) = (self.books.open, self.books.idle);
        let count = s.tables[PEOPLE].count() as f32;
        let share = (open as f32 - idle as f32) / count;
        if share < 0.08 {
            return None;
        }
        let free: u32 = s.tables[HOUSES].each().map(|h| self.free_beds(s, h)).sum();
        let lack = open - idle;
        let help = if free > lack {
            format!(
                "there are beds enough, but people only come where it is good to live (mood {:.2})",
                self.books.mood
            )
        } else {
            self.more_homes(s, lack as f32)
        };
        let why = if idle == 0 { "nobody looks for work".into() } else { format!("only {idle} people look for work") };
        stuck((share * 2.0).min(0.6), format!("{open} places of work are empty"), (why, help))
    }
    fn jobless(&self, s: &Stage) -> Option<Stuck> {
        let (open, idle) = (self.books.open, self.books.idle);
        let share = (idle as f32 - open as f32) / s.tables[PEOPLE].count() as f32;
        if share < 0.08 {
            return None;
        }
        let help = match self.best_business() {
            Some((gain, k)) if gain > self.books.wage => {
                let w = &self.list.works[k];
                let all = (idle - open).div_ceil(w.desc.workers.max(1));
                // Mehr, als die Stadt davon braucht, nähmen einander die Arbeit weg
                let need = self.shortage(s, s.tables[PEOPLE].count() as f32)[k].ceil().max(1.0) as u32;
                let whom = if need < all { "some of them" } else { "them" };
                format!("{} would hire {whom} and earn their wages", more(need.min(all) as usize, &w.name))
            }
            _ => "no workshop earns its wages now, so sell goods outside with [trade] buys or let fewer people come"
                .into(),
        };
        let why =
            if open == 0 { "every place of work is taken".into() } else { format!("only {open} places are open") };
        stuck((share * 1.5).min(0.6), format!("{idle} people have no work"), (why, help))
    }
    fn poor_town(&self) -> Option<Stuck> {
        let b = &self.books;
        let spends = b.reserve > 0.0 || self.people.help > 0.0;
        if !spends || b.money > (b.reserve * 0.3) as f64 {
            return None;
        }
        let worst = b.today.iter().min_by(|a, b| a.1.total_cmp(b.1)).filter(|w| *w.1 < 0.0);
        let why = worst.map_or("it takes in too little".into(), |(n, v)| {
            format!("most of it went into {n}, {:.0} since midnight", -v)
        });
        let help = "raise tax or lower help in [people], or close a public building".into();
        stuck(0.45, format!("The town cannot pay its people ({:.0} left)", b.money), (why, help))
    }
    fn jammed(&self) -> Option<Stuck> {
        let (e, j) = self.traffic.jam.iter().copied().enumerate().max_by(|a, b| a.1.total_cmp(&b.1))?;
        if j < 10.0 || e / 2 >= self.roads.segs.len() {
            return None;
        }
        let at = self.roads.segs[e / 2].curve.look(self.roads.len(e as u32 / 2) * 0.5).0;
        let what = format!("Carts wait {j:.0} s on the street near {:.0}, {:.0}", at.x, at.y);
        let help = "a second way around it or a road with more lanes would help".into();
        stuck((j / 60.0).min(0.5), what, ("more of them want through than it holds".into(), help))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_have_a_plural() {
        let all =
            [("bakery", "2 bakeries"), ("brush", "2 brushes"), ("corn_mill", "2 corn mills"), ("quay", "2 quays")];
        all.iter().for_each(|(one, two)| assert_eq!(many(2, one), *two));
        assert_eq!(many(1, "corn_mill"), "1 corn mill");
    }
}
