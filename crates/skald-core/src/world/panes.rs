//! Geteilter Bildschirm: bis zu vier Kameras auf dieselbe Welt. Die erste ist immer `cam`, ohne die anderen kostet das
//! hier nichts.
use super::World;
use glam::{Mat3, Vec3};
use skald_render::{Camera, Part};

/// Mehr teilen sich keinen Bildschirm
pub const MOST: usize = 4;

/// Wie die Bilder liegen
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Layout {
    /// Zwei nebeneinander, drei als ein breites über zweien, vier als Viertel
    #[default]
    Auto,
    Columns,
    Rows,
}
impl Layout {
    pub const NAMES: [&str; 3] = ["auto", "columns", "rows"];
    pub fn of(n: &str) -> Option<Self> {
        [Self::Auto, Self::Columns, Self::Rows].into_iter().zip(Self::NAMES).find(|l| l.1 == n).map(|l| l.0)
    }
    /// x, y, Breite, Höhe je Bild als Anteil am Ganzen
    pub fn rects(self, n: usize) -> Vec<[f32; 4]> {
        let row = |y: f32, h: f32, k: usize| (0..k).map(move |i| [i as f32 / k as f32, y, 1.0 / k as f32, h]);
        match (self, n) {
            (_, 0 | 1) => vec![[0.0, 0.0, 1.0, 1.0]],
            (Self::Columns, n) | (Self::Auto, n @ 2) => row(0.0, 1.0, n).collect(),
            (Self::Rows, n) => (0..n).map(|i| [0.0, i as f32 / n as f32, 1.0, 1.0 / n as f32]).collect(),
            (Self::Auto, n) => row(0.0, 0.5, n / 2).chain(row(0.5, 0.5, n.div_ceil(2))).collect(),
        }
    }
}
/// Kameras ab der zweiten, mit dem harten Schnitt dieses Bildes
#[derive(Clone, Default)]
pub struct Panes {
    pub more: Vec<(Camera, bool)>,
    pub layout: Layout,
    /// Strich zwischen den Bildern, Punkte bei 1080 Zeilen
    pub gap: f32,
    /// Dinge, die eine Kamera nicht zeigt, je Kamera ein Bit. Ihr Schatten bleibt
    pub unseen: Vec<(u32, u8)>,
    /// Das letzte Bild ist ein Rückspiegel, der über den anderen liegt: x, y, Breite, Höhe als Anteil am Ganzen
    pub mirror: Option<[f32; 4]>,
    /// Durch welche gerade gesehen wird
    pub now: usize,
    /// Wackeln einzelner Bilder, zusätzlich zu dem, das alle trifft
    pub shake: [f32; MOST],
    /// Server: Hier stehen die Figuren der Spieler, die woanders zusehen
    pub guests: Vec<Vec3>,
    /// Dieses Programm schaut nur zu, was in der Welt geschieht, entscheidet ein Server
    pub follows: bool,
}
impl Panes {
    pub fn count(&self) -> usize {
        self.more.len() + 1
    }
    pub fn hide(&mut self, id: u32, view: usize, on: bool) {
        let bit = 1u8 << view;
        let k = self.unseen.iter().position(|u| u.0 == id).unwrap_or_else(|| {
            self.unseen.push((id, 0));
            self.unseen.len() - 1
        });
        let u = &mut self.unseen[k].1;
        *u = if on { *u | bit } else { *u & !bit };
        self.unseen.retain(|u| u.1 != 0);
    }
    pub(crate) fn hides(&self, id: u32) -> bool {
        !self.unseen.is_empty() && self.unseen.iter().any(|u| u.0 == id && u.1 >> self.now & 1 == 1)
    }
}
impl World {
    /// Bildschirm in `n` Bilder teilen. Neue Kameras beginnen dort, wo die erste steht
    pub fn split(&mut self, n: usize, layout: Layout, gap: f32) {
        let (cam, mirror) = (self.cam, self.panes.mirror.take());
        let seen = mirror.and_then(|_| self.panes.more.pop());
        self.panes.more.resize_with(n.clamp(1, MOST) - 1, || (cam, true));
        // Vier Bilder füllen alles, dann ist für einen Spiegel kein Platz
        if let Some(c) = seen.filter(|_| n < MOST) {
            self.panes.more.push(c);
            self.panes.mirror = mirror;
        }
        (self.panes.layout, self.panes.gap) = (layout, gap);
        self.match_eyes();
    }
    /// Kamera eines Bildes, ab 0
    pub fn cam_of(&mut self, k: usize) -> Option<&mut Camera> {
        if k == 0 { Some(&mut self.cam) } else { self.panes.more.get_mut(k - 1).map(|m| &mut m.0) }
    }
    /// Dasselbe zum Lesen, auch während durch eine andere gesehen wird. Ein Bild, das es nicht gibt, ist das erste
    pub(crate) fn eye_of(&self, k: usize) -> &Camera {
        let first = || self.panes.now.checked_sub(1).map_or(&self.cam, |n| &self.panes.more[n].0);
        if k == self.panes.now {
            return &self.cam;
        }
        k.checked_sub(1).and_then(|k| self.panes.more.get(k)).map_or_else(first, |m| &m.0)
    }
    /// Nur eines der Bilder wackeln lassen
    pub fn shake_view(&mut self, k: usize, a: f32) {
        if self.panes.more.is_empty() {
            return self.shake(a);
        }
        if let Some(s) = self.panes.shake.get_mut(k) {
            *s = (*s + a).min(1.4);
        }
    }
    pub(crate) fn calm(&mut self, secs: f32) {
        for s in self.panes.shake.iter_mut().chain([&mut self.shake]) {
            *s = (*s - secs * 1.9).max(0.0);
        }
    }
    pub fn cut_view(&mut self, k: usize) {
        match k {
            0 => self.cut = true,
            k => self.panes.more.get_mut(k - 1).into_iter().for_each(|m| m.1 = true),
        }
    }
    /// Schnitt in allen Bildern, oder in keinem
    pub fn cut_all(&mut self, on: bool) {
        self.cut = on;
        self.panes.more.iter_mut().for_each(|m| m.1 = on);
    }
    /// Die Kamera `k` an die Stelle der ersten setzen, um durch sie zu sehen. Noch einmal gerufen kommt alles zurück
    pub fn look_through(&mut self, k: usize) {
        if let Some(m) = k.checked_sub(1).and_then(|k| self.panes.more.get_mut(k)) {
            std::mem::swap(&mut self.cam, &mut m.0);
            std::mem::swap(&mut self.cut, &mut m.1);
            self.panes.now = if self.panes.now == k { 0 } else { k };
        }
        if let Some(p) = &mut self.flat {
            let p = &mut **p;
            k.checked_sub(1).and_then(|k| p.others.get_mut(k)).into_iter().for_each(|o| std::mem::swap(&mut p.eye, o));
        }
    }
    /// Lage eines Bildes in den Einheiten der Oberfläche
    pub fn pane(&self, k: usize) -> [f32; 4] {
        let r = self.panes.rects().get(k).copied().unwrap_or([0.0, 0.0, 1.0, 1.0]);
        [r[0] * self.ui.width, r[1] * 1080.0, r[2].abs() * self.ui.width, r[3] * 1080.0]
    }
    /// Größe eines Bildes in Bildpunkten, `out` ist die des Bildschirms
    pub fn pane_size(&self, k: usize, out: [u32; 2]) -> [u32; 2] {
        self.panes.rects().get(k).map_or(out, |r| Part::new(*r, out, false).size)
    }
    /// Welches Bild an dieser Stelle des Bildschirms liegt
    pub fn pane_at(&self, x: f32, y: f32) -> usize {
        let on = |k: &usize| {
            let [l, t, w, h] = self.pane(*k);
            x >= l && y >= t && x <= l + w && y <= t + h
        };
        (0..self.panes.shown()).find(on).unwrap_or(0)
    }
    /// Striche zwischen den Bildern, unter allem, was das Spiel danach zeichnet
    pub(crate) fn pane_lines(&mut self) {
        let g = self.panes.gap;
        if self.panes.more.is_empty() || g <= 0.0 {
            return;
        }
        for k in 0..self.panes.shown() {
            let [x, y, w, h] = self.pane(k);
            if x > 1.0 {
                self.ui.rect(x - g * 0.5, y, g, h, [0.0, 0.0, 0.0, 1.0], 0.0, 0.0);
            }
            if y > 1.0 {
                self.ui.rect(x, y - g * 0.5, w, g, [0.0, 0.0, 0.0, 1.0], 0.0, 0.0);
            }
        }
    }
    /// Der Blickwinkel gilt für ein ganzes Bild. Hohe schmale Bilder sehen dafür weiter nach oben und unten, flache
    /// breite weniger, damit in beiden etwa gleich viel von der Welt steht
    pub fn pane_fov(&self, k: usize, fov: f32) -> f32 {
        if self.panes.shown() < 2 || self.panes.is_mirror(k) {
            return fov;
        }
        let r = self.pane(k);
        let own = (self.ui.width / 1080.0) / (r[2] / r[3].max(1.0));
        ((fov.to_radians() * 0.5).tan() * own.sqrt().clamp(0.7, 1.4)).atan().to_degrees() * 2.0
    }
    /// Alle Kameras, die gerade ein Bild zeigen
    pub(crate) fn cameras(&self) -> impl Iterator<Item = &Camera> {
        std::iter::once(&self.cam).chain(self.panes.more.iter().map(|m| &m.0))
    }
    /// Die Kamera, die diesem Ort am nächsten ist: So fein, wie sie es braucht, muss es sein
    pub fn eye_near(&self, p: Vec3) -> Vec3 {
        let more = self.panes.more.iter().map(|m| m.0.pos);
        more.fold(self.cam.pos, |a, b| if b.distance_squared(p) < a.distance_squared(p) { b } else { a })
    }
    /// Der nächste Zuschauer: eine Kamera oder die Figur von jemandem, der über das Netz mitspielt. Danach richtet sich,
    /// wer genau überlegen und gehen muss
    pub(crate) fn onlooker(&self, p: Vec3) -> Vec3 {
        let near = |a: Vec3, b: &Vec3| if b.distance_squared(p) < a.distance_squared(p) { *b } else { a };
        self.panes.guests.iter().fold(self.eye_near(p), near)
    }
    /// Alle Zuschauer: Kameras, wenn sie jemandem etwas zeigen, und wer über das Netz mitspielt
    pub(crate) fn onlookers(&self) -> impl Iterator<Item = Vec3> + '_ {
        let on = !self.blind || self.seen;
        let own = self.cameras().filter(move |_| on).map(|c| c.pos);
        own.chain(self.panes.guests.iter().copied())
    }
    /// Die Ohren der anderen Spieler: Ort und Drehung aus ihrer Sicht in die des ersten
    pub(crate) fn other_ears(&self) -> impl Iterator<Item = (Vec3, Mat3)> + '_ {
        let head = |c: &Camera| {
            let back = (c.pos - c.target).normalize_or(Vec3::Z);
            let right = Vec3::Y.cross(back).normalize_or(Vec3::X);
            Mat3::from_cols(right, back.cross(right), back)
        };
        // Ein Spiegel hört nichts
        self.panes.more[..self.panes.shown() - 1]
            .iter()
            .map(move |m| (m.0.pos, head(&self.cam) * head(&m.0).transpose()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc};
    #[test]
    fn pictures_fill_the_screen() {
        for l in [Layout::Auto, Layout::Columns, Layout::Rows] {
            for n in 1..=MOST {
                let r = l.rects(n);
                assert_eq!(r.len(), n);
                assert!((r.iter().map(|r| r[2] * r[3]).sum::<f32>() - 1.0).abs() < 1e-5, "{l:?} {n}");
            }
        }
        assert_eq!(Layout::Auto.rects(3)[0], [0.0, 0.0, 1.0, 0.5]);
    }
    #[test]
    fn every_eye_is_found_while_another_one_looks() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        w.split(3, Layout::Auto, 0.0);
        for k in 0..3 {
            w.cam_of(k).unwrap().pos = Vec3::X * k as f32;
        }
        let all = |w: &World| [0, 1, 2].map(|k| w.eye_of(k).pos.x);
        assert_eq!(all(&w), [0.0, 1.0, 2.0]);
        w.look_through(2);
        assert_eq!(all(&w), [0.0, 1.0, 2.0]);
        w.look_through(2);
        assert_eq!(all(&w), [0.0, 1.0, 2.0]);
    }
}
