//! Die erlaubten Geschwindigkeiten sind ein Vieleck aus Halbebenen. Gesucht ist darin die beste.
use super::{Mate, Ways};
use glam::Vec2;

/// Erlaubt ist alles links von der Geraden
#[derive(Clone, Copy)]
struct Line {
    at: Vec2,
    dir: Vec2,
}
fn det(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

/// Neue Geschwindigkeit. `walls` sind Strecken, das Freie liegt links von a → b, der Körper zählt darin schon mit.
pub fn avoid(w: &Ways, mates: &[Mate], walls: &[(Vec2, Vec2)], dt: f32) -> Vec2 {
    let mut lines: Vec<Line> = walls.iter().filter_map(|(a, b)| wall(w, *a, *b)).collect();
    let fixed = lines.len();
    lines.extend(mates.iter().map(|m| mate(w, m, dt)));
    let want = w.want.clamp_length_max(w.top);
    let (fail, mut v) = plane(&lines, w.top, want, false);
    if fail < lines.len() {
        v = least(&lines, fixed, fail, w.top, v);
    }
    v
}
fn wall(w: &Ways, a: Vec2, b: Vec2) -> Option<Line> {
    let d = b - a;
    let t = ((w.at - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
    let rel = w.at - (a + d * t);
    let inner = Vec2::new(-d.y, d.x).normalize_or_zero();
    let far = rel.length();
    if far > w.top * w.wall + 0.1 || rel.dot(inner) < -0.05 {
        return None;
    }
    let n = if far > 0.02 { rel / far } else { inner };
    Some(Line { at: -n * (far / w.wall), dir: Vec2::new(n.y, -n.x) })
}
fn mate(w: &Ways, m: &Mate, dt: f32) -> Line {
    let (rel, vel) = (m.at - w.at, w.vel - m.vel);
    let r = w.radius + m.radius;
    let d2 = rel.length_squared();
    let (dir, u);
    if d2 > r * r {
        let inv = 1.0 / w.ahead;
        let c = vel - rel * inv;
        let (c2, dot) = (c.length_squared(), c.dot(rel));
        if dot < 0.0 && dot * dot > r * r * c2 {
            // Vor dem Kegel: die runde Kappe
            let l = c2.sqrt().max(1e-6);
            let n = c / l;
            dir = Vec2::new(n.y, -n.x);
            u = n * (r * inv - l);
        } else {
            let leg = (d2 - r * r).sqrt();
            // Genau geradeaus aufeinander zu: beide nach rechts, sonst zögern sie voreinander
            dir = if det(rel, c) > -1e-3 * d2.sqrt() {
                Vec2::new(rel.x * leg - rel.y * r, rel.x * r + rel.y * leg) / d2
            } else {
                -Vec2::new(rel.x * leg + rel.y * r, -rel.x * r + rel.y * leg) / d2
            };
            u = dir * vel.dot(dir) - vel;
        }
    } else {
        // Schon ineinander: sanft auseinander, nicht in einem Schritt
        let inv = 1.0 / dt.max(0.15);
        let c = vel - rel * inv;
        let l = c.length();
        let n = if l > 1e-5 { c / l } else { Vec2::X };
        dir = Vec2::new(n.y, -n.x);
        u = n * (r * inv - l);
    }
    Line { at: w.vel + u * m.share, dir }
}
/// Beste Stelle auf der Geraden `k`, die alle davor einhält
fn line(lines: &[Line], k: usize, top: f32, want: Vec2, toward: bool) -> Option<Vec2> {
    let l = lines[k];
    let dot = l.at.dot(l.dir);
    let disc = dot * dot + top * top - l.at.length_squared();
    if disc < 0.0 {
        return None;
    }
    let (mut lo, mut hi) = (-dot - disc.sqrt(), -dot + disc.sqrt());
    for o in &lines[..k] {
        let (den, num) = (det(l.dir, o.dir), det(o.dir, l.at - o.at));
        if den.abs() < 1e-6 {
            if num < 0.0 {
                return None;
            }
            continue;
        }
        let t = num / den;
        if den >= 0.0 {
            hi = hi.min(t);
        } else {
            lo = lo.max(t);
        }
        if lo > hi {
            return None;
        }
    }
    let t = match toward {
        true if want.dot(l.dir) > 0.0 => hi,
        true => lo,
        false => l.dir.dot(want - l.at).clamp(lo, hi),
    };
    Some(l.at + l.dir * t)
}
/// Rückgabe: erste Gerade, die sich nicht einhalten ließ, und die beste Geschwindigkeit bis dahin
fn plane(lines: &[Line], top: f32, want: Vec2, toward: bool) -> (usize, Vec2) {
    let mut v = if toward { want * top } else { want };
    for (k, l) in lines.iter().enumerate() {
        if det(l.dir, l.at - v) > 0.0 {
            match line(lines, k, top, want, toward) {
                Some(n) => v = n,
                None => return (k, v),
            }
        }
    }
    (lines.len(), v)
}
/// Zu eng: Wände gelten weiter, bei den anderen so wenig verletzen wie möglich
fn least(lines: &[Line], fixed: usize, from: usize, top: f32, mut v: Vec2) -> Vec2 {
    let mut far = 0.0;
    for i in from.max(fixed)..lines.len() {
        let l = lines[i];
        if det(l.dir, l.at - v) <= far {
            continue;
        }
        let mut own = lines[..fixed].to_vec();
        for o in &lines[fixed..i] {
            let d = det(l.dir, o.dir);
            let at = if d.abs() <= 1e-6 {
                if l.dir.dot(o.dir) > 0.0 {
                    continue;
                }
                (l.at + o.at) * 0.5
            } else {
                l.at + l.dir * (det(o.dir, l.at - o.at) / d)
            };
            own.push(Line { at, dir: (o.dir - l.dir).normalize_or_zero() });
        }
        let (fail, n) = plane(&own, top, Vec2::new(-l.dir.y, l.dir.x), true);
        if fail >= own.len() {
            v = n;
        }
        far = det(l.dir, l.at - v);
    }
    v
}
#[cfg(test)]
mod tests {
    use super::{super::Jam, *};

    /// Schritte aller zusammen, Rückgabe: kleinster Abstand je Summe der Radien
    fn walk(at: &mut [Vec2], goal: &[Vec2], steps: usize) -> f32 {
        let mut vel = vec![Vec2::ZERO; at.len()];
        let mut jam = vec![Jam::default(); at.len()];
        let mut close = f32::MAX;
        for _ in 0..steps {
            let mut one = |i: usize| {
                let mut near: Vec<usize> = (0..at.len()).filter(|j| *j != i && at[*j].distance(at[i]) < 6.0).collect();
                near.sort_by(|a, b| at[*a].distance(at[i]).total_cmp(&at[*b].distance(at[i])));
                near.truncate(10);
                let mate = |j: usize| Mate { at: at[j], vel: vel[j], radius: 0.4, share: 0.5 };
                let mates: Vec<Mate> = near.into_iter().map(mate).collect();
                let want = (goal[i] - at[i]).clamp_length_max(1.5);
                let mut w = Ways { at: at[i], vel: vel[i], want, radius: 0.4, top: 2.0, ahead: 2.2, wall: 0.4 };
                w.want = jam[i].turn(vel[i], want, Jam::crowded(&w, &mates), 1.0 / 60.0);
                avoid(&w, &mates, &[], 1.0 / 60.0)
            };
            let next: Vec<Vec2> = (0..at.len()).map(one).collect();
            for i in 0..at.len() {
                vel[i] = next[i];
                at[i] += next[i] / 60.0;
            }
            for i in 0..at.len() {
                close = (0..i).fold(close, |c, j| c.min(at[i].distance(at[j]) / 0.8));
            }
        }
        close
    }
    #[test]
    fn two_pass_each_other() {
        let mut at = [Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0)];
        let goal = [at[1], at[0]];
        assert!(walk(&mut at, &goal, 600) > 0.97);
        assert!(at[0].distance(goal[0]) < 0.1 && at[1].distance(goal[1]) < 0.1, "{at:?}");
    }
    #[test]
    fn circle_swaps_sides() {
        let on = |i: usize| Vec2::from_angle(i as f32 / 40.0 * std::f32::consts::TAU) * 12.0;
        let mut at: Vec<Vec2> = (0..40).map(on).collect();
        let goal: Vec<Vec2> = at.iter().map(|p| -*p).collect();
        let close = walk(&mut at, &goal, 60 * 40);
        assert!(close > 0.85, "{close}");
        let there = at.iter().zip(&goal).filter(|(a, g)| a.distance(**g) < 0.5).count();
        assert!(there >= 38, "{there}");
    }
    #[test]
    fn wall_holds() {
        let (at, want) = (Vec2::new(0.0, 0.1), Vec2::new(1.0, -1.0));
        let w = Ways { at, vel: Vec2::ZERO, want, radius: 0.4, top: 2.0, ahead: 2.0, wall: 0.2 };
        let v = avoid(&w, &[], &[(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0))], 0.016);
        assert!((v.y + 0.5).abs() < 1e-3 && (v.x - 1.0).abs() < 1e-3, "{v}");
    }
}
