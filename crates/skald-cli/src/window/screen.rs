//! Ladebildschirm: Titel, Balken, Abschnitt und im Dev-Modus der Fehler, der das Laden aufhält.
use super::{
    backdrop::backdrop,
    canvas::{Canvas, Glyphs},
};
use anyhow::Result;
use skald_core::{
    assets::Assets,
    text::Kit,
    ui::{Text, Ui},
};
use skald_gpu::{Gpu, Image, ImageDesc, Swapchain, Use, vk};
use std::sync::Arc;

/// Was gerade zu sehen sein soll
pub struct Progress<'a> {
    /// Balken und Helligkeit, 0..1
    pub bar: f32,
    pub fade: f32,
    pub stage: &'a str,
    pub error: Option<&'a str>,
}
pub struct Screen {
    img: Option<Image>,
    back: Vec<u8>,
    canvas: Canvas,
    ui: Ui,
    title: String,
}
impl Screen {
    pub fn new(a: &Assets) -> Result<Self> {
        Ok(Self {
            img: None,
            back: vec![],
            canvas: Canvas { size: [0; 2], px: vec![], glyphs: Glyphs::load(a)? },
            ui: Ui::new(Arc::new(Kit::bare(a.font.clone()))),
            title: a.info.title.clone(),
        })
    }
    /// Rückgabe: Fenster muss neu angelegt werden.
    pub fn draw(&mut self, gpu: &Arc<Gpu>, swap: &Swapchain, p: &Progress) -> Result<bool> {
        self.fit(gpu, swap.images.first().map_or([1280, 720], |i| [i.w(), i.h()]))?;
        self.compose(p);
        self.canvas.px.clone_from(&self.back);
        for i in std::mem::take(&mut self.ui.items) {
            self.canvas.paint(i.rect, i.uv, i.color, i.kind);
        }
        if p.fade < 1.0 {
            self.canvas.fade(p.fade);
        }
        self.present(gpu, swap)
    }
    /// Höchstens 1080 Zeilen malen, der Rest wird vergrößert
    fn fit(&mut self, gpu: &Arc<Gpu>, win: [u32; 2]) -> Result<()> {
        let s = (1080.0 / win[1] as f32).min(1.0);
        let size = [(win[0] as f32 * s) as u32, (win[1] as f32 * s) as u32];
        if self.canvas.size == size {
            return Ok(());
        }
        self.canvas.size = size;
        self.back = backdrop(size[0], size[1]);
        let d = ImageDesc::d2("loading screen", vk::Format::R8G8B8A8_UNORM, size[0], size[1]);
        if let Some(old) = self.img.replace(gpu.image(&d)?) {
            gpu.destroy_image(old);
        }
        Ok(())
    }
    /// Schrift und Balken anordnen
    fn compose(&mut self, p: &Progress) {
        let ui = &mut self.ui;
        ui.begin(self.canvas.size);
        let c = ui.width / 2.0;
        let gold = [0.93, 0.78, 0.5, 1.0];
        let title =
            Text { size: 86.0, align: 0.5, spacing: 14.0, color: [0.93, 0.95, 1.0, 1.0], shadow: 0.0, weight: 0.0 };
        ui.text(c, 540.0, &self.title, title);
        ui.rect(c - 260.0, 640.0, 520.0, 3.0, [0.3, 0.34, 0.42, 1.0], 1.5, 0.0);
        ui.rect(c - 260.0, 640.0, (520.0 * p.bar).max(3.0), 3.0, gold, 1.5, 0.0);
        let stage =
            Text { size: 17.0, align: 0.5, spacing: 3.0, color: [0.6, 0.66, 0.76, 1.0], shadow: 0.0, weight: 0.0 };
        ui.text(c, 690.0, p.stage, stage);
        if let Some(e) = p.error {
            ui.rect(c - 700.0, 740.0, 1400.0, 300.0, [0.22, 0.04, 0.04, 1.0], 12.0, 0.0);
            let rows: Vec<String> = e.lines().flat_map(|l| ui.font.wrap(l, 15.0, 1340.0)).take(9).collect();
            for (i, l) in rows.iter().enumerate() {
                ui.text(c - 670.0, 780.0 + i as f32 * 28.0, l, Text { size: 15.0, shadow: 0.0, ..Default::default() });
            }
        }
    }
    /// Gemaltes Bild auf die Karte bringen und im Fenster zeigen
    fn present(&self, gpu: &Arc<Gpu>, swap: &Swapchain) -> Result<bool> {
        let cmd = gpu.begin()?;
        let img = self.img.as_ref().unwrap();
        cmd.fill_image(img, &self.canvas.px);
        let Some(shot) = swap.acquire()? else {
            gpu.submit(cmd, None)?;
            return Ok(true);
        };
        let dst = &swap.images[shot.image as usize];
        cmd.discard(dst);
        cmd.blit(img, dst);
        cmd.using(dst, Use::Present);
        gpu.submit(cmd, Some((swap, &[shot])))
    }
}
