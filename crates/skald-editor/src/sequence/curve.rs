//! Werte zwischen Schlüsseln, genauso gerechnet wie in `skald/camera` und `skald/cutscene/tracks`.
use super::cut::t;
use skald_core::scene::Ease;
use skald_edit::{Value, json};

pub fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
/// Anteil des Wegs zum Schlüssel `to` nach dem Anteil `k` der Zeit
pub fn pace(to: &Value, k: f32) -> f32 {
    ease(to).unwrap_or_default().at(k)
}
pub fn ease(to: &Value) -> Option<Ease> {
    serde_json::from_value(to.get("ease")?.clone()).ok()
}
/// Schärfering drehen nach dem Kehrwert der Entfernung
pub fn pull(a: f32, b: f32, k: f32) -> f32 {
    let (a, b) = (1.0 / a.max(0.02), 1.0 / b.max(0.02));
    1.0 / (a + (b - a) * k)
}
/// Winkel in Grad auf dem kürzeren Weg herum
pub fn turn(a: f32, b: f32, k: f32) -> f32 {
    a + ((b - a + 540.0).rem_euclid(360.0) - 180.0) * k
}
/// Weg über die Zeit: an jedem Schlüssel so weit wie gesagt, dazwischen ohne Ruck im Tempo und nie zurück. `own`: eine
/// eigene Geschwindigkeit auf dem Weg zum Schlüssel mit dieser Nummer
pub fn climb(t: &[f32], y: &[f32], own: impl Fn(usize) -> Option<Ease>, x: f32) -> f32 {
    let n = t.len();
    if n < 2 {
        return y.first().copied().unwrap_or(0.0);
    }
    let h = |i: usize| (t[i + 1] - t[i]).max(1e-3);
    let d = |i: usize| (y[i + 1] - y[i]) / h(i);
    let slope = |i: usize| match i {
        0 => d(0),
        i if i == n - 1 => d(n - 2),
        i if d(i - 1) * d(i) <= 0.0 => 0.0,
        i => 2.0 / (1.0 / d(i - 1) + 1.0 / d(i)),
    };
    let i = (1..n - 1).take_while(|i| x >= t[*i]).count();
    let k = ((x - t[i]) / h(i)).clamp(0.0, 1.0);
    if let Some(e) = own(i + 1) {
        return y[i] + (y[i + 1] - y[i]) * e.at(k);
    }
    let q = 1.0 - k;
    y[i] * (1.0 + 2.0 * k) * q * q + slope(i) * h(i) * k * q * q + y[i + 1] * (3.0 - 2.0 * k) * k * k
        - slope(i + 1) * h(i) * k * k * q
}
/// Natürlicher kubischer Spline durch `y` zu den Zeiten `t`, davor und danach steht er still
pub fn spline(t: &[f32], y: &[f32], x: f32) -> f32 {
    let n = t.len();
    // Zeiten, die nicht steigen, nennt die Leiste als Fehler. Dazwischen gibt es nichts zu rechnen
    if n < 2 || t.windows(2).any(|w| w[0] >= w[1]) {
        return y.first().copied().unwrap_or(0.0);
    }
    let (mut m, mut c, mut d) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    for i in 1..n - 1 {
        let (a, b) = (t[i] - t[i - 1], t[i + 1] - t[i]);
        let r = ((y[i + 1] - y[i]) / b - (y[i] - y[i - 1]) / a) * 6.0;
        let k = 2.0 * (a + b) - a * c[i - 1];
        (c[i], d[i]) = (b / k, (r - d[i - 1] * a) / k);
    }
    for i in (1..n - 1).rev() {
        m[i] = d[i] - m[i + 1] * c[i];
    }
    let x = x.clamp(t[0], t[n - 1]);
    let i = (1..n - 1).take_while(|i| x > t[*i]).count();
    let h = t[i + 1] - t[i];
    let (a, b) = ((t[i + 1] - x) / h, (x - t[i]) / h);
    a * y[i] + b * y[i + 1] + ((a * a * a - a) * m[i] + (b * b * b - b) * m[i + 1]) * h * h / 6.0
}
fn mix(a: &Value, b: &Value, k: f32) -> Value {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap_or(0.0), b.as_f64().unwrap_or(0.0));
            json!(a + (b - a) * k as f64)
        }
        (Value::Array(a), Value::Array(b)) => a.iter().zip(b).map(|(a, b)| mix(a, b, k)).collect(),
        _ => if k < 1.0 { a } else { b }.clone(),
    }
}
/// Wert `name` einer Spur zur Zeit `x`. `before`: was gilt, bevor der erste Schlüssel kommt
pub fn value(keys: &[Value], name: &str, x: f32, before: Option<&Value>) -> Option<Value> {
    let own: Vec<&Value> = keys.iter().filter(|k| k.get(name).is_some()).collect();
    let n = own.partition_point(|k| t(k) <= x);
    match (n.checked_sub(1).map(|i| own[i]), own.get(n)) {
        (None, None) => None,
        (None, Some(b)) => Some(mix(before?, &b[name], pace(b, x / t(b).max(1e-3)))),
        (Some(a), None) => Some(a[name].clone()),
        (Some(a), Some(b)) => {
            let k = (x - t(a)) / (t(b) - t(a)).max(1e-6);
            Some(mix(&a[name], &b[name], pace(b, k)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_spline_passes_its_points_without_a_jerk() {
        let (t, y) = ([0.0, 1.0, 3.0, 4.0], [0.0, 2.0, -1.0, 5.0]);
        for (t0, y0) in t.iter().zip(y) {
            assert!((spline(&t, &y, *t0) - y0).abs() < 1e-4);
        }
        let v = |x: f32| (spline(&t, &y, x + 0.002) - spline(&t, &y, x)) / 0.002;
        assert!((v(0.997) - v(1.001)).abs() < 0.05, "{} {}", v(0.997), v(1.001));
        assert_eq!(spline(&t, &y, 9.0), 5.0);
        assert_eq!(spline(&[1.0], &[7.0], 0.0), 7.0);
        assert_eq!(spline(&[0.0, 2.0], &[0.0, 4.0], 0.5), 1.0);
    }
    #[test]
    fn times_that_do_not_ascend_are_no_crash() {
        assert_eq!(spline(&[4.0, 0.0], &[7.0, 1.0], 2.0), 7.0);
        assert_eq!(spline(&[0.0, 1.0, 1.0], &[7.0, 1.0, 3.0], 1.0), 7.0);
    }
    #[test]
    fn a_track_starts_from_what_was() {
        let k = [json!({"t": 2, "v": 4}), json!({"t": 4, "v": 8, "ease": "linear"})];
        let at = |x: f32| value(&k, "v", x, Some(&json!(0))).unwrap().as_f64().unwrap();
        assert_eq!((at(0.0), at(1.0), at(2.0), at(2.5), at(9.0)), (0.0, 2.0, 4.0, 5.0, 8.0));
        assert_eq!(value(&k, "v", 1.0, None), None);
    }
    #[test]
    fn a_key_says_how_it_is_reached() {
        let at = |e: Value| {
            let k = [json!({"t": 0, "v": 0}), json!({"t": 2, "v": 1, "ease": e})];
            value(&k, "v", 1.0, None).unwrap().as_f64().unwrap()
        };
        assert_eq!((at(json!("in")), at(json!("out")), at(json!("hold"))), (0.25, 0.75, 0.0));
        assert!((at(json!([0.33, 0.33, 0.67, 0.67])) - 0.5).abs() < 1e-3);
    }
    #[test]
    fn a_way_keeps_its_times_and_never_goes_back() {
        let (t, y) = ([0.0, 1.0, 4.0, 5.0], [0.0, 3.0, 4.0, 9.0]);
        let at = |x: f32| climb(&t, &y, |_| None, x);
        assert!(t.iter().zip(y).all(|(t, y)| (at(*t) - y).abs() < 1e-4));
        assert!((0..100).all(|i| at(i as f32 * 0.05) <= at((i + 1) as f32 * 0.05) + 1e-4));
        assert_eq!((at(-1.0), at(9.0)), (0.0, 9.0));
        assert!((turn(350.0, 10.0, 0.5) - 360.0).abs() < 1e-3);
    }
}
