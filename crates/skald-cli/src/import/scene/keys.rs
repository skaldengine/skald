//! Lagen eines bewegten Dings: Zwischenwerte, die sich von selbst ergeben, fallen weg.
use glam::{Quat, Vec3};

/// Abstand vom Platz in der Szene, in dessen Achsen
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub t: f32,
    pub pos: Vec3,
    pub turn: Quat,
    pub size: f32,
}
/// So viel darf jede Stelle abweichen: Meter, Bogenmaß und Anteil der Größe
const FAR: f32 = 0.001;
const TURN: f32 = 0.004;
const SIZE: f32 = 0.002;
/// So viele Lagen werden höchstens zusammen betrachtet. Sonst dauerte es bei langen Animationen ewig
const BLOCK: usize = 256;

impl Key {
    pub const REST: Self = Self { t: 0.0, pos: Vec3::ZERO, turn: Quat::IDENTITY, size: 1.0 };
    /// 1 = gerade noch nicht zu sehen
    fn off(&self, o: &Self) -> f32 {
        let turn = angle(self.turn, o.turn) / TURN;
        (self.pos.distance(o.pos) / FAR).max(turn).max((self.size - o.size).abs() / SIZE)
    }
    pub fn near(&self, o: &Self) -> bool {
        self.off(o) < 2.0
    }
    /// Fehlt in `keys` nur das letzte Bild, das dem ersten gleicht? Viele Programme lassen es bei einer Runde weg.
    /// `frame`: So viele Lagen gehören zu einem Bild
    pub fn closes(keys: &[Self], frame: usize) -> bool {
        let n = keys.len();
        if frame == 0 || n < 8 * frame {
            return false;
        }
        let (last, step) = (&keys[n - 1], keys[n - 1 - frame].off(&keys[n - 1]));
        // Es muss am Ende noch in Bewegung sein, und bis zum Anfang fehlt nicht mehr als ein Bild
        step > 1.0 && last.off(&keys[0]) < 1.5 * step
    }
    /// Lage zur Zeit `t` auf dem Weg durch `keys`
    pub fn along(keys: &[Self], t: f32) -> Self {
        match keys.partition_point(|k| k.t <= t) {
            0 => keys[0],
            i if i == keys.len() => keys[i - 1],
            i => keys[i - 1].between(&keys[i], t),
        }
    }
    fn between(&self, o: &Self, t: f32) -> Self {
        let k = (t - self.t) / (o.t - self.t).max(1e-6);
        Self {
            t,
            pos: self.pos.lerp(o.pos, k),
            turn: self.turn.slerp(o.turn, k),
            size: self.size + (o.size - self.size) * k,
        }
    }
}
/// Winkel zwischen zwei Drehungen. Auch ganz kleine stimmen, anders als über den Kosinus
fn angle(a: Quat, b: Quat) -> f32 {
    let d = a.inverse() * b;
    2.0 * d.xyz().length().atan2(d.w.abs())
}
/// Nur die Lagen, ohne die es anders aussähe
pub fn thin(all: &[Key]) -> Vec<Key> {
    let n = all.len();
    if n < 2 {
        return all.to_vec();
    }
    let mut keep = vec![false; n];
    let mut todo: Vec<(usize, usize)> = (0..n - 1).step_by(BLOCK).map(|a| (a, (a + BLOCK).min(n - 1))).collect();
    while let Some((a, b)) = todo.pop() {
        (keep[a], keep[b]) = (true, true);
        let far = |k: usize| all[k].off(&all[a].between(&all[b], all[k].t));
        let worst = (a + 1..b).map(|k| (k, far(k))).max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((k, _)) = worst.filter(|w| w.1 > 1.0) {
            todo.extend([(a, k), (k, b)]);
        }
    }
    let mut out: Vec<Key> = all.iter().zip(keep).filter(|k| k.1).map(|k| *k.0).collect();
    // Steht alles still, genügt eine
    if out.iter().all(|k| k.off(&out[0]) < 1.0) {
        out.truncate(1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn track(n: usize, f: impl Fn(f32) -> Key) -> Vec<Key> {
        (0..n).map(|k| f(k as f32 / 60.0)).collect()
    }
    #[test]
    fn only_corners_stay() {
        let bend = |t: f32| Key { t, pos: Vec3::X * t.min(1.0), ..Key::REST };
        let k = thin(&track(121, bend));
        assert_eq!(k.iter().map(|k| k.t).collect::<Vec<_>>(), [0.0, 1.0, 2.0]);
        assert_eq!(thin(&track(100, |t| Key { t, ..Key::REST })).len(), 1);
    }
    #[test]
    fn a_round_may_lack_its_last_picture() {
        // Eine Runde in 24 Bildern, das 25. fehlt. Je Bild zwei Lagen
        let turn =
            |t: f32| Key { t, turn: Quat::from_rotation_y(t * 60.0 / 48.0 * std::f32::consts::TAU), ..Key::REST };
        let all = track(47, turn);
        assert!(Key::closes(&all, 2) && !Key::closes(&all[..40], 2) && !Key::closes(&all, 46));
        let away = track(47, |t| Key { t, pos: Vec3::X * t, ..Key::REST });
        assert!(!Key::closes(&away, 2));
    }
    #[test]
    fn a_wheel_keeps_turning_the_right_way() {
        let spin = |t: f32| Key { t, turn: Quat::from_rotation_x(9.0 * t), ..Key::REST };
        let all = track(1000, spin);
        let k = thin(&all);
        assert!(k.len() < 150, "{}", k.len());
        for a in &all {
            assert!(angle(Key::along(&k, a.t).turn, a.turn) < 0.01, "{}", a.t);
        }
    }
}
