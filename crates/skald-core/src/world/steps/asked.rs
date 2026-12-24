//! `world:cell("life", 10, 20)`: Zellen, die ein Skript lesen will. Die Karte antwortet ein paar Bilder später, und die
//! Antwort kommt als Eingabe herein: So gleicht jedes Nachspielen dem ersten Mal, auch ohne Karte.
use super::{Steps, World};
use crate::input::{CellRead, Cells};
use anyhow::{Result, ensure};
use skald_render::{CellAnswer, MOST_ASKED};

/// So lange nach der letzten Frage holt die Karte die Zelle noch, in Sekunden der Uhr des Spiels
const LAST: f32 = 1.0;

/// Eine Zelle, nach der gefragt wurde
pub(super) struct Question {
    step: u32,
    cell: u32,
    /// Wann zuletzt
    at: f32,
    value: Option<[f32; 4]>,
}
impl Question {
    fn is_fresh(&self, now: f32) -> bool {
        // Die Uhr einer neu begonnenen Szene steht davor
        (now - self.at).abs() <= LAST
    }
}
impl Steps {
    fn find(&self, step: &str, cell: u32) -> Option<usize> {
        let k = self.compute.iter().position(|d| d.name == step)? as u32;
        self.asked.iter().position(|q| (q.step, q.cell) == (k, cell))
    }
    /// Für die Ansicht: Schritt und Nummer der Zelle
    pub(crate) fn asked(&self, now: f32) -> Vec<[u32; 2]> {
        self.asked.iter().filter(|q| q.is_fresh(now)).map(|q| [q.step, q.cell]).collect()
    }
    /// Was davon das Spiel noch nicht weiß. Nur das kommt in die Aufzeichnung
    pub fn news(&self, all: Vec<CellAnswer>) -> Cells {
        let new = |a: &CellAnswer| self.find(&a.step, a.cell).is_some_and(|k| self.asked[k].value != Some(a.value));
        let all: Vec<CellRead> = all
            .into_iter()
            .filter(new)
            .map(|a| CellRead { step: a.step.into(), cell: a.cell, value: a.value })
            .collect();
        (!all.is_empty()).then(|| all.into())
    }
    pub(crate) fn hear(&mut self, all: &Cells) {
        for c in all.iter().flat_map(|a| a.iter()) {
            if let Some(k) = self.find(&c.step, c.cell) {
                self.asked[k].value = Some(c.value);
            }
        }
    }
}
/// Nummer einer Zelle, erst x, dann y, dann z
fn number(size: [u32; 3], at: [f64; 3]) -> Option<u32> {
    let inside = (0..3).all(|k| at[k] >= 0.0 && at[k] < f64::from(size[k]));
    let [x, y, z] = at.map(|v| v as u32);
    inside.then(|| x + size[0] * (y + size[1] * z))
}
impl World {
    /// Was zuletzt in dieser Zelle stand. `None`: noch keine Antwort
    pub fn cell(&mut self, name: &str, at: [f64; 3]) -> Result<Option<[f32; 4]>> {
        let k = self.compute_at(name)?;
        let size = self.steps.compute[k].cells();
        let Some(cell) = number(size, at) else {
            let [x, y, z] = at;
            let [w, h, d] = size;
            anyhow::bail!("'{name}' has no cell {x}, {y}, {z}. It has {w} x {h} x {d} cells, counted from 0")
        };
        let now = self.clock();
        let asked = &mut self.steps.asked;
        if let Some(q) = asked.iter_mut().find(|q| (q.step, q.cell) == (k as u32, cell)) {
            q.at = now;
            return Ok(q.value);
        }
        asked.retain(|q| q.is_fresh(now));
        ensure!(
            asked.len() < MOST_ASKED,
            "a script can watch at most {MOST_ASKED} cells at a time. Let a second, small [[compute]] sum them up and \
             read that one"
        );
        asked.push(Question { step: k as u32, cell, at: now, value: None });
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_render::ComputeDesc;
    #[test]
    fn answers_reach_the_script_as_an_input() {
        let compute = vec![ComputeDesc { name: "life".into(), ..Default::default() }];
        let mut s = Steps { compute: compute.into(), asked: vec![] };
        s.asked.push(Question { step: 0, cell: 7, at: 2.0, value: None });
        let said = |step: &str, cell| CellAnswer { step: step.into(), cell, value: [1.0, 0.0, 0.0, 0.5] };
        // Nach den anderen hat niemand gefragt, oder es gibt sie nicht mehr
        let new = s.news(vec![said("life", 7), said("life", 8), said("heat", 7)]);
        assert_eq!(new.as_ref().map(|n| n.len()), Some(1));
        s.hear(&new);
        assert_eq!(s.asked[0].value, Some([1.0, 0.0, 0.0, 0.5]));
        assert_eq!(s.news(vec![said("life", 7)]), None);
        assert_eq!((s.asked(2.9), s.asked(3.1).len()), (vec![[0, 7]], 0));
    }
    #[test]
    fn cells_are_counted_from_zero() {
        assert_eq!(number([4, 3, 2], [3.0, 2.9, 1.0]), Some(23));
        assert_eq!(number([4, 3, 2], [4.0, 0.0, 0.0]), None);
        assert_eq!(number([4, 3, 2], [-0.5, 0.0, 0.0]), None);
    }
}
