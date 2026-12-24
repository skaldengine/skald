//! Die Seite, die rechnet: merkt sich, was sich wann geändert hat und wer es schon weiß.
use super::{
    Head, Start,
    news::Watch,
    part::{Part, parts},
    shape,
};
use crate::{
    Happening, Sim,
    save::pack::{Raw, pack},
};
use anyhow::Result;
use glam::Vec2;
use skald_work::{chunks, gather};
use std::collections::BTreeMap;

/// Mehr Ereignisse holt niemand nach
const EVENTS: usize = 256;
/// Länger als so viele Pakete zu warten macht nicht noch dringender
const PATIENCE: u32 = 60;
/// So viel mehr darf es sein, bis jemand einmal alles hatte
const LEVEL: f32 = 4.0;

/// Wer etwas wissen will
#[derive(Clone, Copy, Debug)]
pub struct Viewer {
    pub seat: usize,
    /// Wo er hinsieht. `None`: überall gleich
    pub eye: Option<Vec2>,
    /// So viel darf dieses Paket etwa wiegen
    pub bytes: usize,
}
/// Zu jeder Zeile: Fingerabdruck und das Paket, seit dem er gilt
type Marks = Vec<(u32, u32)>;

pub struct Host {
    parts: Vec<Part>,
    /// Der Teil, der sagt, ob es die Zeilen von diesem gibt
    lead: Vec<Option<usize>>,
    marks: Vec<Marks>,
    /// Belegung jeder Zeile und seit wann, nur für die vorderen Teile
    born: Vec<Marks>,
    frame: u32,
    town: Watch,
    params: (Vec<f32>, u32),
    views: BTreeMap<usize, View>,
    /// Ab diesem Abstand zählt etwas nur noch halb
    near: f32,
}
#[derive(Default)]
struct View {
    /// Je Teil und Zeile: das Paket, in dem sie zuletzt vorkam, 0 = nie
    sent: Vec<Vec<u32>>,
    last: u32,
    series: Option<(u32, usize)>,
    events: Vec<Happening>,
    refused: Vec<(String, String)>,
    /// Wie viel schwerer als geschätzt die Zeilen sind
    heavy: f32,
    /// Er hatte schon einmal alles
    level: bool,
}
/// Eine Zeile, die mitwill: wie dringend, welcher Teil, welche
type Want = (f32, u32, u32);

impl Host {
    pub fn new(s: &Sim, near: f32) -> Self {
        let parts = parts(s);
        let first = |p: &Part| parts.iter().position(|o| o.is_first() && o.table() == p.table());
        Self {
            lead: parts.iter().map(|p| p.table().and_then(|_| first(p))).collect(),
            marks: vec![vec![]; parts.len()],
            born: vec![vec![]; parts.len()],
            frame: 0,
            town: Watch::default(),
            params: Default::default(),
            views: BTreeMap::new(),
            near: near.max(1.0),
            parts,
        }
    }
    /// Einmal vor den Paketen dieser Runde: Was ist anders als vorhin?
    pub fn look(&mut self, s: &Sim) {
        self.frame += 1;
        let f = self.frame;
        for (k, p) in self.parts.iter().enumerate() {
            let (n, m) = (p.rows(s), &mut self.marks[k]);
            // Nicht alles jedes Mal, aber nie etwas, das noch keinen Fingerabdruck hat
            if (f + k as u32) % p.every != 0 && m.len() == n {
                continue;
            }
            m.resize(n, (0, 0));
            chunks(m, 4096, 1, |c, some| {
                for (i, m) in some.iter_mut().enumerate() {
                    let h = p.hash(s, c * 4096 + i);
                    if m.1 == 0 || m.0 != h {
                        *m = (h, f);
                    }
                }
            });
            if p.is_first() {
                let b = &mut self.born[k];
                b.resize(n, (0, 0));
                for (row, b) in b.iter_mut().enumerate() {
                    let own = p.own(s, row);
                    if b.1 == 0 || b.0 != own {
                        *b = (own, f);
                    }
                }
            }
        }
        if let Some(t) = &s.town {
            self.town.look(t, f, f % 5 == 0);
        }
        let now = || s.stage.params.iter().map(|p| p.1);
        if self.params.1 == 0 || !self.params.0.iter().copied().eq(now()) {
            self.params = (now().collect(), f);
        }
    }
    /// Was geschah, erfahren alle, die schon dabei sind
    pub fn note(&mut self, all: &[Happening]) {
        // Was keine Zahl ist, stünde als null im Paket, und das könnte drüben niemand lesen
        let real = |v: f32| if v.is_finite() { v } else { 0.0 };
        let sound = |h: &Happening| Happening { x: real(h.x), z: real(h.z), count: real(h.count), ..h.clone() };
        for v in self.views.values_mut() {
            let room = EVENTS.saturating_sub(v.events.len());
            v.events.extend(all.iter().take(room).map(sound));
        }
    }
    /// Eine Bitte dieses Gastes ging nicht
    pub fn refuse(&mut self, seat: usize, what: &str, why: String) {
        if let Some(v) = self.views.get_mut(&seat).filter(|v| v.refused.len() < 32) {
            v.refused.push((what.into(), why));
        }
    }
    /// Er ist weg oder fängt von vorn an
    pub fn forget(&mut self, seat: usize) {
        self.views.remove(&seat);
    }
    /// Alles, was dieser jetzt erfahren soll
    pub fn pack(&mut self, s: &Sim, to: Viewer) -> Result<Vec<u8>> {
        let f = self.frame;
        let mut v = self.views.remove(&to.seat).unwrap_or_else(|| View { heavy: 1.0, ..View::default() });
        let start = (v.last == 0).then(|| Start { seed: s.stage.seed, shape: shape(s) });
        let tail = s.series.tail(v.series);
        v.series = Some((s.series.hours(), s.series.len));
        let mut head = Head {
            tick: s.clock.tick,
            speed: s.clock.speed,
            paused: s.clock.paused,
            start,
            town: s.town.as_ref().and_then(|t| self.town.news(t, v.last)),
            // In den Büchern ändert sich immer etwas, aber niemand liest sie jedes Mal
            factory: s.factory.as_ref().filter(|_| v.last == 0 || f % 5 == 0).map(|f| f.books.clone()),
            params: (self.params.1 > v.last).then(|| self.params.0.clone()),
            series: tail,
            events: std::mem::take(&mut v.events),
            refused: std::mem::take(&mut v.refused),
            lots: vec![],
        };
        v.sent.resize(self.parts.len(), vec![]);
        for (k, p) in self.parts.iter().enumerate() {
            v.sent[k].resize(p.rows(s), 0);
        }
        let (mut rows, whole) = self.choose(s, &v, &to);
        v.level |= whole;
        rows.sort_unstable();
        let mut cols: Vec<Vec<u32>> = vec![];
        for some in rows.chunk_by(|a, b| a.0 == b.0) {
            let k = some[0].0 as usize;
            let p = &self.parts[k];
            head.lots.push((k as u16, some.len() as u32));
            let mut last = 0;
            cols.push(some.iter().map(|r| r.1 - std::mem::replace(&mut last, r.1)).collect());
            if p.is_first() {
                cols.push(some.iter().map(|r| p.own(s, r.1 as usize)).collect());
            }
            cols.extend((0..p.len()).map(|c| some.iter().map(|r| p.read(s, c, r.1 as usize)).collect::<Vec<u32>>()));
            some.iter().for_each(|r| v.sent[k][r.1 as usize] = f);
        }
        let head = serde_json::to_vec(&head)?;
        let size = (head.len() as u32).to_le_bytes();
        let mut all = vec![Raw::Text(&size), Raw::Text(&head)];
        all.extend(cols.iter().map(|c| Raw::Word(c)));
        let b = pack(&all)?;
        let guess: f32 = rows.iter().map(|r| self.parts[r.0 as usize].cost()).sum();
        if guess > 500.0 {
            // Der Kopf ist Text und schrumpft auf etwa ein Viertel
            let real = (b.len().saturating_sub(head.len() / 4) as f32 / guess).clamp(0.05, 4.0);
            v.heavy += (real - v.heavy) * 0.3;
        }
        v.last = f;
        self.views.insert(to.seat, v);
        Ok(b)
    }
    /// Teil und Zeile des Dringendsten, bis es schwer genug ist. `true`: Mehr war nicht
    fn choose(&self, s: &Sim, v: &View, to: &Viewer) -> (Vec<(u32, u32)>, bool) {
        let mut all: Vec<Want> = vec![];
        for (k, p) in self.parts.iter().enumerate() {
            let (marks, sent) = (&self.marks[k], &v.sent[k]);
            let lead = self.lead[k].filter(|l| *l != k).map(|l| (&self.born[l], &v.sent[l]));
            let one = |row: usize| -> Option<Want> {
                if marks[row].1 <= sent[row] {
                    return None;
                }
                let there = p.is_live(s, row);
                let good = match lead {
                    // Solange er nicht weiß, dass es sie gibt: Damit kommt dann auch alles andere
                    Some((born, known)) => there && known[row] >= born[row].1,
                    None => there || sent[row] > 0,
                };
                let wait = (self.frame - sent[row]).min(PATIENCE) as f32;
                let far = to.eye.map_or(0.0, |e| e.distance(p.at(s, row)) / self.near);
                good.then_some((p.weight * wait / (1.0 + far * far), k as u32, row as u32))
            };
            all.extend(gather(marks.len(), 4096, |some, out| out.extend(some.filter_map(&one))));
        }
        let bytes = to.bytes as f32 * if v.level { 1.0 } else { LEVEL };
        // So viele passten auch von den leichtesten nicht hinein: Der Rest muss nicht sortiert werden
        let most = bytes as usize / 2 + 64;
        let by = |a: &Want, b: &Want| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2)));
        let whole = all.len() <= most;
        if !whole {
            all.select_nth_unstable_by(most, by);
            all.truncate(most);
        }
        all.sort_unstable_by(by);
        let (mut out, mut left) = (vec![], bytes);
        for (_, k, row) in all {
            if left <= 0.0 {
                return (out, false);
            }
            let (i, r) = (k as usize, row as usize);
            let p = &self.parts[i];
            let new = p.is_first() && p.is_live(s, r) && v.sent[i][r] < self.born[i][r].1;
            let also = (0..self.parts.len()).filter(|o| new && *o != i && self.lead[*o] == Some(i));
            for o in std::iter::once(i).chain(also) {
                left -= self.parts[o].cost() * v.heavy;
                out.push((o as u32, row));
            }
        }
        (out, whole)
    }
}
