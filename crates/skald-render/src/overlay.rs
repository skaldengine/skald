//! Einstieg für alles, was über dem fertigen Bild liegt und nicht zum Spiel gehört, etwa die Oberfläche des Editors.
use crate::View;
use anyhow::Result;
use skald_gpu::{Cmd, Image};

pub trait Overlay {
    /// Letzte Änderungen an der Ansicht, bevor sie gezeichnet wird: andere Kamera, Auswahl, Raster
    fn view(&mut self, _: &mut View) {}
    /// In denselben Befehlen weiterzeichnen. `picture` ist das fertige Bild des Spiels
    fn draw(&mut self, cmd: &mut Cmd, picture: &Image) -> Result<()>;
    /// Dieses Bild kommt ins Fenster, `None`: das des Spiels
    fn shown(&self) -> Option<&Image> {
        None
    }
}
