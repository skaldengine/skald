//! Schlüssel einer Bewegung: Listen aus Sekunde und Wert, wie sie im Text stehen.
use crate::inspector::value::tidy;
use skald_edit::{Value, json};

/// Näher zusammen meinen zwei Sekunden dieselbe
pub const NEAR: f32 = 0.015;

/// Auf Hundertstel
pub fn round(t: f32) -> f32 {
    (t * 100.0).round() / 100.0
}
/// `v` bei `t` setzen. Der erste Schlüssel eines Knochens später als 0 bekommt einen davor, in dem er noch still steht:
/// Mit nur einem stünde er die ganze Zeit so
pub fn with(old: &[(f32, f32)], t: f32, v: f32, secs: f32) -> Vec<(f32, f32)> {
    let t = round(t).min(secs);
    let mut all = old.to_vec();
    if all.is_empty() && t > NEAR {
        all.push((0.0, 0.0));
    }
    match all.iter().position(|k| (k.0 - t).abs() < NEAR) {
        Some(i) => all[i].1 = v,
        None => all.insert(all.partition_point(|k| k.0 < t), (t, v)),
    }
    all
}
pub fn text(all: &[(f32, f32)]) -> Vec<Value> {
    all.iter().map(|k| json!([tidy(k.0 as f64), tidy(k.1 as f64)])).collect()
}
/// Sekunde eines Schlüssels im Text
pub fn time(k: &Value) -> f32 {
    k[0].as_f64().unwrap_or(0.0) as f32
}
/// Schlüssel `nr` auf `t` schieben, höchstens bis zu seinen Nachbarn. `None`: Dort ist er schon
pub fn moved(all: &[Value], nr: usize, t: f32, secs: f32) -> Option<Vec<Value>> {
    let lo = nr.checked_sub(1).map_or(0.0, |i| time(&all[i]) + 0.01);
    let hi = all.get(nr + 1).map_or(secs, |k| time(k) - 0.01);
    let t = if lo > hi { return None } else { t.clamp(lo, hi) };
    if (t - time(&all[nr])).abs() < 1e-4 {
        return None;
    }
    let mut out = all.to_vec();
    out[nr][0] = tidy(t as f64);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_new_key_keeps_the_seconds_in_order() {
        assert_eq!(with(&[], 0.5, 30.0, 1.0), [(0.0, 0.0), (0.5, 30.0)]);
        assert_eq!(with(&[], 0.0, 30.0, 1.0), [(0.0, 30.0)]);
        let two = [(0.0, 1.0), (0.5, 2.0)];
        assert_eq!(with(&two, 0.251, 9.0, 1.0), [(0.0, 1.0), (0.25, 9.0), (0.5, 2.0)]);
        assert_eq!(with(&two, 0.51, 9.0, 1.0), [(0.0, 1.0), (0.5, 9.0)]);
        // Nie hinter dem Ende
        assert_eq!(with(&two, 0.846, 9.0, 0.846)[2].0, 0.846);
    }
    #[test]
    fn a_key_stays_between_its_neighbours() {
        let all = [json!([0, 1]), json!([0.5, 2]), json!([1, 3])];
        assert_eq!(moved(&all, 1, 7.0, 2.0).unwrap()[1], json!([0.99, 2]));
        assert_eq!(moved(&all, 2, 7.0, 2.0).unwrap()[2], json!([2, 3]));
        assert!(moved(&all, 1, 0.5, 2.0).is_none());
    }
}
