//! Zu steile Hänge rutschen: Was über dem Schüttwinkel liegt, wandert zu den tieferen Nachbarn. Macht Halden unter
//! Wänden.
use crate::{
    field::{AROUND, Field},
    noise::smooth,
};
use rayon::prelude::*;

/// `angle` in Grad, `rounds`: wie weit es rutscht
pub fn slump(f: &mut Field, angle: f32, amount: f32, rounds: usize, mask: Option<&Field>) {
    let n = f.n;
    let most = angle.clamp(1.0, 89.0).to_radians().tan() * f.step;
    let k = 0.16 * amount.clamp(0.0, 1.5);
    let share: Option<Vec<f32>> =
        mask.map(|m| (0..n * n).into_par_iter().map(|i| m.linear(f.place(i % n, i / n))).collect());
    let mut next = vec![0.0; n * n];
    for _ in 0..rounds {
        let v = &f.v;
        next.par_chunks_mut(n).enumerate().for_each(|(j, row)| {
            for (i, o) in row.iter_mut().enumerate() {
                let h = v[j * n + i];
                let mut sum = 0.0;
                for (dx, dy, l) in AROUND {
                    let (a, b) = (i as isize + dx, j as isize + dy);
                    if a < 0 || b < 0 || a >= n as isize || b >= n as isize {
                        continue;
                    }
                    // Beide Seiten rechnen dasselbe, also geht nichts verloren
                    let d = v[b as usize * n + a as usize] - h;
                    let over = d.abs() - most * l;
                    if over > 0.0 {
                        sum += over.copysign(d) / l;
                    }
                }
                *o = h + sum * k * 0.5;
            }
        });
        match &share {
            None => std::mem::swap(&mut f.v, &mut next),
            Some(s) => {
                f.v.par_iter_mut().zip(&next).zip(s).for_each(|((v, n), k)| *v += (n - *v) * smooth(0.0, 1.0, *k))
            }
        }
    }
}
