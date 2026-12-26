use egui::{Rect, Ui};
use std::time::Instant;

const CALM: u128 = 110;

#[derive(Default)]
pub struct Fit(Option<([u32; 2], Instant)>);
impl Fit {
    pub fn step(&mut self, ui: &Ui, want: [u32; 2], size: &mut [u32; 2]) {
        if want == *size {
            self.0 = None;
            return;
        }
        let (wish, since) = *self.0.get_or_insert((want, Instant::now()));
        if wish != want {
            self.0 = Some((want, Instant::now()));
        } else if since.elapsed().as_millis() > CALM || *size == [0; 2] {
            (*size, self.0) = (want, None);
        }
        ui.ctx().request_repaint();
    }
}
pub fn pixels(ui: &Ui, rect: Rect) -> [u32; 2] {
    let scale = ui.pixels_per_point();
    [rect.width() * scale, rect.height() * scale].map(|v| (v.round() as u32).max(64))
}
