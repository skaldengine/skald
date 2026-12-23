//! Andere Autos: Lücke suchen, Abstand halten, Platz lassen.
use super::{Other, Pilot};
use crate::track::{Line, Pace, Road};

impl Pilot {
    /// Querlage und Höchsttempo wegen anderer Autos
    #[allow(clippy::too_many_arguments)]
    pub(super) fn traffic(
        &self,
        r: &Road,
        s: f32,
        t: f32,
        v: f32,
        line: f32,
        room: f32,
        half: f32,
        long: f32,
        near: &[Other],
        pace: &Pace,
        l: &Line,
    ) -> (f32, f32) {
        let mut want = line;
        let mut most = f32::MAX;
        let brave = self.mood.brave;
        let here = line + self.aside;
        // Nächster vor uns, der im Weg ist
        let ahead = near
            .iter()
            .map(|o| (r.gap(s, o.s) - long - o.half.x, o))
            .filter(|(d, o)| *d > -1.0 && *d < 10.0 + (v - o.v).max(0.0) * 2.2 + v * 0.35)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((gap, o)) = ahead {
            let clear = half + o.half.y + 0.45;
            let mine = l.read(&pace.v, s);
            let faster = mine > o.v + 0.5 - brave || v > o.v + 1.0;
            let bend = l.read(&l.k, r.wrap(s + v * 1.2));
            let free = |x: f32| {
                x.abs() < room
                    && near.iter().all(|q| {
                        let d = r.gap(s, q.s);
                        d < -long - q.half.x - 1.0 || d > gap + 22.0 || (q.t - x).abs() > half + q.half.y + 0.2
                    })
            };
            let sides = [o.t - clear, o.t + clear];
            // Innen in der nächsten Kurve zählt, und wer schon neben ihm ist, bleibt dort
            let cost =
                |x: f32| (x - here).abs() - 1.5 * (x - o.t).signum() * bend.signum() * (bend.abs() * 100.0).min(1.0);
            let best = sides.into_iter().filter(|x| free(*x)).min_by(|a, b| cost(*a).total_cmp(&cost(*b)));
            let blocked = (o.t - here).abs() < clear;
            match best {
                Some(x) if faster && blocked => want = x,
                Some(_) if !blocked && faster => want = if (o.t - line).abs() < clear { here } else { line },
                _ => (),
            }
            // Solange er nicht vorbei kann, Abstand halten
            if (o.t - t).abs() < half + o.half.y + 0.15 {
                let safe = 1.2 + (1.0 - brave) * 2.5 + v * 0.05 * (1.4 - brave);
                let left = gap - safe;
                // Von weit her so, dass die Bremse reicht
                most = o.v + if left < 0.0 { left * 1.6 } else { (left * 0.9).min((left * 14.0).sqrt()) };
            }
        }
        // Neben uns: Platz lassen
        for o in near {
            let d = r.gap(s, o.s).abs();
            if d < long + o.half.x + 0.8 {
                let clear = half + o.half.y + 0.35;
                if o.t > t { want = want.min(o.t - clear) } else { want = want.max(o.t + clear) }
            }
        }
        (want.clamp(-room - 0.3, room + 0.3), most.max(0.0))
    }
}
