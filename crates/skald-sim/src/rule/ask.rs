//! Fragen über ganze Tabellen: `count(people, hunger > 0.5)`, für Skripte, Zeitreihen und die Befehlszeile.
use super::{
    Compiler, N, Regs, Rows, Stage,
    parse::{Ex, parse},
    program::Reg,
};
use anyhow::{Context, Result, bail};
use skald_work::gather;

/// Eine übersetzte Frage
#[derive(Clone, Debug)]
pub struct Ask {
    pub table: usize,
    how: How,
    p: super::Program,
    value: Reg,
    when: Option<Reg>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    Count,
    Sum,
    Mean,
    Most,
    Least,
    Share,
}
const HOW: [(&str, How); 6] = [
    ("count", How::Count),
    ("sum", How::Sum),
    ("mean", How::Mean),
    ("most", How::Most),
    ("least", How::Least),
    ("share", How::Share),
];

impl Ask {
    /// `how`: count, sum, mean, most, least oder share. `value` fehlt bei count und share
    pub fn new(s: &Stage, how: &str, kind: &str, value: Option<&str>, when: Option<&str>) -> Result<Self> {
        let Some(h) = HOW.iter().find(|h| h.0 == how).map(|h| h.1) else {
            bail!("'{how}' is not a question. Known: {}", HOW.map(|h| h.0).join(", "));
        };
        let known = || s.tables.iter().map(|t| &t.name[..]).collect::<Vec<_>>().join(", ");
        let t = s.tables.iter().position(|t| t.name == kind);
        let table = t.with_context(|| format!("there is no kind '{kind}'. Known: {}", known()))?;
        let scope = s.scope(table);
        let mut c = Compiler::new(&scope, 77);
        let value = c.number(value.unwrap_or("1"))?;
        let when = when.map(|w| c.number(w)).transpose()?;
        Ok(Self { table, how: h, p: c.done(), value, when })
    }
    /// Aus einem Text wie `mean(people, mood, age < 16)`
    pub fn read(s: &Stage, text: &str) -> Result<Self> {
        let e = "write it like count(people, food < 0.2) or mean(people, mood)";
        let n = parse(text)?;
        let Ex::Call(how, args) = n.ex else { bail!("{e}") };
        let Some(Ex::Name(kind)) = args.first().map(|a| &a.ex) else { bail!("{e}") };
        // Die Teile zwischen den Kommas der äußeren Klammer, damit Fehler auf den Text zeigen
        let inner = text[n.at..].split_once('(').context(e)?.1;
        let (mut deep, mut parts) = (0, vec![String::new()]);
        for ch in inner.chars() {
            deep += (ch == '(') as i32 - (ch == ')') as i32;
            // Dahinter kann noch die Klammer um alles zugehen
            if deep < 0 {
                break;
            }
            if ch == ',' && deep == 0 { parts.push(String::new()) } else { parts.last_mut().unwrap().push(ch) }
        }
        let part = |i: usize| parts.get(i).map(|p| p.trim());
        if how == "count" || how == "share" {
            Self::new(s, &how, kind, None, part(1))
        } else {
            Self::new(s, &how, kind, Some(part(1).context(e)?), part(2))
        }
    }
    /// Antwort. `spot` muss für Umkreissuchen schon gelaufen sein, das erledigt [`Stage::ask`]
    fn answer(&self, s: &Stage) -> f64 {
        let (n, sum, lo, hi) = self
            .blocks(s, |g, rows, keep| {
                let v = &g.get(self.value).0;
                let mut r = (0u64, 0f64, f64::MAX, f64::MIN);
                for x in (0..rows.len()).filter(|k| keep(*k)).map(|k| v[k] as f64) {
                    r = (r.0 + 1, r.1 + x, r.2.min(x), r.3.max(x));
                }
                r
            })
            .into_iter()
            .fold((0, 0.0, f64::MAX, f64::MIN), |a, b| (a.0 + b.0, a.1 + b.1, a.2.min(b.2), a.3.max(b.3)));
        match self.how {
            How::Count => n as f64,
            How::Share => n as f64 / (s.tables[self.table].count() as f64).max(1.0),
            How::Sum => sum,
            How::Mean => sum / (n as f64).max(1.0),
            How::Most if n > 0 => hi,
            How::Least if n > 0 => lo,
            _ => 0.0,
        }
    }
    fn blocks<T: Send>(&self, s: &Stage, f: impl Fn(&Regs, Rows, &dyn Fn(usize) -> bool) -> T + Sync) -> Vec<T> {
        let (t, e) = (&s.tables[self.table], s.env(self.table, s.tick));
        let one = |g: &mut Regs, b: usize| {
            let rows = Rows::From(b * N, N.min(t.rows() - b * N));
            self.p.run(&e, rows, g);
            let keep = |k: usize| t.live()[b * N + k] != 0 && self.when.is_none_or(|w| g.get(w).0[k] != 0.0);
            f(g, rows, &keep)
        };
        gather(t.rows().div_ceil(N), 16, |some, out| {
            let mut g = Regs::default();
            out.extend(some.map(|b| one(&mut g, b)));
        })
    }
}
impl Stage {
    pub fn ask(&mut self, a: &Ask) -> f64 {
        self.look_around(&a.p);
        a.answer(self)
    }
    /// Der Wert einer einzelnen Zeile
    pub fn value(&self, a: &Ask, row: usize) -> f32 {
        let mut g = Regs::default();
        a.p.run(&self.env(a.table, self.tick), Rows::From(row, 1), &mut g);
        g.get(a.value).0[0]
    }
    /// Zeilen, für die die Bedingung gilt, höchstens `most`
    pub fn find(&mut self, a: &Ask, most: usize) -> Vec<usize> {
        self.look_around(&a.p);
        let hits = a.blocks(self, |_, rows, keep| {
            (0..rows.len()).filter(|k| keep(*k)).map(|k| rows.row(k)).collect::<Vec<_>>()
        });
        hits.into_iter().flatten().take(most).collect()
    }
    /// Der Wert für jede Zeile, 0 für leere
    pub fn values(&mut self, a: &Ask) -> Vec<f32> {
        self.look_around(&a.p);
        let all = a.blocks(self, |g, rows, keep| {
            (0..rows.len()).map(|k| if keep(k) { g.get(a.value).0[k] } else { 0.0 }).collect::<Vec<_>>()
        });
        all.concat()
    }
}
