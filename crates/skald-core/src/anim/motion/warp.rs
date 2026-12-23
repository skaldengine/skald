//! Den Weg einer Animation so verbiegen, dass sie genau an einer Stelle ankommt: Angriffe, Sprünge, Griffe.
//! Jedes Bild verteilt, was noch fehlt, auf die Zeit, die noch bleibt. Das Ziel darf sich dabei bewegen.
use super::{super::animator::Animator, mixer::wrap_rad};
use glam::Vec3;
use skald_asset::motion::Spot;

#[derive(Clone, Copy, Debug)]
pub struct Warp {
    /// Stelle in der Welt, an der die Figur ankommen soll. Ohne Drehung bleibt die der Animation.
    pub to: Vec3,
    pub yaw: Option<f32>,
    /// Zeit in der Animation: von wann bis wann verbogen wird
    pub from: f32,
    pub until: f32,
    /// So viel weiter oder kürzer als die Animation darf es höchstens werden, Meter. Darüber hinaus bleibt sie zurück
    pub most: f32,
    /// Bisher dazugegeben
    pub paid: Vec3,
}

impl Animator {
    /// Weg (Meter) und Drehung (Bogenmaß) dieses Bildes anpassen. `at`: wo die Figur vor dem Schritt steht
    pub fn bend_way(&mut self, step: Spot, at: Spot, scale: f32, dt: f32) -> Spot {
        let Some(w) = self.warp else { return step };
        let Some(l) = self.layers.last().filter(|l| !l.out) else {
            self.warp = None;
            return step;
        };
        if l.t < w.from {
            return step;
        }
        // Von jetzt bis zum Ziel: was die Animation noch zurücklegt und was nötig ist
        let (now, left) = (l.t - dt * l.speed, (w.until - l.t) / l.speed.max(0.01));
        let own = l.clip.travel(now, w.until);
        let own = Spot { pos: own.pos * scale, ..own };
        let need = at.to(Spot { pos: w.to, yaw: w.yaw.unwrap_or(at.yaw + own.yaw) });
        let share = (dt / (left + dt).max(1e-4)).clamp(0.0, 1.0);
        // Gezählt wird in Weltachsen, denn die Figur dreht sich dabei
        let all = w.paid + at.turn() * (need.pos - own.pos).with_y(0.0);
        let more = (all.clamp_length_max(w.most) - w.paid) * share;
        self.warp = (left > 0.0).then_some(Warp { paid: w.paid + more, ..w });
        let more = at.turn().inverse() * more;
        Spot { pos: step.pos + more, yaw: step.yaw + wrap_rad(need.yaw - own.yaw) * share }
    }
    /// Tempo so wählen, dass die Marke `t` in `secs` Sekunden erreicht ist
    pub fn arrive(&mut self, t: f32, secs: f32) {
        if let Some(l) = self.layers.last_mut().filter(|l| !l.out && t > l.t) {
            l.rush = Some((t, l.speed));
            l.speed = ((t - l.t) / secs.max(0.02)).clamp(0.1, 6.0);
        }
    }
}
impl Animator {
    /// Sekunden bis zum Ende der laufenden Animation, auch wenn sich ihr Tempo unterwegs ändert
    pub fn left(&self) -> Option<f32> {
        let l = self.layers.last().filter(|l| !l.out)?;
        let to = |a: f32, b: f32, s: f32| (b - a).max(0.0) / s.max(0.01);
        Some(match l.rush {
            Some((t, s)) => to(l.t, t, l.speed) + to(t, l.clip.len, s),
            None => to(l.t, l.clip.len, l.speed),
        })
    }
    /// Den Schritt `root` (Meter, Figurachsen) einer Aufnahme ausführen: Drehung auf `yaw` (Grad), Weg zum Ziel verbogen
    pub fn guide(&mut self, root: Vec3, at: Vec3, yaw: &mut f32, scale: f32, dt: f32) -> Vec3 {
        let turned = std::mem::take(&mut self.turned);
        if turned == 0.0 && self.warp.is_none() {
            return root;
        }
        let s = self.bend_way(Spot { pos: root, yaw: turned }, Spot { pos: at, yaw: yaw.to_radians() }, scale, dt);
        *yaw += s.yaw.to_degrees();
        // Der Schritt zählt ab der alten Richtung
        Spot { pos: Vec3::ZERO, yaw: -s.yaw }.turn() * s.pos
    }
}
