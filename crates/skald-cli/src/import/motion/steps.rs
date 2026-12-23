//! Wann steht welcher Fuß? Sein Ballen oder seine Ferse ist dann unten und bewegt sich kaum.
use glam::Vec3;

/// Höhe des Ballens über dem Boden, solange er steht
pub const REST: f32 = 0.03;

/// `ball`: Ort beider Ballen je Bild in der Welt, `heel`: beider Fersen, `speed`: Tempo der Figur
pub fn steps(ball: &[[Vec3; 2]], heel: &[[Vec3; 2]], rate: f32, speed: &[f32], round: bool) -> Vec<[bool; 2]> {
    let n = ball.len();
    let mut out = vec![[false; 2]; n];
    for k in 0..2 {
        let v = |p: &[[Vec3; 2]], i: usize| {
            let (a, b) = (i.saturating_sub(1), (i + 1).min(n - 1));
            p[b][k].distance(p[a][k]) * rate / (b - a).max(1) as f32
        };
        for i in 0..n {
            let slow = (0.2 * speed[i]).max(0.4);
            // Einmal unten darf er etwas schneller werden, bis er als abgehoben gilt
            let was = i > 0 && out[i - 1][k];
            let (slow, high) = if was { (slow * 1.5, REST + 0.05) } else { (slow, REST + 0.035) };
            let on = |p: &[[Vec3; 2]], slow: f32, high: f32| v(p, i) < slow && p[i][k].y < high;
            out[i][k] = on(ball, slow, high) || on(heel, slow.min(0.6), REST + 0.03);
        }
        let short = |s: f32| (s * rate).round().max(1.0) as usize;
        clean(&mut out, k, true, short(0.05), round);
        clean(&mut out, k, false, short(0.034), round);
    }
    out
}
/// Zu kurze Stücke gehören zu ihrer Umgebung. `fill`: Lücken im Stand schließen, sonst kurzes Aufsetzen streichen
fn clean(d: &mut [[bool; 2]], k: usize, fill: bool, least: usize, round: bool) {
    let n = d.len();
    let mut i = 0;
    while i < n {
        let a = i;
        while i < n && d[i][k] != fill {
            i += 1;
        }
        // Ganz am Rand weiß man nicht, wie lang es wirklich war
        let edge = !round && (a == 0 || i == n);
        if i > a && i - a <= least && !edge {
            d[a..i].iter_mut().for_each(|d| d[k] = fill);
        }
        i += (i == a) as usize;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_steps() {
        // Ein Fuß steht eine halbe Sekunde, dann schwingt er eine halbe
        let at = |i: usize| {
            let t = i as f32 / 30.0 % 1.0;
            let lap = (i / 30) as f32;
            let u = ((t - 0.5) * 2.0).max(0.0);
            Vec3::new(0.0, REST + 0.12 * (u * std::f32::consts::PI).sin(), -lap - u)
        };
        let b: Vec<[Vec3; 2]> = (0..90).map(|i| [at(i), at(i + 15)]).collect();
        let s = steps(&b, &b, 30.0, &[1.0; 90], false);
        for (i, s) in s.iter().enumerate().filter(|x| (3..12).contains(&(x.0 % 30))) {
            assert!(s[0] && !s[1], "{i} {s:?}");
        }
    }
}
