//! Viele Bilder zusammenzählen: je Abschnitt Mittel, längstes Bild und Speicher.
use crate::{Measured, Part, Series, Times};
use std::collections::{BTreeMap, VecDeque};

/// Ein Abschnitt über alle gezählten Bilder
#[derive(Clone, Debug)]
pub struct Row {
    pub name: &'static str,
    pub depth: usize,
    /// Mittel je Bild in ms, auch über Bilder, in denen er fehlte
    pub ms: f32,
    pub own_ms: f32,
    pub helped_ms: f32,
    /// Im teuersten Bild
    pub longest_ms: f32,
    pub calls: f32,
    pub allocs: f32,
    pub kb: f32,
}
struct Sum {
    name: &'static str,
    depth: usize,
    /// Zeile, in der er steckt
    up: usize,
    ms: f64,
    own: f64,
    helped: f64,
    longest: f32,
    calls: u64,
    allocs: u64,
    bytes: u64,
}
#[derive(Default)]
pub struct Tally {
    rows: Vec<Sum>,
    /// Dauer jedes ganzen Bildes
    pub whole: Series,
    /// Weg zur laufenden Zeile, bleibt liegen, damit nichts angefordert wird
    way: Vec<usize>,
}
impl Tally {
    pub fn add(&mut self, parts: &[Part]) {
        let Some(first) = parts.first() else { return };
        self.whole.push(first.ms);
        self.way.clear();
        for p in parts {
            self.way.truncate(p.depth);
            let up = self.way.last().copied().unwrap_or(usize::MAX);
            let k = match self.rows.iter().position(|r| r.up == up && r.name == p.name) {
                Some(k) => k,
                None => {
                    let (ms, own, helped, longest, calls, allocs, bytes) = (0.0, 0.0, 0.0, 0.0, 0, 0, 0);
                    let (name, depth) = (p.name, p.depth);
                    self.rows.push(Sum { name, depth, up, ms, own, helped, longest, calls, allocs, bytes });
                    self.rows.len() - 1
                }
            };
            self.way.push(k);
            let r = &mut self.rows[k];
            r.ms += p.ms as f64;
            r.own += p.own_ms as f64;
            r.helped += p.helped_ms as f64;
            r.longest = r.longest.max(p.ms);
            r.calls += p.calls as u64;
            r.allocs += p.allocs as u64;
            r.bytes += p.bytes;
        }
    }
    pub fn frames(&self) -> usize {
        self.whole.0.len()
    }
    pub fn times(&self) -> Times {
        self.whole.times()
    }
    /// Alle Abschnitte, jeder gefolgt von seinen Teilen, der teuerste zuerst
    pub fn rows(&self) -> Vec<Row> {
        let mut out = vec![];
        self.below(usize::MAX, &mut out);
        out
    }
    fn below(&self, up: usize, out: &mut Vec<Row>) {
        let mut all: Vec<_> = (0..self.rows.len()).filter(|k| self.rows[*k].up == up).collect();
        all.sort_by(|a, b| self.rows[*b].ms.total_cmp(&self.rows[*a].ms));
        let n = self.frames().max(1) as f64;
        for k in all {
            let r = &self.rows[k];
            out.push(Row {
                name: r.name,
                depth: r.depth,
                ms: (r.ms / n) as f32,
                own_ms: (r.own / n) as f32,
                helped_ms: (r.helped / n) as f32,
                longest_ms: r.longest,
                calls: (r.calls as f64 / n) as f32,
                allocs: (r.allocs as f64 / n) as f32,
                kb: (r.bytes as f64 / n / 1024.0) as f32,
            });
            self.below(k, out);
        }
    }
    /// Abschnitte nach Namen, für den Vergleich mit den Grenzen
    pub fn parts(&self) -> BTreeMap<String, f32> {
        let mut m = BTreeMap::new();
        for r in self.rows().iter().filter(|r| r.depth > 0) {
            *m.entry(r.name.to_string()).or_default() += r.ms;
        }
        m
    }
    /// Zeit und Speicher unter den Namen der Grenzen, `what` ist `step` oder `frame`
    pub fn measured(&self, what: &str) -> Measured {
        let (t, all) = (self.times(), self.rows());
        let mut values = BTreeMap::from([(format!("{what}_ms"), t.mean), (format!("{what}_worst_ms"), t.worst_1)]);
        if let Some(r) = all.iter().find(|r| r.name == self.rows[0].name) {
            values.extend([("allocs".into(), r.allocs), ("alloc_kb".into(), r.kb)]);
        }
        Measured { values, parts: self.parts() }
    }
}

/// Die letzten Bilder mit allen Abschnitten. Alte Listen werden wieder benutzt
#[derive(Default)]
pub struct Recent {
    ring: VecDeque<Vec<Part>>,
}
impl Recent {
    /// So viele Bilder bleiben
    const KEEP: usize = 240;
    /// Das laufende Bild beenden und behalten
    pub fn close(&mut self) {
        let mut v = if self.ring.len() < Self::KEEP { vec![] } else { self.ring.pop_front().unwrap_or_default() };
        crate::end_into(&mut v);
        self.ring.push_back(v);
    }
    /// Was ein anderer Thread nebenher für das letzte Bild tat. Es beginnt wieder mit einem Ganzen
    pub fn beside(&mut self, parts: &[Part]) {
        self.ring.back_mut().iter_mut().for_each(|v| v.extend_from_slice(parts));
    }
    pub fn last(&self) -> &[Part] {
        self.ring.back().map_or(&[], |v| v)
    }
    /// Die jüngsten `n` Bilder zusammengezählt
    pub fn tally(&self, n: usize) -> Tally {
        let mut t = Tally::default();
        self.ring.iter().rev().take(n).for_each(|p| t.add(p));
        t
    }
    pub fn clear(&mut self) {
        self.ring.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn part(name: &'static str, depth: usize, ms: f32) -> Part {
        Part { name, depth, calls: 1, ms, own_ms: ms, helped_ms: 0.0, allocs: 2, bytes: 1024 }
    }
    #[test]
    fn parts_find_their_row_even_if_some_are_missing() {
        let mut t = Tally::default();
        t.add(&[part("frame", 0, 4.0), part("a", 1, 1.0), part("x", 2, 1.0), part("b", 1, 2.0), part("x", 2, 1.5)]);
        t.add(&[part("frame", 0, 2.0), part("b", 1, 2.0)]);
        let r: Vec<_> = t.rows().iter().map(|r| (r.name, r.depth, r.ms, r.longest_ms)).collect();
        assert_eq!(
            r,
            [("frame", 0, 3.0, 4.0), ("b", 1, 2.0, 2.0), ("x", 2, 0.75, 1.5), ("a", 1, 0.5, 1.0), ("x", 2, 0.5, 1.0)]
        );
        assert_eq!(t.parts()["x"], 1.25);
        let m = t.measured("step");
        assert_eq!((m.values["step_ms"], m.values["step_worst_ms"], m.values["allocs"]), (3.0, 4.0, 2.0));
    }
    #[test]
    fn another_thread_stands_beside_the_frame() {
        let mut t = Tally::default();
        t.add(&[part("frame", 0, 2.0), part("a", 1, 1.0), part("picture", 0, 6.0), part("record", 1, 5.0)]);
        assert_eq!((t.times().mean, t.parts()["record"], t.measured("cpu").values["cpu_ms"]), (2.0, 5.0, 2.0));
        assert_eq!(t.rows()[0].name, "picture");
    }
}
