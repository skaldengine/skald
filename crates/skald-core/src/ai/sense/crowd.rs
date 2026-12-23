//! In einer Schlacht sieht sich niemand alle auf einmal an: die Nächsten jedes Mal, den Rest reihum.

/// So viele jedes Mal und noch einmal so viele vom Rest. Bis zum Doppelten kommen immer alle dran
const CLOSE: usize = 12;
/// Spätestens beim so vielten Mal ist jeder an der Reihe gewesen
const LAPS: usize = 12;

/// Wen er sich diesmal ansieht und seit wie vielen Malen nicht mehr. Die anderen warten, nach Nummern sortiert.
pub(super) struct Pick {
    pub now: Vec<(u32, f32)>,
    pub later: Vec<u32>,
}
/// `near`: Entfernung und Nummer von allen in Sichtweite. `turn` zählt, wie oft er schon schaute
pub(super) fn pick(mut near: Vec<(f32, u32)>, turn: u32) -> Pick {
    if near.len() <= CLOSE * 2 {
        return Pick { now: near.into_iter().map(|n| (n.1, 1.0)).collect(), later: vec![] };
    }
    near.select_nth_unstable_by(CLOSE, |a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let laps = (near.len() - CLOSE).div_ceil(CLOSE).min(LAPS) as u32;
    let mut p = Pick { now: vec![], later: vec![] };
    for (k, (_, id)) in near.into_iter().enumerate() {
        if k < CLOSE {
            p.now.push((id, 1.0));
        } else if id.wrapping_add(turn).is_multiple_of(laps) {
            p.now.push((id, laps as f32));
        } else {
            p.later.push(id);
        }
    }
    p.later.sort_unstable();
    p
}
#[cfg(test)]
mod tests {
    use super::*;

    fn all(n: u32) -> Vec<(f32, u32)> {
        (0..n).map(|k| ((k * 7 % n) as f32, k + 1)).collect()
    }
    #[test]
    fn a_few_are_all_looked_at() {
        let p = pick(all(24), 5);
        assert!(p.now.len() == 24 && p.later.is_empty() && p.now.iter().all(|n| n.1 == 1.0));
    }
    #[test]
    fn in_a_crowd_everybody_gets_a_turn() {
        let mut seen = [0.0f32; 101];
        for turn in 0..8 {
            let p = pick(all(100), turn);
            assert_eq!(p.now.len() + p.later.len(), 100);
            assert!(p.now.len() <= CLOSE * 2 + 1, "{} at once", p.now.len());
            // Die Nächsten sind immer dabei
            for (far, id) in all(100) {
                assert!(far >= CLOSE as f32 || p.now.contains(&(id, 1.0)));
            }
            for (id, share) in p.now {
                seen[id as usize] += share;
            }
        }
        // Jeder bekam im Ganzen so viel Aufmerksamkeit, als hätte er acht Mal hingesehen
        assert!(seen[1..].iter().all(|s| *s == 8.0), "{seen:?}");
    }
}
