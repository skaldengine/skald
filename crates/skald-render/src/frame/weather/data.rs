//! Die Nummern der Bilder zu den Zuständen aus dem Spiel schreiben. Reihenfolge wie in shaders/air_types.slang
use super::{Weather, clouds, roof};
use crate::{AIR_SKY, AIR_SOIL, AirGpu, AirView};
use glam::Vec3;

impl Weather {
    /// `cur`: Hälfte der Bilderpaare für dieses Bild, `cam`: Ort der Kamera, `sun`: Richtung des Lichts, `origin`: der
    /// Punkt, an dem alle Muster hängen
    pub fn data(&self, v: &AirView, cur: usize, [cam, sun, origin]: [Vec3; 3]) -> AirGpu {
        let mut a = v.gpu;
        if let Some(l) = self.luts.img.as_ref().filter(|_| a.on & AIR_SKY != 0) {
            [a.img[0], a.img[1], a.img[2], a.img[3]] = [l.trans.tex, l.multi.tex, l.view.tex, l.far.tex];
        }
        if let Some(c) = &self.clouds.maps {
            a.img[6] = c.pano.tex;
            a.img[7] = c.shade.tex;
            [a.img[8], a.img[9], a.img[10]] = [c.big.tex, c.fine.tex, c.plan.tex];
        }
        if let Some(c) = &self.clouds.view {
            (a.img[4], a.img[5]) = (c.join[cur].tex, c.info[cur].tex);
        }
        if let Some(r) = &self.roof.img {
            (a.img[11], a.img[12]) = (r[0].tex, r[1].tex);
        }
        (a.roof_size, a.roof_far_size) = (roof::SIZE[0], roof::SIZE[1]);
        if let Some((s, i)) = self.soil.as_ref().filter(|_| v.soil.is_some()) {
            a.on |= AIR_SOIL;
            a.img[13] = i.tex;
            a.soil_corner = s.corner.into();
            a.soil_scale = 1.0 / (s.step * s.n as f32);
        }
        (a.shade_center, a.shade_size) = (clouds::shade_center(cam, sun, origin).into(), clouds::SHADE_SIZE);
        a
    }
}
