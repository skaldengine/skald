//! Ladebildschirm: Titel, Balken, was gerade geschieht, und im Dev-Modus der Fehler, der das Laden aufhält. Wie er
//! aussieht, sagt `[loading]` in `ui.toml`, siehe `skald-ui/src/text/loading.rs`.
use super::{
    backdrop::backdrop,
    canvas::{Canvas, Glyphs},
};
use crate::engine::Img;
use anyhow::Result;
use skald_core::{
    assets::Assets,
    text::{Back, Color, Flow, Kit, LOADING, LoadingDesc, Place},
    texts::Texts,
    ui::{Text, Ui},
};
use skald_gpu::{Gpu, Image, ImageDesc, Swapchain, Use, vk};
use std::sync::Arc;

/// Was gerade zu sehen sein soll
pub struct Progress<'a> {
    /// Balken und Helligkeit, 0..1
    pub bar: f32,
    pub fade: f32,
    /// Sekunden, seit er steht
    pub time: f32,
    /// Nummer in [`LOADING`]
    pub stage: usize,
    /// Der Treiber übersetzt alles zum ersten Mal
    pub first: bool,
    pub error: Option<&'a str>,
}
pub struct Screen {
    img: Option<Image>,
    back: Vec<u8>,
    canvas: Canvas,
    ui: Ui,
    texts: Texts,
    title: String,
}
/// Breite des Balkens
const BAR: f32 = 520.0;

impl Screen {
    pub fn new(a: &Assets) -> Result<Self> {
        // Eigene Texte und Schriften: Die des Spiels stellt erst die Welt auf ihre Sprache
        let (kit, texts) = (Kit::for_loading(a, a.font.clone())?, Texts::load(a)?);
        let lang = a.desk.language(&texts);
        texts.select(&lang, &[])?;
        kit.set_language(&lang);
        // Auszeichnungen gibt es nur in dem, was für diesen Bildschirm geschrieben ist
        let title = kit.desc.loading.title.clone().unwrap_or_else(|| a.info.title.replace('<', "<<"));
        Ok(Self {
            img: None,
            back: vec![],
            canvas: Canvas { size: [0; 2], px: vec![], glyphs: Glyphs::load(a)? },
            ui: Ui::new(Arc::new(kit)),
            texts,
            title,
        })
    }
    /// Rückgabe: Fenster muss neu angelegt werden.
    pub fn draw(&mut self, gpu: &Arc<Gpu>, swap: &Swapchain, p: &Progress) -> Result<bool> {
        self.fit(gpu, swap.images.first().map_or([1280, 720], |i| [i.w(), i.h()]))?;
        self.paint(p)?;
        self.present(gpu, swap)
    }
    fn paint(&mut self, p: &Progress) -> Result<()> {
        self.ui.begin(self.canvas.size);
        self.compose(p)?;
        self.canvas.px.clone_from(&self.back);
        self.flush();
        if p.fade < 1.0 {
            self.canvas.fade(p.fade);
        }
        Ok(())
    }
    /// Ohne Fenster
    pub fn picture(mut self, size: [u32; 2], p: &Progress) -> Result<Img> {
        self.resize(size);
        self.paint(p)?;
        Ok(Img { w: size[0], h: size[1], px: self.canvas.px })
    }
    /// Alles, was angeordnet ist, auf die Leinwand
    fn flush(&mut self) {
        for i in std::mem::take(&mut self.ui.items) {
            self.canvas.paint(&i, self.ui.sheet_of(&i).map(|s| &**s));
        }
    }
    /// Höchstens 1080 Zeilen malen, der Rest wird vergrößert
    fn fit(&mut self, gpu: &Arc<Gpu>, win: [u32; 2]) -> Result<()> {
        let s = (1080.0 / win[1] as f32).min(1.0);
        let size = [(win[0] as f32 * s) as u32, (win[1] as f32 * s) as u32];
        if self.canvas.size == size {
            return Ok(());
        }
        self.resize(size);
        let d = ImageDesc::d2("loading screen", vk::Format::R8G8B8A8_UNORM, size[0], size[1]);
        if let Some(old) = self.img.replace(gpu.image(&d)?) {
            gpu.destroy_image(old);
        }
        Ok(())
    }
    /// Der Hintergrund ändert sich nur mit dem Fenster
    fn resize(&mut self, size: [u32; 2]) {
        self.canvas.size = size;
        let plain = |c: [f32; 3]| {
            let c = c.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            [c[0], c[1], c[2], 255].repeat((size[0] * size[1]) as usize)
        };
        let kit = self.ui.kit.clone();
        self.canvas.px = match &kit.desc.loading.back {
            None => backdrop(size[0], size[1]),
            Some(Back::Plain(c)) => plain(*c),
            Some(Back::Color(c)) => plain([c[0] * c[3], c[1] * c[3], c[2] * c[3]]),
            Some(Back::Picture(_)) => plain([0.0; 3]),
        };
        if let Some(Back::Picture(p)) = &kit.desc.loading.back
            && let Some(s) = kit.pictures.get(p)
        {
            // Füllt das Fenster, was übersteht, fällt an den Seiten weg
            self.ui.begin(size);
            let (w, h) = (self.ui.width / 1080.0, s.size[0] as f32 / s.size[1] as f32);
            let cut = [(1.0 - w / h).max(0.0) * 0.5, (1.0 - h / w).max(0.0) * 0.5];
            let uv = [cut[0], cut[1], 1.0 - cut[0], 1.0 - cut[1]];
            self.ui.image(s, [0.0, 0.0, self.ui.width, 1080.0], uv, [1.0; 4], 0.0, [0.0; 4]);
            self.flush();
        }
        self.back = std::mem::take(&mut self.canvas.px);
    }
    fn say(&self, key: &str, source: &str) -> String {
        self.texts.get(key, Some(source), &|_| None)
    }
    /// Text in einem Stil, `y` ist die Mitte seiner Großbuchstaben. Rückgabe: Breite
    fn text(&mut self, t: &str, style: &str, [x, y]: [f32; 2], align: f32) -> Result<f32> {
        let s = self.ui.kit.style(style)?;
        let max = (self.ui.width - x).min(if align > 0.0 { self.ui.width - 100.0 } else { f32::MAX });
        let l = self.ui.kit.layout(t, &s, Flow { align, max, ..Flow::default() });
        self.ui.rich(x, y - s.size * 0.5, &l, 1.0, f32::MAX);
        Ok(l.w)
    }
    /// Schrift und Balken anordnen
    fn compose(&mut self, p: &Progress) -> Result<()> {
        let kit = self.ui.kit.clone();
        let d: &LoadingDesc = &kit.desc.loading;
        let corner = d.place == Place::Corner;
        let (x, align) = if corner { (d.edge[0], 0.0) } else { (self.ui.width * 0.5, 0.5) };
        let title = if self.title.is_empty() { String::new() } else { self.say("ui.loading_title", &self.title) };
        let (key, step) = LOADING[p.stage];
        let words = if d.text.is_empty() { self.say(key, step) } else { self.say("ui.loading_text", &d.text) };
        let from_below = 1080.0 - d.edge[1];
        let [head, row, bar] = if corner { [-80.0, 0.0, 34.0].map(|v| from_below + v) } else { [497.0, 682.0, 640.0] };
        self.text(&title, "loading_title", [x, head], align)?;
        let mark = kit.style("loading_icon")?;
        let wide = if d.icon.is_empty() { 0.0 } else { mark.size * 1.7 };
        // In der Mitte steht das Zeichen über dem Text, in der Ecke davor
        self.text(&words, "loading", [if corner { x + wide } else { x }, row], align)?;
        let at = if corner { [x, row] } else { [x - mark.size * 0.5, bar - mark.size * 1.6] };
        let breath = 0.6 + 0.4 * (p.time * 2.2).sin();
        let color = [mark.color[0], mark.color[1], mark.color[2], mark.color[3] * breath];
        self.ui.icon(&d.icon, at[0], at[1] - mark.size * 0.5, mark.size, color, 0.0);
        if d.bar {
            let of = |n: &str| kit.desc.color.get(n).copied().unwrap_or([1.0; 4]);
            self.bar(if corner { x } else { x - BAR * 0.5 }, bar, p.bar, of("faint"), of("accent"));
        }
        if p.first {
            let (key, note) = LOADING[6];
            let y = if corner { bar + 24.0 } else { row + 40.0 };
            self.text(&self.say(key, note), "loading_note", [x, y], align)?;
        }
        if let Some(e) = p.error {
            let c = self.ui.width * 0.5;
            self.ui.rect(c - 700.0, 740.0, 1400.0, 300.0, [0.22, 0.04, 0.04, 1.0], 12.0, 0.0);
            let rows: Vec<String> = e.lines().flat_map(|l| kit.wrap(l, 15.0, 1340.0)).take(9).collect();
            for (i, l) in rows.iter().enumerate() {
                let plain = Text { size: 15.0, shadow: 0.0, ..Default::default() };
                self.ui.text(c - 670.0, 780.0 + i as f32 * 28.0, l, plain);
            }
        }
        Ok(())
    }
    fn bar(&mut self, x: f32, y: f32, share: f32, back: Color, color: Color) {
        self.ui.rect(x, y, BAR, 3.0, back, 1.5, 0.0);
        self.ui.rect(x, y, (BAR * share).max(3.0), 3.0, color, 1.5, 0.0);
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
