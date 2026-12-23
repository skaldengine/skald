//! Die Seite, die nur zusieht: zieht ihre Tabellen nach dem, was kommt, und lässt die Uhr ein wenig später laufen als
//! dort. So steht der nächste Weg schon da, wenn jemand die Kreuzung erreicht.
use super::{
    BEHIND, DAMAGED, Head, LARGEST, Start, Wish,
    glide::Glides,
    part::{Of, Part, W_EDGE, W_SINCE, parts},
    shape,
};
use crate::{
    Sim, flow,
    save::pack::Body,
    series::Series,
    town::{TURNS, col::*},
};
use anyhow::{Context, Result, ensure};
use std::collections::HashMap;

/// Was ein Paket bewirkt hat
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    More,
    /// Alles, was vorher galt, ist vorbei
    Anew,
    /// Der Anfang fehlt: Der Server muss noch einmal alles schicken
    Lost,
}
#[derive(Default)]
pub struct Guest {
    parts: Vec<Part>,
    /// Er hat den Stand des Servers
    pub started: bool,
    /// Schritt, bei dem der Server jetzt etwa ist, und wo diese Seite steht
    there: f64,
    here: f64,
    /// Ein Stück Weg, das noch nicht begonnen hat, je Teil und Zeile
    later: HashMap<(usize, usize), Later>,
    /// Je eigene Art, die sich bewegt
    glides: Vec<(usize, Glides)>,
    /// So viele Werte der Zeitreihen gab es, ehe er kam
    cut: usize,
    /// Bitten, die noch zum Server müssen
    pub asks: Vec<Wish>,
    /// Abgelehnte: worum es ging und warum nicht
    pub refused: Vec<(String, String)>,
}
struct Later {
    due: u32,
    vals: Vec<u32>,
}
/// Eine Zeile, wie sie ankommt
struct Row {
    row: usize,
    /// Belegung und ob es sie gibt, nur in den vorderen Teilen
    own: Option<u32>,
    vals: Vec<u32>,
}
impl Guest {
    /// Ein Paket. Nach einem Fehler hilft nur noch [`Wish::Again`]
    pub fn hear(&mut self, s: &mut Sim, b: &[u8]) -> Result<Heard> {
        let mut body = Body::open(b, LARGEST)?;
        let n = u32::from_le_bytes(body.text(4)?.try_into()?) as usize;
        let head: Head = serde_json::from_slice(body.text(n)?).context(DAMAGED)?;
        let anew = head.start.is_some();
        if let Some(d) = &head.start {
            self.begin(s, d)?;
        }
        if !self.started {
            return Ok(Heard::Lost);
        }
        let done = self.take(s, head, &mut body);
        self.started = done.is_ok();
        done.map(|_| if anew { Heard::Anew } else { Heard::More })
    }
    fn begin(&mut self, s: &mut Sim, d: &Start) -> Result<()> {
        self.started = false;
        ensure!(d.shape == shape(s), "the server runs another version of this simulation");
        let moves = s.kinds.iter().filter(|k| k.mover.is_some());
        *self = Self {
            glides: moves.map(|k| (k.table, Glides::default())).collect(),
            asks: std::mem::take(&mut self.asks),
            parts: parts(s),
            started: true,
            ..Self::default()
        };
        s.stage.seed = d.seed;
        s.stage.tables[1..].iter_mut().for_each(|t| t.restore(vec![], vec![], vec![]));
        s.stage.spotted.fill(u32::MAX);
        s.orders.clear();
        s.events.clear();
        s.series = Series::default();
        if let Some(t) = &mut s.town {
            t.blank(&mut s.stage, &s.clock);
        }
        Ok(())
    }
    fn take(&mut self, s: &mut Sim, head: Head, body: &mut Body) -> Result<()> {
        ensure!(head.speed.is_finite(), DAMAGED);
        (s.clock.speed, s.clock.paused) = (head.speed.clamp(0.0, 1000.0), head.paused);
        let (first, off) = (head.start.is_some(), head.tick as f64 - self.there);
        // Pakete schwanken: Eine kleine Abweichung wird nur nach und nach geglaubt
        let far = first || head.paused || off.abs() > 8.0 + pace(s) * 2.0;
        self.there += off * if far { 1.0 } else { 0.2 };
        if first {
            self.here = self.aim(s).max(0.0);
            self.tick(s);
        }
        if let Some(p) = head.params {
            s.stage.params.iter_mut().zip(p).for_each(|(p, v)| p.1 = v);
        }
        if let Some(t) = head.series {
            s.series.follow(t, &mut self.cut);
        }
        if let Some(t) = head.town {
            t.take(s)?;
        }
        let known = s.stage.tables.len();
        s.events.extend(head.events.into_iter().filter(|e| e.table < known));
        self.refused.extend(head.refused);
        let mut new = first;
        for (k, n) in head.lots {
            let p = self.parts.get(k as usize).context(DAMAGED)?.clone();
            let some = read(s, &p, n as usize, body)?;
            let mut other = false;
            for r in some {
                other |= self.put(s, k as usize, &p, r, head.tick);
            }
            new |= other;
            if let (Some(HOUSES), Some(t)) = (p.table(), &mut s.town) {
                if other {
                    t.relist(&mut s.stage, &s.clock);
                }
                t.find_fires(&s.stage);
            }
        }
        if let (true, Some(t)) = (new, &mut s.town) {
            t.glance(&mut s.stage, &s.clock, None);
        }
        Ok(())
    }
    /// Eine Zeile einordnen. `true`: Dort ist jetzt etwas anderes als vorher
    fn put(&mut self, s: &mut Sim, k: usize, p: &Part, r: Row, there: u32) -> bool {
        let row = r.row;
        let Some((own, t)) = r.own.zip(p.table()) else {
            if p.is_live(s, row) {
                set(s, p, row, &r.vals);
            }
            return false;
        };
        let (turn, live) = (((own >> 1) as u16 & 1023).max(1), own & 1 == 1);
        let glide = self.glides.iter().position(|g| g.0 == t);
        let known = row < s.stage.tables[t].rows();
        if live && known && p.is_live(s, row) && s.stage.tables[t].id(row).turn() == turn {
            match glide {
                Some(g) => self.glides[g].1.aim(row, p.place(&r.vals), there, s.clock.tick),
                None if p.way => self.wait(s, k, p, r, there),
                None => set(s, p, row, &r.vals),
            }
            return false;
        }
        self.later.remove(&(k, row));
        if let (true, true, Some(town)) = (known, p.way, &mut s.town) {
            town.strike(&s.stage, t, row);
        }
        let new = s.stage.tables[t].claim(row, turn, live);
        if live {
            set(s, p, row, &r.vals);
        }
        if let Some(g) = glide {
            self.glides[g].1.forget(row);
            let (at, heading) = p.place(&r.vals);
            s.stage.tables[t].put(row, at, heading);
        }
        new
    }
    /// Ein neues Stück Weg gilt erst, wenn es auch hier so weit ist
    fn wait(&mut self, s: &mut Sim, k: usize, p: &Part, r: Row, there: u32) {
        if let Some(l) = self.later.remove(&(k, r.row)) {
            set(s, p, r.row, &l.vals);
        }
        let Some(t) = p.table().map(|t| &s.stage.tables[t]) else { return };
        let due = match (r.vals[W_EDGE], t.u(EDGE)[r.row]) {
            // In einem Haus und dort geblieben
            (0, 0) => 0,
            (0, _) => t.u(UNTIL)[r.row],
            _ => r.vals[W_SINCE],
        };
        // Beim Server ist es schon geschehen, später als dort wird es hier nie
        let due = due.min(there);
        if due <= s.clock.tick {
            set(s, p, r.row, &r.vals);
        } else {
            self.later.insert((k, r.row), Later { due, vals: r.vals });
        }
    }
    /// Wo diese Seite sein möchte
    fn aim(&self, s: &Sim) -> f64 {
        self.there - pace(s) * BEHIND as f64
    }
    fn tick(&self, s: &mut Sim) {
        // Ein Hauch mehr: Was gerechnet fast der nächste Schritt ist, ist er auch
        let here = self.here + 1e-6;
        let left = here.fract() as f32 * s.stage.tick;
        s.clock.restore(here as u32, [s.clock.speed, s.clock.paused as u32 as f32, left]);
        s.stage.now = s.clock.now();
    }
    /// Ein Bild weiter. Gibt zurück, wie viele Schritte das waren
    pub fn advance(&mut self, s: &mut Sim, dt: f32) -> u32 {
        if !self.started {
            return 0;
        }
        let (pace, dt, old) = (pace(s), dt as f64, s.clock.tick);
        self.there += pace * dt;
        let off = self.aim(s) - self.here;
        self.here += if off.abs() > 4.0 + pace * 3.0 {
            off
        } else if pace == 0.0 {
            // Angehalten: den letzten Rest noch gehen
            off.clamp(0.0, dt * 4.0)
        } else {
            pace * dt * (1.0 + (off / (1.0 + pace)).clamp(-0.3, 0.3))
        };
        self.here = self.here.max(0.0);
        self.tick(s);
        let (now, n) = (s.clock.tick, s.clock.tick.saturating_sub(old));
        if now == old {
            // Angehalten: Wer noch unterwegs ist, kommt trotzdem an
            if pace == 0.0 {
                self.glides.iter_mut().for_each(|(t, g)| g.step(&mut s.stage.tables[*t], 1));
            }
            return 0;
        }
        let due: Vec<(usize, usize)> = self.later.iter().filter(|l| l.1.due <= now).map(|l| *l.0).collect();
        for key in due {
            if let (Some(l), Some(p)) = (self.later.remove(&key), self.parts.get(key.0)) {
                set(s, p, key.1, &l.vals);
            }
        }
        let dt = s.stage.tick * n as f32;
        for k in &s.kinds {
            flow::age(&mut s.stage.tables[k.table], dt);
        }
        for (t, g) in &mut self.glides {
            g.step(&mut s.stage.tables[*t], n);
        }
        if let Some(t) = &mut s.town {
            if n == 0 || n as usize >= TURNS {
                t.glance(&mut s.stage, &s.clock, None);
            } else {
                (0..n).for_each(|k| t.glance(&mut s.stage, &s.clock, Some((now - k) as usize % TURNS)));
            }
        }
        n
    }
    /// Der Server ist weg: Ab jetzt rechnet diese Seite, mit dem, was sie weiß
    pub fn take_over(mut self, s: &mut Sim) {
        for ((k, row), l) in std::mem::take(&mut self.later) {
            set(s, &self.parts[k], row, &l.vals);
        }
        s.stage.tables[1..].iter_mut().for_each(|t| t.refree());
        s.aim_all();
        if let Some(t) = &mut s.town {
            t.go_on_alone(&mut s.stage, &s.clock);
            t.glance(&mut s.stage, &s.clock, None);
        }
    }
}
/// Schritte je Sekunde beim Server
fn pace(s: &Sim) -> f64 {
    if s.clock.paused { 0.0 } else { s.clock.speed as f64 / s.stage.tick as f64 }
}
/// Die Zeilen eines Teils. Keine liegt außerhalb
fn read(s: &Sim, p: &Part, n: usize, body: &mut Body) -> Result<Vec<Row>> {
    let steps = body.column(n)?;
    let own = if p.is_first() { body.column(n)? } else { vec![] };
    let cols = (0..p.len()).map(|_| body.column(n)).collect::<Result<Vec<_>>>()?;
    let most = match p.of {
        Of::Rows { table, first: true } => s.stage.tables[table].most.min(crate::table::MOST),
        _ => p.rows(s),
    };
    let mut row = 0_usize;
    let one = |i: usize| {
        row = row.saturating_add(steps[i] as usize);
        ensure!(row < most, DAMAGED);
        Ok(Row { row, own: own.get(i).copied(), vals: cols.iter().map(|c| c[i]).collect() })
    };
    (0..n).map(one).collect()
}
/// Schreiben und in den Listen der Stadt umhängen
fn set(s: &mut Sim, p: &Part, row: usize, vals: &[u32]) {
    let list = p.table().filter(|_| p.lists());
    if let (Some(t), Some(town)) = (list, &mut s.town) {
        town.strike(&s.stage, t, row);
    }
    vals.iter().enumerate().for_each(|(k, v)| p.write(s, k, row, *v));
    if let (Some(t), Some(town)) = (list, &mut s.town) {
        town.mirror_in(&s.stage, t, row);
    }
}
