//! Die Fenster des Betriebssystems: eines je Fenster des Editors, auf beliebigen Bildschirmen.
use super::wake::Wake;
use anyhow::Result;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use skald_editor::{
    egui::{Context, RawInput, ViewportId},
    egui_winit::{self, State},
    paint::Canvas,
    shell::Place,
};
use skald_gpu::{Gpu, Swapchain};
use std::{sync::Arc, time::Instant};
use winit::{
    dpi::{PhysicalPosition, PhysicalSize},
    event_loop::{ActiveEventLoop, EventLoopProxy},
    monitor::MonitorHandle,
    window::{CursorGrabMode, Theme, Window},
};

/// Größer legt egui seine Schrift nicht an
pub const TEXTURE: usize = 4096;

pub struct Pane {
    // Reihenfolge = Abbaureihenfolge
    pub canvas: Canvas,
    pub swap: Swapchain,
    pub state: State,
    pub win: Window,
    pub stale: bool,
    pub grabbed: bool,
    /// Spätestens dann neu zeichnen
    pub due: Instant,
}
impl Pane {
    pub fn open(
        el: &ActiveEventLoop,
        bell: &EventLoopProxy<Wake>,
        gpu: &Arc<Gpu>,
        ctx: &Context,
        p: &Place,
        title: &str,
    ) -> Result<Self> {
        // Größer als der Bildschirm, und die Knöpfe am unteren Rand lägen darunter
        let fits = |m: &MonitorHandle| [m.size().width.saturating_sub(20), m.size().height.saturating_sub(90)];
        let most = screen(el, p.pos).map_or([u32::MAX; 2], |m| fits(&m));
        let mut w = Window::default_attributes()
            .with_title(title)
            .with_inner_size(PhysicalSize::new(p.size[0].min(most[0]).max(480), p.size[1].min(most[1]).max(320)))
            .with_min_inner_size(PhysicalSize::new(480, 320))
            .with_theme(Some(Theme::Dark))
            .with_maximized(p.maximized)
            .with_visible(false);
        if let Some([x, y]) = p.pos.filter(|p| el.available_monitors().any(|m| shows(&m, *p))) {
            w = w.with_position(PhysicalPosition::new(x, y));
        }
        let win = el.create_window(crate::window::dress(w))?;
        let scale = Some(win.scale_factor() as f32);
        let mut state = State::new(ctx.clone(), ViewportId::ROOT, &win, scale, Some(Theme::Dark), Some(TEXTURE));
        state.init_accesskit(el, &win, bell.clone());
        win.set_visible(true);
        let z = win.inner_size();
        let (display, handle) = (win.display_handle()?.as_raw(), win.window_handle()?.as_raw());
        let swap = Swapchain::new(gpu, display, handle, (z.width, z.height), skald_gpu::Sync::On, false)?;
        let canvas = Canvas::new(gpu);
        Ok(Self { canvas, swap, state, win, stale: false, grabbed: false, due: Instant::now() })
    }
    /// Bilder an die Größe anpassen. Rückgabe: Größe, `None` wenn nichts zu sehen ist
    pub fn fit(&mut self) -> Result<Option<[u32; 2]>> {
        let z = self.win.inner_size();
        if z.width == 0 || z.height == 0 {
            return Ok(None);
        }
        if self.stale || self.swap.images.first().is_none_or(|i| [i.w(), i.h()] != [z.width, z.height]) {
            self.swap.resize((z.width, z.height))?;
            self.stale = false;
        }
        Ok(Some([z.width, z.height]))
    }
    pub fn input(&mut self) -> RawInput {
        let ctx = self.state.egui_ctx().clone();
        if let Some(v) = self.state.egui_input_mut().viewports.get_mut(&ViewportId::ROOT) {
            egui_winit::update_viewport_info(v, &ctx, &self.win, false);
        }
        self.state.take_egui_input(&self.win)
    }
    /// Maus festhalten, während die Kamera fliegt oder das Spiel läuft
    pub fn grab(&mut self, on: bool) {
        if on == self.grabbed {
            return;
        }
        let w = &self.win;
        let ok = if on {
            w.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| w.set_cursor_grab(CursorGrabMode::Confined))
        } else {
            w.set_cursor_grab(CursorGrabMode::None)
        };
        self.grabbed = on && ok.is_ok();
        w.set_cursor_visible(!on);
    }
    /// Lage für die gespeicherte Anordnung
    pub fn place(&self, p: &mut Place) {
        let z = self.win.inner_size();
        if z.width == 0 {
            return;
        }
        p.maximized = self.win.is_maximized();
        if !p.maximized {
            p.size = [z.width, z.height];
        }
        if let Ok(at) = self.win.outer_position() {
            p.pos = Some([at.x, at.y]);
        }
    }
}
/// Der Bildschirm, auf dem ein Fenster an dieser Stelle liegt. Gibt es ihn nicht mehr, der übliche
pub fn screen(el: &ActiveEventLoop, at: Option<[i32; 2]>) -> Option<MonitorHandle> {
    let own = at.and_then(|at| el.available_monitors().find(|m| shows(m, at)));
    own.or_else(|| el.primary_monitor()).or_else(|| el.available_monitors().next())
}
/// Liegt der Punkt auf diesem Bildschirm?
fn shows(m: &MonitorHandle, [x, y]: [i32; 2]) -> bool {
    let (p, s) = (m.position(), m.size());
    (p.x - 20..p.x + s.width as i32 - 80).contains(&x) && (p.y - 20..p.y + s.height as i32 - 80).contains(&y)
}
