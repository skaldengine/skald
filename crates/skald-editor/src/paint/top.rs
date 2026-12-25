//! Hängt die Oberfläche an ein Bild des Spiels: erst die Ansicht des Editors einstellen, dann darüber zeichnen.
use super::{Canvas, Drawing, Painter};
use anyhow::Result;
use skald_gpu::{Cmd, Image};
use skald_render::{EditView, Overlay, View};

const FLAT: [f32; 3] = [0.0, 0.0, 1.0];

#[derive(Default)]
pub struct Sight {
    /// Umrisse, Raster, Auswahl. `None` beim Spielen
    pub edit: Option<EditView>,
    /// Blick durch die Kamera einer Zwischenszene
    pub film: Option<crate::sequence::eval::Film>,
    /// Ansicht von der Seite: ohne Nebel, sonst läge auf dem weiten Weg nur Grau
    pub clear_air: bool,
    pub bare: bool,
}
impl Overlay for Sight {
    fn view(&mut self, v: &mut View) {
        v.edit = self.edit.take();
        if let Some(f) = self.film.take() {
            f.apply(v);
        }
        if self.clear_air {
            (v.env.fog, v.env.snowfall) = (0.0, 0.0);
            v.mists.clear();
        }
        if self.bare {
            let frames = &v.frames;
            let stands = |nr: u32| nr > 0 && frames.get(nr as usize - 1).is_some_and(|f| f.m[2] != FLAT);
            v.ui.retain(|i| stands(i.frame));
        }
    }
    fn draw(&mut self, _: &mut Cmd, _: &Image) -> Result<()> {
        Ok(())
    }
}

pub struct Top<'a> {
    pub painter: &'a Painter,
    pub canvas: &'a mut Canvas,
    pub drawing: &'a Drawing,
    /// Bild des Studios
    pub preview: Option<&'a Image>,
    pub sight: &'a mut Sight,
    pub plays: bool,
}
impl Overlay for Top<'_> {
    fn view(&mut self, v: &mut View) {
        self.sight.view(v);
    }
    fn draw(&mut self, cmd: &mut Cmd, picture: &Image) -> Result<()> {
        let [scene, game] = if self.plays { [None, Some(picture)] } else { [Some(picture), None] };
        self.painter.draw(cmd, self.canvas, self.drawing, [scene, game, self.preview])
    }
    fn shown(&self) -> Option<&Image> {
        self.canvas.image().ok()
    }
}
