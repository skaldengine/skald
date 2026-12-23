//! Zeilen: wo umbrochen wird und in welcher Reihenfolge die Stücke einer Zeile stehen.
use super::shape::{Letter, Run};
use std::ops::Range;
use unicode_bidi::{BidiInfo, ParagraphInfo};
use unicode_linebreak::{BreakOpportunity, linebreaks};

/// Breite bis zu jedem Byte eines Absatzes
pub struct Widths {
    from: usize,
    sum: Vec<f32>,
}
impl Widths {
    pub fn new(range: &Range<usize>, runs: &[Run]) -> Self {
        let mut sum = vec![0.0; range.len() + 1];
        for l in runs.iter().flat_map(|r| &r.letters).filter(|l| range.contains(&l.byte)) {
            sum[l.byte - range.start + 1] += l.adv;
        }
        for i in 1..sum.len() {
            sum[i] += sum[i - 1];
        }
        Self { from: range.start, sum }
    }
    pub fn of(&self, r: &Range<usize>) -> f32 {
        self.sum[r.end - self.from] - self.sum[r.start - self.from]
    }
}

/// Einen Absatz in Zeilen teilen. `even`: Zeilen möglichst gleich lang, ohne dass eine dazukommt
pub fn lines(text: &str, par: Range<usize>, w: &Widths, max: f32, even: bool) -> Vec<Range<usize>> {
    let stops: Vec<usize> = linebreaks(&text[par.clone()])
        .filter(|(_, b)| *b == BreakOpportunity::Allowed)
        .map(|(i, _)| par.start + i)
        .chain([par.end])
        .collect();
    let first = fill(text, &par, &stops, w, max);
    if !even || first.len() < 2 {
        return first;
    }
    let (mut lo, mut hi) = (w.of(&par) / first.len() as f32 * 0.9, max);
    for _ in 0..10 {
        let mid = (lo + hi) * 0.5;
        if fill(text, &par, &stops, w, mid).len() > first.len() { lo = mid } else { hi = mid }
    }
    fill(text, &par, &stops, w, hi)
}
/// Zeilen der Reihe nach füllen. Leerzeichen am Ende zählen nicht mit
fn fill(text: &str, par: &Range<usize>, stops: &[usize], w: &Widths, max: f32) -> Vec<Range<usize>> {
    let mut out = vec![];
    let mut from = par.start;
    let mut end = par.start;
    let mut push = |r: Range<usize>| out.push(trim(text, r));
    for &s in stops {
        if w.of(&trim(text, from..s)) > max + 0.01 {
            if end > from {
                push(from..end);
                from = end;
            }
            // Ein Wort, das allein zu lang ist, bricht mitten entzwei
            while w.of(&trim(text, from..s)) > max + 0.01 {
                let cut = text[from..s].char_indices().skip(1).map(|c| from + c.0);
                let Some(cut) = cut.take_while(|c| w.of(&(from..*c)) <= max).last() else { break };
                push(from..cut);
                from = cut;
            }
        }
        end = s;
    }
    push(from..par.end);
    out
}
fn trim(text: &str, r: Range<usize>) -> Range<usize> {
    r.start..r.start + text[r].trim_end().len()
}

/// Buchstaben einer Zeile von links nach rechts
pub fn visual<'a>(info: &BidiInfo, par: &ParagraphInfo, line: Range<usize>, runs: &'a [Run]) -> Vec<&'a Letter> {
    if line.is_empty() {
        return vec![];
    }
    let (levels, order) = info.visual_runs(par, line);
    let mut out = vec![];
    for part in order {
        let hit = |r: &&Run| r.range.start < part.end && r.range.end > part.start;
        let add = |r: &'a Run, out: &mut Vec<&'a Letter>| {
            out.extend(r.letters.iter().filter(|l| part.contains(&l.byte)));
        };
        if levels[part.start].is_rtl() {
            runs.iter().rev().filter(hit).for_each(|r| add(r, &mut out));
        } else {
            runs.iter().filter(hit).for_each(|r| add(r, &mut out));
        }
    }
    out
}
