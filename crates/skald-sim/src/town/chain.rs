//! Von einer fehlenden Ware rückwärts durch die Betriebe bis zu dem, an dem es wirklich hängt. Gehört zu `stuck.rs`.
use super::{
    depot::Short,
    stuck::{Cause, many, more, plural},
    works::Need,
    *,
};

enum Link {
    /// Es liegt an einer anderen Ware
    On(usize, String),
    Ends(Cause),
}
/// `a, b and c`
pub(super) fn listed(v: &[String]) -> String {
    match v {
        [all @ .., last] if !all.is_empty() => format!("{} and {last}", all.join(", ")),
        _ => v.join(""),
    }
}
fn ends(why: impl Into<String>, help: impl Into<String>) -> Link {
    Link::Ends((why.into(), help.into()))
}
impl Town {
    /// Fehlt diesem Betrieb gerade diese Zutat?
    pub(super) fn waits_for(&self, s: &Stage, h: usize, g: usize) -> bool {
        let t = &s.tables[HOUSES];
        let Some(r) = (t.u(RECIPE)[h] as usize).checked_sub(1) else { return false };
        self.list.recipes[r].from.iter().any(|(f, n)| *f == g && t.f(self.list.stock(g))[h] < n * 0.2)
    }
    /// Die Glieder der Kette und was am letzten hilft
    pub(super) fn trace(&self, s: &Stage, mut g: usize) -> (Vec<String>, String) {
        let (mut seen, mut chain) = (vec![], vec![]);
        loop {
            seen.push(g);
            match self.link(s, g) {
                Link::On(next, why) if !seen.contains(&next) => {
                    chain.push(why);
                    g = next;
                }
                // Im Kreis: Einer braucht, was der andere erst daraus macht
                Link::On(next, why) => {
                    chain.push(why);
                    return (
                        chain,
                        format!("bring the first {} from outside with [trade] sells", self.list.goods[next]),
                    );
                }
                Link::Ends((why, help)) => {
                    chain.push(why);
                    return (chain, help);
                }
            }
        }
    }
    /// Warum gibt es von dieser Ware zu wenig?
    fn link(&self, s: &Stage, g: usize) -> Link {
        let (l, t, good) = (&self.list, &s.tables[HOUSES], &self.list.goods[g]);
        let miss = self.shortage(s, s.tables[PEOPLE].count() as f32);
        let kinds = (0..l.works.len()).filter(|k| l.works[*k].makes.contains(&g));
        let Some(kind) = kinds.max_by(|a, b| miss[*a].total_cmp(&miss[*b])) else {
            return if l.sells_out[g] > 0.0 {
                let most = self.desc.trade.as_ref().map_or(0.0, |t| t.most);
                ends(
                    format!("{good} only comes from outside, at most {most:.0} a day"),
                    "raise most in [trade], or add a building that makes it",
                )
            } else {
                ends(
                    format!("no kind of building makes {good}"),
                    "give one a recipe for it, or add it to [trade] sells",
                )
            };
        };
        let (lacks, name) = (miss[kind].ceil().max(1.0) as usize, &l.works[kind].name);
        let makers = self.makers[g].rows.iter().map(|h| *h as usize);
        let all: Vec<usize> = makers.filter(|h| t.is_live(*h) && self.works(s, *h).makes.contains(&g)).collect();
        let Some(first) = all.first() else {
            return ends(format!("nobody makes {good}"), format!("build {}", many(lacks, name)));
        };
        // Wie die Häuser heißen, um die es geht
        let same = all.iter().all(|h| t.u(KIND)[*h] == t.u(KIND)[*first]);
        let they = if same { plural(&self.works(s, *first).name) } else { format!("makers of {good}") };
        // Was mindestens die Hälfte betrifft, ist der Grund
        let half = |f: &dyn Fn(usize) -> bool| all.iter().filter(|h| f(**h)).count() * 2 >= all.len();
        let price = format!("a higher price of {good} or a lower wage in [people] would help");
        for f in (0..l.goods.len()).filter(|f| *f != g) {
            if !half(&|h| t.f(BUSY)[h] < 0.7 && self.waits_for(s, h, f)) {
                continue;
            }
            let h = all.iter().copied().find(|h| self.waits_for(s, *h, f)).unwrap_or(*first);
            let what = &l.goods[f];
            return match self.short_of(s, h, f) {
                Short::Money => ends(format!("the {they} cannot pay for {what}"), price),
                Short::Carts => ends(
                    format!("the {they} wait for {what} while every cart is busy"),
                    "more carts for those buildings or shorter ways between them would help",
                ),
                _ => Link::On(f, format!("the {they} wait for {what}")),
            };
        }
        if half(&|h| t.f(l.stock(g))[h] > self.works(s, h).store[g] * 0.9) {
            return ends(
                format!("the {good} lies in the full stores of the {they}"),
                "more shops that sell it or more carts would help",
            );
        }
        if half(&|h| t.u(BROKE)[h] > 0) {
            return ends(format!("the {they} have no money for wages"), price);
        }
        if half(&|h| t.u(SEG)[h] == 0 && !self.works(s, h).desc.far) {
            return ends(format!("the {they} stand at no street"), "connect them with a road");
        }
        if half(&|h| t.f(SERVED)[h] < 0.6) {
            let uses: Vec<String> = self.works(s, *first).uses.iter().map(|u| l.supplies[u.0].clone()).collect();
            let uses = listed(&uses);
            return ends(
                format!("the {they} get too little {uses}"),
                format!("build something that gives more {uses}"),
            );
        }
        let (has, posts) =
            all.iter().fold((0, 0), |(a, b), h| (a + t.u(STAFF)[*h], b + self.works(s, *h).desc.workers));
        if posts > 0 && has * 10 < posts * 6 {
            let help = if self.books.idle > posts - has {
                format!("{} people look for work and will find it within days", self.books.idle)
            } else {
                "homes for more people or fewer workshops of other kinds would help".into()
            };
            return ends(format!("only {has} of {posts} places in the {they} are filled"), help);
        }
        let why = match all.len() {
            1 => format!("the only {} works as much as it can", self.works(s, *first).name.replace('_', " ")),
            n => format!("all {n} {they} work as much as they can"),
        };
        ends(why, format!("build {}", more(lacks, name)))
    }
    /// Ein Bedürfnis nach Waren: Fehlt der Laden, das Geld oder die Ware?
    pub(super) fn not_sold(&self, s: &Stage, n: &Need) -> Cause {
        let (l, t, p) = (&self.list, &s.tables[HOUSES], &s.tables[PEOPLE]);
        // Jede davon genügt. Die, von der am meisten da ist, hilft am ehesten
        let Some(g) = n.goods.iter().copied().max_by(|a, b| self.books.stock[*a].total_cmp(&self.books.stock[*b]))
        else {
            return ("no goods are named for it".into(), "list some under goods".into());
        };
        let (good, count) = (&l.goods[g], p.count() as f32);
        let shops: Vec<usize> = self.shops[g].rows.iter().map(|h| *h as usize).filter(|h| t.is_live(*h)).collect();
        let sellers = l.works.iter().find(|w| w.sells.contains(&g));
        if shops.is_empty() {
            let help = sellers
                .map_or(format!("add {good} to the sells of a building"), |w| format!("build {}", many(1, &w.name)));
            return (format!("no building sells {good}"), help);
        }
        let there: f32 = shops.iter().map(|h| t.f(l.stock(g))[*h]).sum();
        let day = count * n.desc.amount;
        if there > day * 0.5 {
            let purse = p.each().map(|r| p.f(MONEY)[r]).sum::<f32>() / count;
            let price = self.books.prices[g];
            return if purse < price * n.desc.amount * 2.0 {
                let why = format!("they have {purse:.1} money each and {good} costs {price:.1}");
                (why, "more work, a higher wage or more help in [people] would let them buy it".into())
            } else {
                let name = sellers.map_or("shop".into(), |w| w.name.replace('_', " "));
                (format!("the {good} lies in shops they do not reach"), format!("build a {name} closer to the homes"))
            };
        }
        if self.books.stock[g] - there > day {
            let h = shops.iter().copied().min_by(|a, b| t.f(l.stock(g))[*a].total_cmp(&t.f(l.stock(g))[*b])).unwrap();
            let why = format!("the shops are out of {good}: {}", self.short_of(s, h, g));
            return (why, "more carts, or a shop closer to where it is made, would help".into());
        }
        let (why, help) = self.trace(s, g);
        (listed(&why), help)
    }
    /// Ein Bedürfnis nach einem Haus, in das man geht
    pub(super) fn no_seat(&self, s: &Stage, n: &Need) -> Cause {
        let (l, t) = (&self.list, &s.tables[HOUSES]);
        let kinds = (0..l.works.len()).filter(|k| l.works[*k].is_a(&n.desc.at));
        let miss = self.shortage(s, s.tables[PEOPLE].count() as f32);
        let Some(kind) = kinds.max_by(|a, b| miss[*a].total_cmp(&miss[*b])) else {
            return (format!("no kind of building is called {}", n.desc.at), "give one this tag".into());
        };
        let name = &l.works[kind].name;
        let lacks = miss[kind].ceil().max(1.0) as usize;
        let all: Vec<usize> = t.each().filter(|h| self.works(s, *h).is_a(&n.desc.at)).collect();
        if all.is_empty() {
            return (format!("there is no {}", name.replace('_', " ")), format!("build {}", many(lacks, name)));
        }
        if all.iter().all(|h| self.works(s, *h).desc.workers > 0 && t.u(STAFF)[*h] == 0) {
            return (format!("nobody works in the {}", plural(name)), "homes for more people would help".into());
        }
        if miss[kind] > 0.3 {
            return (format!("{} have too few seats", many(all.len(), name)), format!("build {}", more(lacks, name)));
        }
        let name = name.replace('_', " ");
        (
            "they find no time or no way there".into(),
            format!("longer open hours or a {name} closer to the homes would help"),
        )
    }
}
