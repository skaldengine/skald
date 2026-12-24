//! Welche Zonen als Nächste kommen: Wer schnell ist, dem kommen sie früher entgegen, wer durch ein Fernglas sieht, dem
//! auch die fernen, und entsteht viel zugleich, zuerst das, worauf die Kamera zugeht. Alles hängt nur an der Kamera, also
//! verläuft jeder Lauf gleich.
use super::{SLACK, State, Turn, World, Zone};
use crate::scene::ZoneDesc;
use glam::Vec3;
use skald_render::Camera;

/// So viele Sekunden sieht die Welt voraus: länger, als eine Zone zum Entstehen braucht
const AHEAD: f32 = 4.0;
/// Und höchstens so viele Meter
const REACH: f32 = 1200.0;
/// Wer langsamer ist, in m/s, bei dem genügt `near`
const SLOW: f32 = 4.0;
/// So träge folgt das gemessene Tempo dem wirklichen, in Sekunden
const LAG: f32 = 0.4;
/// So viele Zonen entstehen zugleich
const BUSY: usize = 4;
/// Wer so nah ist, wartet auf keine andere, als Anteil von `near`
const CLOSE: f32 = 0.4;
/// So hoch über einer Zone zählt noch der Abstand am Boden
const LOW: f32 = 60.0;
/// So lange bleibt eine Zone mit Fernsicht noch, wenn sie zu weit weg ist: Wer das Fernglas kurz absetzt oder umkehrt,
/// findet sie noch vor
const LINGER: u32 = 240;
/// Ein engerer Blick holt heran, in Grad
const WIDE: f32 = 40.0;
/// Weiter holt auch das stärkste Fernglas keine Zone heran
const ZOOM: f32 = 8.0;

impl Zone {
    /// Ist die Kamera weit genug fort, und das lange genug?
    pub(super) fn is_left(&self, t: &Turn) -> bool {
        t.away > self.desc.near * SLACK + 20.0 && (t.now || !self.desc.is_auto() || self.face.idle > LINGER)
    }
}
impl World {
    pub(super) fn follow_speed(&mut self, eye: Vec3, jumped: bool) {
        let v = &mut self.horizon.speed;
        if jumped {
            *v = Vec3::ZERO;
        } else if self.dt > 0.0 {
            *v += ((eye - self.eye) / self.dt - *v) * (1.0 - (-self.dt / LAG).exp());
        }
    }
    /// Zu jeder Zone, wie weit sie weg ist und ob sie anfangen darf
    pub(super) fn turns(&mut self, now: bool) -> Vec<Turn> {
        let (eye, way) = (self.eye, way(self.horizon.speed));
        let mut all: Vec<Turn> = Vec::with_capacity(self.zones.len());
        for k in 0..self.zones.len() {
            let d = &self.zones[k].desc;
            let more = self.panes.more.iter().map(|m| d.distance(m.0.pos));
            let away = more.fold(seen(d, &self.cam, eye, way), f32::min).min(self.others.distance(d));
            let now = now || self.others.hurry(d);
            let far = away > d.near;
            let idle = &mut self.zones[k].face.idle;
            *idle = if far { idle.saturating_add(1) } else { 0 };
            all.push(Turn { away, go: !far, now });
        }
        self.queue(&mut all);
        all
    }
    /// Wollen mehr anfangen, als zugleich entstehen sollen, kommen die dringendsten zuerst
    fn queue(&self, all: &mut [Turn]) {
        if self.others.everywhere {
            // Wohin die Kamera sieht, ist bei jedem Mitspieler anders
            return;
        }
        let coming = self.zones.iter().filter(|z| matches!(z.state, State::Coming(..))).count();
        let look = (self.cam.target - self.cam.pos).normalize_or(Vec3::NEG_Z);
        let mut want = vec![];
        for (k, z) in self.zones.iter().enumerate() {
            let t = &all[k];
            let d = z.desc.distance(self.eye);
            if t.go && !t.now && matches!(z.state, State::Away) && d > z.desc.near * CLOSE {
                let behind = (z.desc.pos - self.eye).dot(look) < 0.0;
                want.push((t.away + if behind { d * 2.0 } else { d }, k));
            }
        }
        let room = BUSY.saturating_sub(coming);
        if want.len() > room {
            want.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            want[room..].iter().for_each(|w| all[w.1].go = false);
        }
    }
}
/// Der Weg, den die Kamera bei diesem Tempo gleich nimmt
fn way(speed: Vec3) -> Vec3 {
    if speed.length() < SLOW { Vec3::ZERO } else { (speed * AHEAD).clamp_length_max(REACH) }
}
/// Abstand, der für diese Zone zählt: der kleinste auf dem Weg, von oben und durch ein Fernglas gesehen
fn seen(z: &ZoneDesc, cam: &Camera, eye: Vec3, way: Vec3) -> f32 {
    let d = nearest(z, eye, way);
    if !z.is_auto() {
        return d;
    }
    let high = (eye.y.min(eye.y + way.y) - z.pos.y - LOW).max(0.0);
    d.hypot(high) / zoom(z, cam, eye)
}
/// Kleinster Abstand zwischen `eye` und dem Ende von `way`. Er fällt erst und steigt dann, denn eine Zone ist ein Rechteck
fn nearest(z: &ZoneDesc, eye: Vec3, way: Vec3) -> f32 {
    let (here, long) = (z.distance(eye), way.length());
    // Auch am Ende des Wegs noch zu weit: Dann ist gleich, wie weit genau
    if long == 0.0 || here - long > z.near * SLACK + 20.0 {
        return here - long;
    }
    let at = |t: f32| z.distance(eye + way * t);
    let (mut a, mut b) = (0.0f32, 1.0f32);
    for _ in 0..14 {
        let third = (b - a) / 3.0;
        if at(a + third) <= at(b - third) { b -= third } else { a += third }
    }
    here.min(at((a + b) * 0.5)).min(at(1.0))
}
/// So viel näher zeigt die Kamera diese Zone, 1 = nicht näher als sonst
fn zoom(z: &ZoneDesc, cam: &Camera, eye: Vec3) -> f32 {
    if cam.fov >= WIDE {
        return 1.0;
    }
    let half = (cam.fov.max(0.1) * 0.5).to_radians().tan();
    let look = (cam.target - cam.pos).normalize_or(Vec3::NEG_Z);
    let (to, size) = (z.pos - eye, z.size[0].hypot(z.size[1]) * 0.5);
    let along = to.dot(look);
    let beside = (to - look * along).length() - size;
    // Ein Bild ist breiter als hoch, und gleich schwenkt die Kamera weiter
    let shown = along + size > 0.0 && beside < along.max(0.0) * half * 2.5;
    if shown { ((WIDE * 0.5).to_radians().tan() / half).min(ZOOM) } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn zone(x: f32, stand_in: &str) -> ZoneDesc {
        let pos = Vec3::new(x, 0.0, 0.0);
        ZoneDesc { scene: "a".into(), pos, size: [40.0; 2], near: 100.0, stand_in: stand_in.into() }
    }
    #[test]
    fn who_is_fast_looks_further_ahead() {
        let (z, eye) = (zone(300.0, ""), Vec3::Y * 2.0);
        assert_eq!(nearest(&z, eye, way(Vec3::X * 3.0)), 280.0, "walking changes nothing");
        assert!((nearest(&z, eye, way(Vec3::X * 40.0)) - 120.0).abs() < 1.0);
        assert!(nearest(&z, eye, way(Vec3::X * 100.0)) < 1.0, "it lies on the way, not at its end");
        assert_eq!(nearest(&z, eye, way(Vec3::X * -100.0)), 280.0);
        assert!(nearest(&zone(9000.0, ""), eye, way(Vec3::X * 1000.0)) > 7000.0);
    }
    #[test]
    fn from_above_the_far_view_is_enough() {
        let up = Vec3::Y * 400.0;
        let cam = Camera::default();
        assert_eq!(seen(&zone(0.0, ""), &cam, up, Vec3::ZERO), 0.0);
        assert_eq!(seen(&zone(0.0, "auto"), &cam, up, Vec3::ZERO), 340.0);
        assert_eq!(seen(&zone(0.0, "auto"), &cam, Vec3::Y * 30.0, Vec3::ZERO), 0.0);
    }
    #[test]
    fn binoculars_bring_a_zone_closer() {
        let to = |x: f32| Camera { pos: Vec3::ZERO, target: Vec3::X * x, fov: 5.0, ..Default::default() };
        let z = zone(620.0, "auto");
        assert!((seen(&z, &to(1.0), Vec3::ZERO, Vec3::ZERO) - 75.0).abs() < 0.1);
        assert_eq!(seen(&z, &to(-1.0), Vec3::ZERO, Vec3::ZERO), 600.0);
    }
}
