//! Hängt die Oberfläche an ein Bild des Spiels: erst die Ansicht des Editors einstellen, dann darüber zeichnen.
use super::{Canvas, Drawing, Painter};
use anyhow::Result;
use skald_gpu::{Cmd, Image};
use skald_render::{EditView, Overlay, View};

pub struct Top<'a> {
    pub painter: &'a Painter,
    pub canvas: &'a mut Canvas,
    pub drawing: &'a Drawing,
    /// Bild des Studios
    pub preview: Option<&'a Image>,
    /// Umrisse, Raster, Auswahl. `None` beim Spielen
    pub edit: Option<EditView>,
    /// Blick durch die Kamera einer Zwischenszene
    pub film: Option<crate::sequence::eval::Film>,
    /// Ansicht von der Seite: ohne Nebel, sonst läge auf dem weiten Weg nur Grau
    pub clear_air: bool,
}
impl Overlay for Top<'_> {
    fn view(&mut self, v: &mut View) {
        v.edit = self.edit.take();
        if let Some(f) = self.film.take() {
            f.apply(v);
        }
        if self.clear_air {
            (v.env.fog, v.env.snowfall) = (0.0, 0.0);
            v.mists.clear();
        }
    }
    fn draw(&mut self, cmd: &mut Cmd, picture: &Image) -> Result<()> {
        self.painter.draw(cmd, self.canvas, self.drawing, [Some(picture), self.preview])
    }
    fn shown(&self) -> Option<&Image> {
        self.canvas.image().ok()
    }
}
