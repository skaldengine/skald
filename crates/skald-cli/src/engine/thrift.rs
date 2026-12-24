//! Wenn der Grafikspeicher knapp wird: Texturen gröber machen und abgeben, was keine Szene mehr braucht.
use super::{stock::Stock, supply::Job};
use skald_render::{Renderer, TexSet};
use std::time::Duration;

/// Ab diesem Anteil geht, was keine Szene mehr braucht
const ROOMY: f32 = 0.6;
/// So lange bleibt eine feinere Textur, als nötig wäre
const KEEP: Duration = Duration::from_secs(6);

/// Um so viel kleiner wird der Anteil am Speicher, wenn er schon so oft nicht reichte: Was die Karte meldet, stimmt dann
/// nicht mit dem überein, was sie hergibt
fn modest(refused: u64) -> f32 {
    0.92f32.powi(refused.min(6) as i32)
}

impl Stock {
    /// Um wie viel gröber alles werden muss, damit es in den Speicher passt
    pub(super) fn saving(&self, r: &Renderer) -> f32 {
        let (used, total) = r.gpu.memory();
        let have: u64 = r.res.sets.values().map(|s| s.bytes).sum();
        let share = self.share * modest(self.refused);
        let room = (total as f64 * share as f64 - used.saturating_sub(have) as f64).max(256e6);
        let cost = |s: &TexSet, px: u32| s.bytes as f64 * (px.min(s.full) as f64 / s.px.max(1) as f64).powi(2);
        let mut k = 1.0f32;
        while k > 0.05 {
            let sum: f64 = r.res.sets.iter().map(|(n, s)| cost(s, self.wish(n, k))).sum();
            if sum <= room {
                break;
            }
            k *= 0.8;
        }
        k
    }
    /// Texturen, die schon länger viel feiner sind als nötig
    pub(super) fn coarser(&self, r: &Renderer) -> Vec<Job> {
        let tight = self.thrift < 1.0;
        let all = r.res.sets.iter().filter_map(|(n, s)| Some((n, s, self.want.get(n)?)));
        all.filter(|(n, s, w)| {
            let px = self.goal(n);
            s.px > px * if tight { 1 } else { 2 } && (tight || w.since.elapsed() > KEEP)
        })
        .map(|(n, _, _)| Job::Set(n.clone(), self.goal(n)))
        .collect()
    }
    /// Was keine Szene mehr braucht, geht Stück für Stück, sobald der Platz knapp wird.
    pub(super) fn tidy(&mut self, r: &mut Renderer) {
        let (used, total) = r.gpu.memory();
        if (used as f32) < total as f32 * ROOMY {
            return;
        }
        let set = |n: &&String| !self.need.sets.contains(*n) && !self.next.sets.contains(*n);
        let model = |n: &&String| !self.need.models.contains(*n) && !self.next.models.contains(*n);
        if let Some(n) = r.res.sets.keys().find(set).cloned() {
            r.res.drop_set(&n);
        } else if let Some(n) = r.res.mesh_ids.keys().find(model).cloned() {
            r.res.drop_mesh(&n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_leaves_a_little_less_to_the_textures() {
        assert_eq!(modest(0), 1.0);
        assert!(modest(1) < 1.0 && modest(3) < modest(1) && modest(1000) > 0.6);
    }
}
