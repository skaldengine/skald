//! Eine Aufnahme und einen geplanten Weg im Gleichtakt halten: Zieht sich die Figur gerade hinauf, soll auch die Aufnahme
//! beim Hinaufziehen sein, auch wenn das eine doppelt so hoch ist und schneller geht.
use super::super::clip::Clip;
use skald_asset::motion::BonePose;

/// So viele Schritte hat eine Tabelle
const N: usize = 32;
/// So viel zählt die Höhe, der Rest ist die Zeit: Auch wo nichts steigt, geht es weiter
const HEIGHT: f32 = 0.75;

/// Welcher Anteil der Arbeit bis zu jeder Stelle getan ist, 0..1
fn work(high: &[f32]) -> Vec<f32> {
    let mut sum = 0.0;
    let up: Vec<f32> = high
        .windows(2)
        .map(|w| {
            sum += (w[1] - w[0]).abs();
            sum
        })
        .collect();
    // Wer kaum steigt, richtet sich allein nach der Zeit
    let k = if sum > 0.15 { HEIGHT } else { 0.0 };
    let at = |i: usize| k * up[i] / sum.max(1e-3) + (1.0 - k) * (i + 1) as f32 / up.len() as f32;
    std::iter::once(0.0).chain((0..up.len()).map(at)).collect()
}
/// Sekunden in `c` zu jedem Anteil des Wegs. `high`: Höhe des Wegs an diesem Anteil
pub fn beat(c: &Clip, high: impl Fn(f32) -> f32) -> Vec<f32> {
    let part = |k: usize| k as f32 / N as f32;
    let mut p = BonePose::default();
    let mut own = |k: usize| match &c.bones {
        Some(b) => {
            b.sample(part(k) * c.len, &mut p);
            p.root.y
        }
        None => 0.0,
    };
    let own = work(&(0..=N).map(&mut own).collect::<Vec<_>>());
    let way = work(&(0..=N).map(|k| high(part(k))).collect::<Vec<_>>());
    way.iter()
        .map(|w| {
            let i = own.iter().rposition(|o| o <= w).unwrap_or(0).min(N - 1);
            let x = ((w - own[i]) / (own[i + 1] - own[i]).max(1e-6)).clamp(0.0, 1.0);
            (i as f32 + x) / N as f32 * c.len
        })
        .collect()
}
/// Aus der Tabelle ablesen, `x` = Anteil des Wegs
pub fn beat_at(all: &[f32], x: f32) -> f32 {
    let Some(last) = all.len().checked_sub(1).filter(|n| *n > 0) else { return 0.0 };
    let x = x.clamp(0.0, 1.0) * last as f32;
    let i = (x as usize).min(last - 1);
    all[i] + (all[i + 1] - all[i]) * (x - i as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn work_starts_at_nothing_and_ends_with_everything() {
        let w = work(&[0.0, 0.0, 1.0, 1.0, 2.0]);
        assert!(w[0] == 0.0 && (w[4] - 1.0).abs() < 1e-5 && w.windows(2).all(|p| p[1] > p[0]), "{w:?}");
        assert_eq!(work(&[1.0; 5]), [0.0, 0.25, 0.5, 0.75, 1.0]);
    }
    #[test]
    fn the_table_is_read_in_between() {
        let t = [0.0, 1.0, 3.0];
        assert_eq!([-1.0, 0.25, 0.75, 1.0, 9.0].map(|x| beat_at(&t, x)), [0.0, 0.5, 2.0, 3.0, 3.0]);
        assert_eq!(beat_at(&[], 0.5), 0.0);
    }
}
