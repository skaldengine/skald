use super::{After, Task, field, window};
use crate::{
    editor::Cx,
    theme::{self, strong},
};
use egui::{
    Align, Button, Color32, ColorImage, Context, DragValue, Image, Key, Layout, RichText, ScrollArea, Slider,
    TextureHandle, TextureOptions, Ui, vec2,
};
use skald_matter::{Look, Preset, sheet};
use skald_props::{MOST, Prop};
use std::path::Path;

const SAMPLE: usize = 96;

#[derive(Clone, Copy)]
enum Kind {
    Model(&'static Prop),
    Surface(&'static Preset),
}
impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Model(p) => p.name,
            Self::Surface(p) => p.name,
        }
    }
    fn about(self) -> &'static str {
        match self {
            Self::Model(p) => p.about,
            Self::Surface(p) => p.about,
        }
    }
    fn all(self) -> Vec<Self> {
        match self {
            Self::Model(_) => skald_props::ALL.iter().map(Self::Model).collect(),
            Self::Surface(_) => skald_matter::ALL.iter().map(Self::Surface).collect(),
        }
    }
    fn free(self, game: &Path) -> String {
        match self {
            Self::Model(p) => free(game, p.name),
            Self::Surface(p) => unused(p.name, |n| {
                game.join("materials").join(format!("{n}.toml")).exists()
                    || game.join("textures").join(format!("{n}_base.png")).exists()
            }),
        }
    }
}
pub struct Stock {
    search: String,
    kind: Kind,
    name: String,
    named: bool,
    seed: u32,
    wear: f32,
    size: [f32; 3],
    loose: bool,
    sample: Option<((&'static str, u32, u32), TextureHandle)>,
}
enum Hit {
    Make,
    Close,
}
fn unused(base: &str, taken: impl Fn(&str) -> bool) -> String {
    let more = (2..1000).map(|i| format!("{base}_{i}"));
    std::iter::once(base.to_string()).chain(more).find(|n| !taken(n)).unwrap_or_default()
}
pub(super) fn free(game: &Path, base: &str) -> String {
    let files = [("prefabs", "toml"), ("models", "skraw"), ("characters", "toml"), ("anims", "toml")];
    unused(base, |n| files.iter().any(|(folder, end)| game.join(folder).join(format!("{n}.{end}")).exists()))
}
impl Stock {
    pub fn models(game: &Path) -> Self {
        Self::open(game, Kind::Model(&skald_props::ALL[0]))
    }
    pub fn surfaces(game: &Path) -> Self {
        Self::open(game, Kind::Surface(&skald_matter::ALL[0]))
    }
    fn open(game: &Path, kind: Kind) -> Self {
        let mut new = Self {
            search: String::new(),
            kind,
            name: String::new(),
            named: false,
            seed: 1,
            wear: 0.4,
            size: [1.0; 3],
            loose: false,
            sample: None,
        };
        new.choose(kind, game);
        new
    }
    fn choose(&mut self, kind: Kind, game: &Path) {
        self.kind = kind;
        if let Kind::Model(p) = kind {
            self.size = p.size;
            self.loose &= p.kg > 0.0;
        }
        if !self.named {
            self.name = kind.free(game);
        }
    }
    fn task(&self) -> Task {
        let word = if matches!(self.kind, Kind::Model(_)) { "model" } else { "material" };
        let mut args: Vec<String> = [word, "new", &self.name, "--like", self.kind.name()].map(String::from).into();
        args.extend(["--seed".into(), self.seed.to_string(), "--wear".into(), self.wear.to_string()]);
        if matches!(self.kind, Kind::Surface(_)) {
            return Task { name: self.name.clone(), args, after: After::Surface };
        }
        args.extend(["--size".into(), self.size.map(|x| x.to_string()).join(",")]);
        if self.loose {
            args.push("--loose".into());
        }
        Task { name: self.name.clone(), args, after: After::Stands }
    }
    fn ui(&mut self, ui: &mut Ui, game: &Path) -> Option<Hit> {
        let mut hit = None;
        let (title, hint) = match self.kind {
            Kind::Model(_) => ("New model from stock", "Search: barrel, stone, roof …"),
            Kind::Surface(_) => ("New material from stock", "Search: brick, wood, roof …"),
        };
        ui.set_width(520.0);
        ui.label(strong(title).size(14.0).color(theme::bright()));
        ui.add_space(4.0);
        ui.add(field(&mut self.search).hint_text(hint));
        ui.add_space(4.0);
        let high = (ui.ctx().content_rect().height() - 300.0).clamp(120.0, 320.0);
        let word = self.search.trim().to_lowercase();
        ScrollArea::vertical().max_height(high).auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let fits = |k: &Kind| k.name().contains(&word) || k.about().to_lowercase().contains(&word);
            for k in self.kind.all().into_iter().filter(fits) {
                let on = k.name() == self.kind.name();
                let text = RichText::new(format!("{}   {}", k.name(), k.about())).size(12.5);
                let ink = if on { theme::bright() } else { theme::text() };
                let fill = if on { theme::select() } else { Color32::TRANSPARENT };
                if ui.add(Button::new(text.color(ink)).fill(fill).truncate()).clicked() {
                    self.choose(k, game);
                }
            }
        });
        ui.add_space(6.0);
        match self.kind {
            Kind::Model(p) => {
                self.basics(ui);
                self.measures(ui, p);
            }
            Kind::Surface(p) => {
                ui.horizontal(|ui| {
                    let picture = self.sample(ui.ctx(), p);
                    ui.add(Image::new((picture.id(), vec2(SAMPLE as f32, SAMPLE as f32))).corner_radius(4));
                    ui.vertical(|ui| {
                        self.basics(ui);
                        self.seed(ui);
                    });
                });
            }
        }
        ui.add_space(6.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let make = Button::new(RichText::new("Make it").color(theme::on_accent())).fill(theme::accent());
            let good = skald_start::name_ok(&self.name);
            let tip = "Allowed in a name: letters a–z, digits, _ and -";
            if ui.add_enabled(good, make.min_size(vec2(110.0, 26.0))).on_disabled_hover_text(tip).clicked() {
                hit = Some(Hit::Make);
            }
            if ui.add(Button::new("Close").min_size(vec2(84.0, 26.0))).clicked() {
                hit = Some(Hit::Close);
            }
        });
        hit
    }
    fn basics(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            label(ui, "Name");
            self.named |= ui.add(field(&mut self.name).desired_width(170.0)).changed();
            label(ui, "Wear");
            ui.add(Slider::new(&mut self.wear, 0.0..=1.0).max_decimals(2)).on_hover_text("0 is new, 1 is old");
        });
    }
    fn seed(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            label(ui, "Seed");
            ui.add(DragValue::new(&mut self.seed).speed(0.1)).on_hover_text("Another number, another piece");
        });
    }
    fn measures(&mut self, ui: &mut Ui, p: &Prop) {
        ui.horizontal(|ui| {
            label(ui, "Width, height, depth");
            for (x, usual) in self.size.iter_mut().zip(p.size) {
                let d = DragValue::new(x).range(usual * p.least..=usual * MOST).speed(usual * 0.01);
                ui.add(d.max_decimals(2).suffix(" m"));
            }
            self.seed(ui);
            ui.add_enabled_ui(p.kg > 0.0, |ui| ui.checkbox(&mut self.loose, "Loose"))
                .response
                .on_hover_text("Falls, rolls and can be pushed");
        });
    }
    fn sample(&mut self, ctx: &Context, p: &Preset) -> TextureHandle {
        let now = (p.name, self.seed, self.wear.to_bits());
        if let Some((_, picture)) = self.sample.as_ref().filter(|s| s.0 == now) {
            return picture.clone();
        }
        let look = Look { px: SAMPLE * 2, seed: self.seed, wear: self.wear, color: None };
        let pixels = sheet(&p.surface(&look), SAMPLE).into_iter().map(|[r, g, b]| Color32::from_rgb(r, g, b)).collect();
        let image = ColorImage::new([SAMPLE, SAMPLE], pixels);
        let picture = ctx.load_texture("surface in stock", image, TextureOptions::LINEAR);
        self.sample = Some((now, picture.clone()));
        picture
    }
}
fn label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(12.0).color(theme::weak()));
}
pub fn ui(ctx: &Context, cx: &mut Cx) {
    let Some(mut s) = cx.ed.import.stock.take() else { return };
    let game = cx.ed.root.game(&cx.ed.game);
    let left = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)).then_some(Hit::Close);
    match left.or(window(ctx, "stock", |ui| s.ui(ui, &game))) {
        Some(Hit::Make) => cx.ed.import.queue.push_back(s.task()),
        Some(Hit::Close) => {}
        None => cx.ed.import.stock = Some(s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_order_reads_like_a_command() {
        let nowhere = Path::new("nowhere");
        let mut s = Stock::models(nowhere);
        s.choose(Kind::Model(skald_props::find("table").unwrap()), nowhere);
        assert_eq!(s.name, "table");
        let t = s.task();
        assert_eq!(t.args.join(" "), "model new table --like table --seed 1 --wear 0.4 --size 1.7,0.76,0.85");
        s.named = true;
        s.choose(Kind::Model(&skald_props::ALL[0]), nowhere);
        assert_eq!(s.name, "table");
        let mut s = Stock::surfaces(nowhere);
        s.choose(Kind::Surface(skald_matter::find("brick").unwrap()), nowhere);
        assert_eq!(s.task().args.join(" "), "material new brick --like brick --seed 1 --wear 0.4");
    }
}
