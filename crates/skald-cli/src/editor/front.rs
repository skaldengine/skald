//! Das Startfenster mit den Projekten auf der Grafikkarte. Von der Engine braucht es nichts als die Shader der Oberfläche.
use super::{desk::Done, draw::show_ui};
use crate::boot;
use anyhow::Result;
use skald_core::files::{Workspace, personal};
use skald_editor::{
    egui::RawInput,
    paint::{Canvas, Painter},
    projects::{Projects, Shelf},
};
use skald_gpu::{Gpu, Swapchain};
use std::{path::Path, sync::Arc};

pub struct Front {
    pub page: Projects,
    pub gpu: Arc<Gpu>,
    painter: Painter,
}
/// Ohne Projekt gibt es keinen Ordner zum Arbeiten: Was entsteht, kommt zu den Notizen des Benutzers
pub fn nowhere(home: &Path) -> Workspace {
    Workspace::shared(home, personal::notes())
}
impl Front {
    pub fn new(gpu: Arc<Gpu>, home: &Path, shelf: Shelf) -> Result<Self> {
        let painter = Painter::new(&gpu, boot::shaders(&nowhere(home)))?;
        Ok(Self { page: Projects::new(shelf), gpu, painter })
    }
    pub fn frame(
        &mut self,
        raw: RawInput,
        size: [u32; 2],
        canvas: &mut Canvas,
        swap: Option<&Swapchain>,
    ) -> Result<Done> {
        let shown = self.page.frame(raw, size);
        let stale = show_ui(&self.gpu, &self.painter, &shown.drawing, canvas, swap, [None, None])?;
        Ok(Done { platform: shown.platform, stale, again: shown.again })
    }
}
