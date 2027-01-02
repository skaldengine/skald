use super::{
    deeds,
    tongue::{LARGE, Tongue},
};
use crate::{
    editor::Cx,
    flat2d::table::View,
    named::Named,
    shell::Order,
    theme::{self, icons, widgets},
};
use egui::{ComboBox, DragValue, RichText, Ui};
use skald_edit::actions::READY;
use skald_screen::Kind;

pub const SIZES: &[(&str, [u32; 2])] = &[
    ("Computer", [1920, 1080]),
    ("Small laptop", [1366, 768]),
    ("Wide", [3440, 1440]),
    ("Old monitor", [1280, 1024]),
    ("Phone upright", [1080, 2340]),
    ("Phone sideways", [2340, 1080]),
    ("Tablet", [2048, 1536]),
];

const TALL: f32 = 420.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(6.0);
        screens(ui, cx);
        if cx.ed.screens.file.is_empty() {
            return;
        }
        ui.separator();
        blocks(ui, cx);
        let hand = theme::icon(icons::HAND_POINTING);
        let tip = "Try the screen  (its buttons react, and what they run is written down)";
        if widgets::tool(ui, true, cx.ed.screens.trying, hand, tip, 26.0).clicked() {
            let s = &mut cx.ed.screens;
            (s.trying, s.grip) = (!s.trying, None);
            s.shot.again();
        }
        ui.separator();
        sizes(ui, cx);
        words(ui, cx);
        let tip = "Copy the script  (the lines that open this screen, with its values and functions)";
        if widgets::mini(ui, icons::CODE, tip).clicked()
            && let Some(text) = deeds::script(cx)
        {
            ui.ctx().copy_text(text);
        }
        let s = &mut cx.ed.screens;
        let tip = "The whole screen  (once more goes near to what it shows)";
        if widgets::mini(ui, icons::CORNERS_OUT, tip).clicked() {
            (s.view, s.near.whole) = (View::default(), !s.near.whole);
        }
        let sun = theme::icon(icons::SUN);
        if widgets::tool(ui, true, s.bright, sun, "Bright background, to see whether everything can be read", 26.0)
            .clicked()
        {
            s.bright = !s.bright;
        }
        let tip = "Fill the screen with this window  (Shift+Space, once more takes it back)";
        if widgets::mini(ui, icons::ARROWS_OUT, tip).clicked() {
            cx.ed.order(Order::Full);
        }
    });
    ui.add_space(2.0);
}
fn screens(ui: &mut Ui, cx: &mut Cx) {
    let now = cx.ed.screens.file.clone();
    let short = |file: &str| file.trim_start_matches("screens/").trim_end_matches(".toml").to_string();
    let shown = if now.is_empty() { "Choose a screen".to_string() } else { short(&now) };
    let mut open = None;
    let list = ComboBox::from_id_salt("screens").width(130.0).height(TALL).selected_text(shown).icon(widgets::caret);
    let list = list.show_ui(ui, |ui| {
        for file in cx.ed.docs.p.screens() {
            if ui.selectable_label(file == now, short(&file)).clicked() {
                open = Some(file);
            }
        }
        ui.separator();
        ui.label(RichText::new("New screen").size(11.5).color(theme::weak()));
        for (like, help, _) in READY {
            let r = ui.selectable_label(false, format!("{}  {} …", icons::PLUS, large(like)));
            if r.on_hover_text(*help).clicked() {
                deeds::ask_new(cx, like);
            }
        }
    });
    list.response.named(egui::Role::ComboBox, "Screen");
    if let Some(file) = open {
        cx.ed.open_screen(&file);
    }
}
fn large(word: &str) -> String {
    word.chars().enumerate().map(|(i, c)| if i == 0 { c.to_ascii_uppercase() } else { c }).collect()
}
fn blocks(ui: &mut Ui, cx: &mut Cx) {
    let menu = ui.menu_button(format!("{}  Block", icons::PLUS), |ui| kinds(ui, cx));
    menu.response.named(egui::Role::Button, "Add a block");
}
pub fn kinds(ui: &mut Ui, cx: &mut Cx) {
    ui.set_min_width(120.0);
    for kind in Kind::ALL {
        let r = ui.button(format!("{}  {}", sign(*kind), title(*kind)));
        r.named(egui::Role::MenuItem, title(*kind));
        if r.on_hover_text(kind.help()).clicked() {
            deeds::add(cx, *kind);
            ui.close();
        }
    }
}
fn sizes(ui: &mut Ui, cx: &mut Cx) {
    let s = &mut cx.ed.screens;
    let before = s.size;
    let known = SIZES.iter().find(|k| k.1 == s.size).map_or("Own size", |k| k.0);
    let list =
        ComboBox::from_id_salt("sizes").width(110.0).selected_text(known).icon(widgets::caret).show_ui(ui, |ui| {
            for (name, size) in SIZES {
                let text = format!("{name}  {} × {}", size[0], size[1]);
                if ui.selectable_label(*size == s.size, text).clicked() {
                    s.size = *size;
                }
            }
        });
    list.response.named(egui::Role::ComboBox, "Size of the screen");
    for (i, name) in ["Width of the screen", "Height of the screen"].into_iter().enumerate() {
        let r = ui.add(DragValue::new(&mut s.size[i]).range(200..=8000).speed(4.0));
        r.named(egui::Role::SpinButton, name);
        r.on_hover_text(name);
    }
    if s.size != before {
        s.view = View::default();
        s.near.again();
    }
}
fn words(ui: &mut Ui, cx: &mut Cx) {
    let Some(live) = &cx.live else { return };
    let (texts, s) = (&live.a.texts, &mut cx.ed.screens);
    let own = s.tongue == Tongue::Own && s.text == 100;
    let sign = theme::icon(icons::TRANSLATE).color(if own { theme::weak() } else { theme::accent() });
    let menu = ui.menu_button(sign, |ui| {
        ui.set_min_width(180.0);
        for t in Tongue::all(texts) {
            if ui.radio(t == s.tongue, t.title(texts)).clicked() {
                s.tongue = t;
            }
        }
        ui.separator();
        for size in LARGE {
            if ui.radio(*size == s.text, format!("Text size {size} %")).clicked() {
                s.text = *size;
            }
        }
    });
    menu.response.named(egui::Role::Button, "Language and size of the texts");
}
pub fn title(kind: Kind) -> &'static str {
    match kind {
        Kind::Column => "Column",
        Kind::Row => "Row",
        Kind::Stack => "Stack",
        Kind::Grid => "Grid",
        Kind::Scroll => "Scroll area",
        Kind::List => "List",
        Kind::Panel => "Panel",
        Kind::Button => "Button",
        Kind::Text => "Text",
        Kind::Hint => "Key hint",
        Kind::Icon => "Icon",
        Kind::Image => "Picture",
        Kind::Rule => "Line",
        Kind::Bar => "Bar",
        Kind::Space => "Space",
        Kind::Fill => "Filler",
        Kind::Custom => "Own drawing",
        Kind::Slot => "Blocks of a script",
    }
}
pub fn sign(kind: Kind) -> &'static str {
    match kind {
        Kind::Column => icons::ROWS,
        Kind::Row => icons::COLUMNS,
        Kind::Stack => icons::STACK,
        Kind::Grid => icons::GRID_FOUR,
        Kind::Scroll => icons::SCROLL,
        Kind::List => icons::LIST_BULLETS,
        Kind::Panel => icons::APP_WINDOW,
        Kind::Button => icons::CURSOR_CLICK,
        Kind::Text => icons::TEXT_T,
        Kind::Hint => icons::KEYBOARD,
        Kind::Icon => icons::STAR,
        Kind::Image => icons::IMAGE,
        Kind::Rule => icons::MINUS,
        Kind::Bar => icons::BATTERY_MEDIUM,
        Kind::Space => icons::SQUARE,
        Kind::Fill => icons::ARROWS_OUT_LINE_HORIZONTAL,
        Kind::Custom => icons::CODE,
        Kind::Slot => icons::PUZZLE_PIECE,
    }
}
