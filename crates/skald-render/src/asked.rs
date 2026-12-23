//! Was man den Renderer zwischen zwei Bildern fragen kann.
use crate::Renderer;
use skald_gpu::Image;

impl Renderer {
    /// Das nächste Bild klein und ohne Anzeigen aufheben, [`Self::snapped`] gibt es ein paar Bilder später heraus
    pub fn snap(&mut self) {
        self.passes.snap.ask();
    }
    /// RGBA in der Größe [`crate::SNAP`]
    pub fn snapped(&mut self) -> Option<Vec<u8>> {
        self.passes.snap.take(self.n)
    }
    /// Antwort auf `EditView::pick`, einmal abzuholen
    #[cfg(feature = "editor")]
    pub fn picked(&mut self) -> Option<crate::Picked> {
        self.passes.editor.answer.take()
    }
    /// Steht noch eine Antwort aus? Sie kommt nur, wenn weitergezeichnet wird
    #[cfg(feature = "editor")]
    pub fn picking(&self) -> bool {
        self.passes.editor.busy()
    }
    /// Das fertige Bild, bis zum nächsten Zeichnen
    pub fn picture(&self) -> Option<&Image> {
        self.t.as_ref().map(|t| &t.full.ldr)
    }
    /// Brennende Lampen und davon die mit gezeichneter Fläche
    pub fn lamp_counts(&self) -> [u32; 2] {
        let l = &self.passes.lighting.lamps.now;
        [l.count, l.shown]
    }
    pub fn render_size(&self) -> [u32; 2] {
        self.t.as_ref().map_or([0; 2], |t| t.res)
    }
}
