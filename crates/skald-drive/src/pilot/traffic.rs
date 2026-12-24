//! Andere Autos: Lücke suchen, Abstand halten, Platz lassen.
use super::{Other, Pilot};
use crate::track::{Line, Pace, Road};

/// Langsamer gilt ein anderes Auto als abgestellt, m/s
const STILL: f32 = 0.5;
/// So schnell geht es an einem vorbei, das im Weg steht
const CREEP: f32 = 3.0;

impl Pilot {
    /// Querlage und Höchsttempo wegen anderer Autos
    #[allow(clippy::too_many_arguments)]
    pub(super) fn traffic(
        &mut self,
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
        let (mut want, mut most) = (line, f32::MAX);
        match self.behind(r, s, t, v, room, half, near, l) {
            Some(Rear::Guard(x)) => want = x,
            Some(Rear::Yield(x)) => (want, most) = (x, l.read(&pace.v, s) * 0.93),
            None => (),
        }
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
            // Auf einer langen Geraden bleibt man im Windschatten, bis das Ausscheren gerade noch reicht
            let tow = v > 35.0 && gap > 6.0 + (v - o.v).max(0.0) * 1.2 && straight(l, r, s, v * 2.2, 0.003);
            match best {
                _ if tow && o.t.abs() < room && (o.t - line).abs() < 5.0 => want = o.t,
                Some(x) if faster && blocked => want = x,
                Some(_) if !blocked && faster => want = if (o.t - line).abs() < clear { here } else { line },
                _ => (),
            }
            // Solange er nicht vorbei kann, Abstand halten
            if (o.t - t).abs() < half + o.half.y + 0.15 {
                let safe = 1.2 + (1.0 - brave) * 2.5 + v * 0.05 * (1.4 - brave);
                let left = gap - safe;
                // Von weit her so, dass die Bremse reicht
                let ends = o.v + if left < 0.0 { left * 1.6 } else { (left * 0.9).min((left * 14.0).sqrt()) };
                // An einem, der steht, tastet er sich langsam vorbei, solange noch Platz zum Lenken ist, und so, dass er
                // einen Meter davor noch halten kann
                let creep = if o.v.abs() < STILL && best.is_some() { (gap - 1.0).max(0.0) * 4.0 } else { 0.0 };
                let creep = creep.sqrt().min(CREEP);
                most = most.min(ends.max(creep));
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
    /// Bremst ihn einer, der selbst nicht mehr weiterfährt? Darauf zu warten hilft nicht
    pub(super) fn jammed(&self, r: &Road, s: f32, long: f32, most: f32, near: &[Other]) -> bool {
        let close = |o: &Other| (0.0..long + o.half.x + 5.0).contains(&r.gap(s, o.s));
        most < CREEP + 0.1 && near.iter().any(|o| o.v.abs() < STILL && close(o))
    }
    /// Abstand zum nächsten, der vor ihm oder neben ihm steht und ihm im Weg ist
    pub(super) fn standing(&self, r: &Road, s: f32, t: f32, long: f32, half: f32, near: &[Other]) -> Option<f32> {
        near.iter()
            .filter(|o| o.v.abs() < STILL && (o.t - t).abs() < half + o.half.y + 1.0)
            .map(|o| r.gap(s, o.s) - long - o.half.x)
            .filter(|d| (-2.0 * long - 1.0..long * 5.0).contains(d))
            .min_by(f32::total_cmp)
    }
    /// Wer von hinten kommt: Dem Überrunder macht er Platz, gegen jeden anderen macht er vor der Kurve innen zu.
    /// Einmal, dann bleibt er dort, bis die Kurve da ist
    #[allow(clippy::too_many_arguments)]
    fn behind(
        &mut self,
        r: &Road,
        s: f32,
        t: f32,
        v: f32,
        room: f32,
        half: f32,
        near: &[Other],
        l: &Line,
    ) -> Option<Rear> {
        let rear = |far: f32| {
            let all = near.iter().map(|o| (r.gap(s, o.s), o)).filter(|(d, _)| (-far..0.0).contains(d));
            all.max_by(|a, b| a.0.total_cmp(&b.0))
        };
        let clear = |o: &Other| half + o.half.y + 0.6;
        if let Some((_, o)) = rear(35.0).filter(|(_, o)| r.desc.closed && o.lead > r.len * 0.5 && o.v > v - 3.0) {
            self.guard.0 = 0.0;
            // In der Kurve bleibt er, wo man ihn erwartet
            if !straight(l, r, s, v * 0.8, 0.006) {
                return None;
            }
            let away = if o.t > t { -1.0 } else { 1.0 };
            let to = [o.t + away * clear(o), o.t - away * clear(o)].into_iter().find(|x| x.abs() < room)?;
            return Some(Rear::Yield(to));
        }
        // Zwei, die sich seit Langem folgen, fahren einfach: Nur wer aufholt, wird abgewehrt
        let chased = rear(16.0).is_some_and(|(d, o)| d < -half * 4.0 && o.v > v - 0.3 + (-d - 8.0).max(0.0) * 0.12);
        let here = l.read(&l.k, s).abs();
        if self.guard.0 != 0.0 {
            if here > 0.005 || self.guard.1 > 6.0 {
                self.guard = (0.0, 0.0);
                return None;
            }
            return Some(Rear::Guard(self.guard.0 * self.cover(room)));
        }
        // Zögerliche lassen es, und nach einem Mal ist eine Weile Ruhe
        if !chased || self.mood.brave < 0.35 || self.guard.1 < 4.0 || v < 20.0 || here > 0.003 {
            return None;
        }
        let next = (2..16).map(|i| l.read(&l.k, r.wrap(s + v * 0.25 * i as f32))).find(|k| k.abs() > 0.008)?;
        self.guard = (next.signum(), 0.0);
        Some(Rear::Guard(self.guard.0 * self.cover(room)))
    }
    /// So weit innen, dass daneben keiner mehr hineinpasst
    fn cover(&self, room: f32) -> f32 {
        (room - 1.2).max(0.0) * (0.5 + 0.5 * self.mood.brave)
    }
}
/// Was der Verkehr hinter ihm verlangt: innen zu, oder zur Seite und etwas langsamer
enum Rear {
    Guard(f32),
    Yield(f32),
}
/// Bleibt die Linie auf den nächsten Metern gerade?
fn straight(l: &Line, r: &Road, s: f32, far: f32, much: f32) -> bool {
    (0..6).all(|i| l.read(&l.k, r.wrap(s + far * i as f32 / 5.0)).abs() < much)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CarDesc, Surfaces,
        pilot::Mood,
        track::{Skill, TrackDesc, line, pace},
    };
    use glam::Vec2;
    /// Wunsch quer zur Straße auf einer Geraden vor einer Kurve, deren Seite, und das höchste Tempo
    fn asked(back: f32, v: f32, lead: f32) -> (f32, f32, f32, f32) {
        let text = include_str!("../../tests/ring.toml");
        let r = Road::new(&TrackDesc::parse(text).unwrap(), &Surfaces::default(), &|_, _| 0.0).unwrap();
        let l = line::best(&r, 1.25);
        let (d, t) = CarDesc::preset("gt").unwrap();
        let p = pace(&l, &Skill::of(&d, &t, 0.0), 0.9, &|_| 1.0);
        // Gerade genug zum Ausweichen, und die nächste Kurve so nah, dass er sie bei diesem Tempo schon sieht
        let next = |s: f32| (2..16).map(|i| l.read(&l.k, r.wrap(s + 10.0 * i as f32))).find(|k| k.abs() > 0.008);
        let (s, side) = (0..r.len as usize)
            .map(|s| s as f32)
            .filter(|s| straight(&l, &r, *s, 40.0, 0.003))
            .find_map(|s| next(s).map(|k| (s, k.signum())))
            .unwrap();
        let mut who = Pilot::new(Mood { brave: 0.8, ..Default::default() }, 3);
        who.guard.1 = 9.0;
        let line = l.read(&l.t, s);
        let o = Other { s: r.wrap(s - back), t: line, v, half: Vec2::new(2.2, 0.95), lead };
        let (want, most) = who.traffic(&r, s, line, 40.0, line, 4.3, 0.95, 2.2, &[o], &p, &l);
        (want, line, side, most)
    }
    #[test]
    fn it_closes_the_inside_and_lets_lappers_by() {
        let (want, _, side, most) = asked(9.0, 42.0, -9.0);
        assert!(want * side > 1.5 && most == f32::MAX, "{want} {side} {most}");
        let (want, line, _, _) = asked(9.0, 36.0, -9.0);
        assert_eq!(want, line, "a slower one is no danger");
        let (want, line, _, most) = asked(20.0, 45.0, 5000.0);
        assert!((want - line).abs() > 1.9 && most < f32::MAX, "{want} {line} {most}");
    }
}
