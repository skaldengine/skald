use skald_editor::shell::bar::Bar;
use winit::window::Window;

pub enum Frame {}

impl Frame {
    pub fn over(_: &Window) -> Option<Self> {
        None
    }
    pub fn tell(&self, _: &Bar, _: f32, _: bool) {}
    pub fn hot(&self) -> Option<bool> {
        None
    }
    pub fn stirred(&self) -> bool {
        false
    }
}
