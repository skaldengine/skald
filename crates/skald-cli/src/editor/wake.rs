use super::windows::Pane;
use skald_editor::egui_winit::accesskit_winit::{Event, WindowEvent};
use std::time::Instant;

pub enum Wake {
    Knock,
    Voice(Event),
}
impl From<Event> for Wake {
    fn from(e: Event) -> Self {
        Self::Voice(e)
    }
}
impl Wake {
    pub fn reach(self, panes: &mut [Pane]) {
        let Self::Voice(e) = self else { return };
        let Some(p) = panes.iter_mut().find(|p| p.win.id() == e.window_id) else { return };
        match e.window_event {
            WindowEvent::InitialTreeRequested => p.state.egui_ctx().enable_accesskit(),
            WindowEvent::ActionRequested(a) => p.state.on_accesskit_action_request(a),
            WindowEvent::AccessibilityDeactivated => return p.state.egui_ctx().disable_accesskit(),
        }
        p.due = Instant::now();
    }
}
