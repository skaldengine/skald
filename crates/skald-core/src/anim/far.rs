//! Wer weit weg ist, bekommt seltener eine neue Haltung. Dazwischen gleitet er von der vorigen zur letzten, sodass er
//! nicht ruckelt, nur einen Wimpernschlag hinterher ist.
use super::Animator;
use glam::{Mat4, Quat, Vec3};

/// Länger als so darf keine Haltung stehen bleiben, Sekunden
const LONGEST: f32 = 0.07;

#[derive(Clone, Default)]
pub(super) struct Far {
    /// Vorige und letzte Haltung, von der Figur aus gesehen
    from: Vec<(Quat, Vec3)>,
    to: Vec<(Quat, Vec3)>,
    /// Waffen in den Händen
    held: [Mat4; 2],
    /// Seit der letzten Haltung, und wie lange die nächste voraussichtlich auf sich warten lässt
    wait: f32,
    count: u32,
    on: bool,
}
/// Ort, Blickrichtung und Größe der Figur
#[derive(Clone, Copy)]
pub struct Stand {
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
}
impl Stand {
    fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw.to_radians())
    }
}

impl Animator {
    /// Ist es Zeit für eine neue Haltung, wenn nur jedes `every`-te Bild eine bekommt? Dann, für wie viele Sekunden.
    /// Sonst zeigt die Figur etwas zwischen den letzten beiden. `id` verteilt viele Figuren auf die Bilder.
    pub fn due(&mut self, every: u32, id: u32, dt: f32, s: Stand) -> Option<f32> {
        if every <= 1 || self.is_fresh() {
            let wait = self.far.as_mut().filter(|f| f.on).map_or(0.0, |f| {
                f.on = false;
                std::mem::take(&mut f.wait)
            });
            return Some(dt + wait);
        }
        let f = self.far.get_or_insert_with(Default::default);
        if !f.on {
            // Erst einmal versetzt anfangen, damit nicht alle im selben Bild dran sind
            (f.on, f.count, f.wait) = (true, id % every, 0.0);
            f.from.clear();
        }
        f.count += 1;
        f.wait += dt;
        if f.from.is_empty() || f.count >= every || f.wait + dt > LONGEST {
            return Some(f.wait);
        }
        let k = f.count as f32 / every as f32;
        self.past.clone_from(&self.global);
        self.between(k, s);
        None
    }
    /// Nach dem Rechnen: die neue Haltung merken und von der gezeigten aus dorthin gleiten
    pub fn rested(&mut self, every: u32, s: Stand) {
        let Some(mut f) = self.far.take().filter(|f| f.on) else { return };
        let (q, back) = (s.turn(), s.turn().inverse());
        let first = f.from.is_empty();
        std::mem::swap(&mut f.from, &mut f.to);
        f.to.clear();
        f.to.extend(self.global.iter().map(|g| (back * g.0, back * (g.1 - s.pos))));
        if first {
            f.from.clone_from(&f.to);
        }
        for k in 0..2 {
            let (r, p) = self.global[self.rig.arm[k].c];
            f.held[k] = Mat4::from_rotation_translation(r, p).inverse() * self.weapon[k];
        }
        // Der Versatz vom Anfang gilt nur einmal
        (f.count, f.wait) = (0, 0.0);
        self.far = Some(f);
        debug_assert!(q.is_normalized() && every > 1);
        self.between(0.0, s);
    }
    fn between(&mut self, k: f32, s: Stand) {
        let Some(f) = self.far.take() else { return };
        let q = s.turn();
        for ((g, a), b) in self.global.iter_mut().zip(&f.from).zip(&f.to) {
            *g = ((q * a.0.lerp(b.0, k)).normalize(), s.pos + q * a.1.lerp(b.1, k));
        }
        for i in 0..2 {
            let (r, p) = self.global[self.rig.arm[i].c];
            self.weapon[i] = Mat4::from_rotation_translation(r, p) * f.held[i];
        }
        self.far = Some(f);
        self.write_skin(s.scale);
    }
}
