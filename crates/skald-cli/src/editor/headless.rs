//! Der Editor ohne Fenster: Schritte aus einer Datei ausführen, Bilder machen, prüfen. Für Tests und Agenten.
use super::{Opts, desk::Desk, script::Step, windows::TEXTURE};
use crate::{boot, engine::Img};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use skald_core::files::Workspace;
use skald_core::input::Input;
use skald_editor::{
    egui::{self, RawInput, ViewportId, pos2, vec2},
    paint::Canvas,
};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub struct Stage {
    pub desk: Desk,
    canvas: Canvas,
    size: [u32; 2],
    scale: f32,
    time: f64,
    /// Ereignisse für das nächste Bild
    pub events: Vec<egui::Event>,
    pub mods: egui::Modifiers,
    pub mouse: egui::Pos2,
    pub pictures: Vec<PathBuf>,
}

pub fn run(root: &Workspace, game: &str, validate: bool, o: &Opts) -> Result<()> {
    let steps: Vec<Step> = match &o.script {
        Some(p) => {
            let t = std::fs::read_to_string(p).with_context(|| format!("{} cannot be read", p.display()))?;
            serde_json::from_str(&t).with_context(|| p.display().to_string())?
        }
        None => vec![],
    };
    let gpu = boot::gpu(None, validate, root)?;
    let mut s = Stage {
        canvas: Canvas::new(&gpu),
        desk: Desk::new(gpu, root, game, o, true)?,
        size: o.size,
        scale: o.scale,
        time: 0.0,
        events: vec![],
        mods: Default::default(),
        mouse: pos2(-10.0, -10.0),
        pictures: vec![],
    };
    s.frames(2)?;
    s.desk.pump(true)?;
    s.frames(40)?;
    let n = steps.len();
    for (i, x) in steps.into_iter().enumerate() {
        let name = format!("step {} of {n}: {}", i + 1, serde_json::to_string(&x)?);
        s.act(x).with_context(|| name)?;
    }
    if let Some(p) = &o.shot {
        s.shot(p)?;
    }
    let messages = s.desk.gpu.messages.0.lock().len();
    ensure!(messages == 0, "{messages} messages from the Vulkan validation layer");
    let st = &s.desk.shell.ed.stats;
    let ms =
        json!({"ui": st.ui_ms, "cpu": st.cpu_ms, "gpu": st.gpu_ms, "memory_mb": st.memory[0], "passes": st.scopes});
    println!("{:#}", json!({"steps": n, "images": s.pictures, "ms": ms}));
    Ok(())
}

impl Stage {
    /// So viele Bilder weiter, jedes 1/60 s
    pub fn frames(&mut self, n: u32) -> Result<()> {
        for _ in 0..n {
            self.desk.pump(false)?;
            self.time += 1.0 / 60.0;
            let mut raw = RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    pos2(0.0, 0.0),
                    vec2(self.size[0] as f32, self.size[1] as f32) / self.scale,
                )),
                max_texture_side: Some(TEXTURE),
                time: Some(self.time),
                events: std::mem::take(&mut self.events),
                ..Default::default()
            };
            if let Some(v) = raw.viewports.get_mut(&ViewportId::ROOT) {
                v.native_pixels_per_point = Some(self.scale);
            }
            let keys = Input { dt: 1.0 / 60.0, ..Default::default() };
            self.desk.frame(0, raw, self.size, &mut self.canvas, None, keys)?;
        }
        Ok(())
    }
    pub fn settle(&mut self, most: f32) -> Result<()> {
        let end = Instant::now() + Duration::from_secs_f32(most);
        self.frames(10)?;
        let open = |d: &Desk| {
            let l = &d.shell.ed.library;
            d.drawing || d.busy > 1 || l.round == 0 || l.busy() || l.thumbs.missing()
        };
        while open(&self.desk) {
            ensure!(Instant::now() < end, "after {most} seconds the editor still has something to load");
            self.frames(1)?;
        }
        self.frames(5)
    }
    pub fn shot(&mut self, p: &Path) -> Result<()> {
        let (w, h, px) = self.canvas.capture()?;
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        Img { w, h, px }.save(p)?;
        self.pictures.push(p.into());
        Ok(())
    }
}
