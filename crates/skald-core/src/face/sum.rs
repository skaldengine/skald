//! Was mehrere Ausdrücke zusammen verlangen, neben den Formen.
use super::desc::ExprDesc;

/// Was alle Ausdrücke zusammen neben den Formen verlangen
#[derive(Default)]
pub struct Sum {
    pub head: [f32; 3],
    pub gaze: [f32; 2],
    pub flush: f32,
    pub pupil: f32,
    /// Abweichung von 1
    pub blink: f32,
    pub restless: f32,
}
impl Sum {
    pub fn add(&mut self, e: &ExprDesc, w: f32) {
        self.head.iter_mut().zip(e.head).for_each(|(a, b)| *a += b * w);
        self.gaze.iter_mut().zip(e.gaze).for_each(|(a, b)| *a += b * w);
        self.flush += e.flush * w;
        self.pupil += (e.pupil.unwrap_or(1.0) - 1.0) * w;
        self.blink += (e.blink.unwrap_or(1.0) - 1.0) * w;
        self.restless += (e.restless.unwrap_or(1.0) - 1.0) * w;
    }
}
