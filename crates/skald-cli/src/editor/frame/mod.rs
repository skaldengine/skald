#[cfg(windows)]
mod calls;
#[cfg(any(windows, test))]
mod part;
#[cfg(windows)]
#[path = "windows.rs"]
mod system;
#[cfg(not(windows))]
#[path = "other.rs"]
mod system;
#[cfg(all(windows, test))]
mod tests;

use super::windows::Pane;
use skald_editor::shell::bar::{Bar, Press};
pub use system::Frame;

impl Pane {
    pub fn before(&self, bar: &mut Bar) {
        bar.own = self.frame.is_some();
        bar.hot = self.frame.as_ref().and_then(|f| f.hot());
    }
    pub fn after(&self, bar: &mut Bar) {
        if let Some(f) = &self.frame {
            f.tell(bar, self.state.egui_ctx().pixels_per_point(), self.grabbed);
        }
        match bar.press.take() {
            Some(Press::Small) => self.win.set_minimized(true),
            Some(Press::Large) => self.win.set_maximized(!self.win.is_maximized()),
            other => bar.press = other,
        }
    }
    pub fn stirred(&self) -> bool {
        self.frame.as_ref().is_some_and(|f| f.stirred())
    }
}
