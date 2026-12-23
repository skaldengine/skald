//! Regen über lange Zeit: Bäche graben sich ein, umso tiefer, je mehr Land über ihnen liegt (Stream Power Law, implizit
//! gelöst nach Braun und Willett 2013). Erst grob, dann immer feiner: So reichen Täler über das ganze Land, und es
//! dauert trotzdem nur Sekunden.
use crate::{
    field::{Field, NOWHERE, flood},
    noise::fbm,
};
use rayon::prelude::*;

/// So weit liegen Rinnen auseinander, wenn niemand etwas sagt
pub const GULLY: f32 = 70.0;

pub struct Streams<'a> {
    pub amount: f32,
    /// 0 = Lehm, 1 = Granit
    pub rock: f32,
    /// Abstand der Rinnen in Metern
    pub size: f32,
    pub sea: f32,
    /// Wo gegraben wird, 0 bis 1
    pub mask: Option<&'a Field>,
}
impl Streams<'_> {
    pub fn run(&self, f: &Field) -> Field {
        if self.amount <= 0.0 {
            return f.clone();
        }
        // Stufen: jede doppelt so fein wie die davor
        let mut sizes = vec![f.n];
        while sizes[sizes.len() - 1] > 260 {
            sizes.push((sizes[sizes.len() - 1] - 1) / 2 + 1);
        }
        sizes.reverse();
        let mut done: Option<(Field, Field)> = None;
        for (k, n) in sizes.iter().enumerate() {
            let raw = if *n == f.n { f.clone() } else { f.resized(*n) };
            let mut now = raw.clone();
            if let Some((old, cut)) = &done {
                // Was die gröbere Stufe verändert hat, gilt hier auch. Das Feine von hier kommt dazu
                now.v.par_iter_mut().enumerate().for_each(|(i, v)| {
                    let p = raw.place(i % n, i / n);
                    *v = cut.cubic(p) + (raw.v[i] - old.cubic(p)) * 0.8;
                });
            }
            let rounds = [14, 7, 4, 2, 1][k.min(4)];
            for _ in 0..rounds {
                self.carve(&mut now, 1.0 / rounds as f32 * if k == 0 { 1.0 } else { 0.4 });
            }
            done = Some((raw, now));
        }
        let mut out = done.unwrap().1;
        if let Some(m) = self.mask {
            let n = f.n;
            out.v.par_iter_mut().enumerate().for_each(|(i, v)| {
                let k = m.linear(f.place(i % n, i / n));
                *v = f.v[i] + (*v - f.v[i]) * k;
            });
        }
        out
    }
    fn carve(&self, f: &mut Field, time: f32) {
        let w = flood(f, |i| f.v[i] < self.sea);
        let (area, cell) = (w.area(), f.step);
        // Was in Senken liegen bleibt, füllt sie auf: flache Talböden
        f.v.iter_mut().zip(&w.full).for_each(|(v, full)| *v += (full - *v) * 0.7);
        let k = 0.09 * self.amount * time * (1.6 - 1.3 * self.rock.clamp(0.0, 1.0));
        // Fels ist nicht überall gleich fest: hier ein sanfter Hang, dort eine Wand
        let wide = f.n / 4 + 1;
        let hold = 0.52 + 0.75 * self.rock.clamp(0.0, 1.0);
        let steep: Vec<f32> = (0..wide * wide)
            .into_par_iter()
            .map(|k| {
                let p = f.place(k % wide * 4, k / wide * 4);
                let v = fbm(p / 620.0, 5150, 3, 0.55, 0.0);
                hold * (1.0 + 0.5 * v + 1.3 * (v - 0.32).max(0.0) * 4.0 * self.rock.clamp(0.0, 1.0))
            })
            .collect();
        for &i in &w.order {
            let i = i as usize;
            let to = w.to[i];
            if to == NOWHERE || f.v[i] < self.sea {
                continue;
            }
            let run = if (i as isize - to as isize).unsigned_abs() % f.n <= 1
                && ((i / f.n) == (to as usize / f.n) || i % f.n == to as usize % f.n)
            {
                cell
            } else {
                cell * std::f32::consts::SQRT_2
            };
            // Kleine Hänge über dem Bach bleiben Hang: Erst ab etwas Einzugsgebiet gräbt das Wasser
            let a = (area[i] * cell * cell - self.size * self.size).max(0.0);
            let dig = k * a.sqrt() / run;
            let below = f.v[to as usize];
            if f.v[i] > below {
                f.v[i] = (f.v[i] + dig * below) / (1.0 + dig);
                // Steiler hält kein Hang, unter dem ein Bach gräbt. Von unten nach oben gerechnet reicht ein Durchgang
                let most = below + run * steep[i / f.n / 4 * wide + i % f.n / 4];
                f.v[i] = f.v[i].min(most + (f.v[i] - most).max(0.0) * (1.0 - time).max(0.0) * 0.5);
            }
        }
    }
}
