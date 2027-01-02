use super::{
    Packages,
    order::Order,
    work::{Stand, stand},
};
use crate::{
    editor::{Cx, Editor},
    start::main_button,
    theme::{self, icons},
    toast::Tone,
};
use egui::{Align, Button, Frame, Label, Layout, Rect, RichText, Sense, Stroke, Ui, UiBuilder, pos2, vec2};
use skald_packages::{lacks::named, moved};
use std::{
    collections::BTreeSet,
    path::Path,
    thread::{JoinHandle, sleep},
    time::{Duration, Instant},
};

pub const HIGH: f32 = 30.0;
const WIDE: f32 = 420.0;
const COMMAND: &str = "run skald upgrade";
const AT_WORK: Duration = Duration::from_secs(3);

#[derive(Default)]
pub struct Repairs {
    at: Option<(Stand, bool)>,
    there: BTreeSet<String>,
    look: Option<JoinHandle<Option<String>>>,
    old: Option<String>,
    later: bool,
}
pub struct Repair {
    order: Order,
    text: String,
}

impl Packages {
    pub fn repair(&self, message: &str) -> Option<Repair> {
        if let Some(name) = moved::wanted(message) {
            let text = format!("Add the package {name}");
            return (!self.repairs.there.contains(name)).then(|| Repair { order: Order::new("add", name), text });
        }
        let helps = self.repairs.old.is_some() && message.contains(COMMAND);
        let order = helps.then(|| Order::all("upgrade").with("--packages"))?;
        Some(Repair { order, text: "Bring the game up to date".into() })
    }
    pub fn hint(&self) -> Option<&String> {
        self.repairs.old.as_ref().filter(|_| !self.repairs.later)
    }
}
impl Repair {
    pub fn press(&self, cx: &mut Cx) {
        cx.ed.projects.packages.wish(self.order.clone());
    }
    fn button(&self, ui: &mut Ui, cx: &mut Cx) {
        let doing = cx.ed.projects.packages.doing().map(|doing| format!("{doing} …"));
        let text = doing.as_deref().unwrap_or(&self.text);
        let b = ui.add_enabled_ui(doing.is_none(), |ui| main_button(ui, icons::PUZZLE_PIECE, text, true)).inner;
        if b.on_hover_text(self.tip()).clicked() {
            self.press(cx);
        }
    }
    fn tip(&self) -> String {
        format!("The same as: skald {}", self.order.args().join(" ").replace("-- ", ""))
    }
    pub fn in_row(&self, ui: &mut Ui, row: Rect, nr: usize) -> bool {
        let side = UiBuilder::new().max_rect(row).id_salt(("repair", nr)).layout(Layout::right_to_left(Align::Center));
        let text = RichText::new(&self.text).size(11.5).color(theme::on_accent());
        let b = Button::new(text).small().fill(theme::accent()).min_size(vec2(0.0, row.height() - 2.0));
        ui.new_child(side).add(b).on_hover_text(self.tip()).clicked()
    }
}
impl Editor {
    pub fn failed(&mut self, why: String) {
        log::error!("{why}");
        if self.projects.packages.repair(&why).is_some() {
            self.problem = Some(why.clone());
        }
        self.toasts.add(Tone::Bad, why);
    }
}

pub fn below(ui: &mut Ui, cx: &mut Cx, message: &str, all: Rect, y: f32) {
    let y = y.min(all.bottom() - HIGH - 8.0).max(all.top());
    let rect = Rect::from_min_size(pos2(all.center().x - WIDE / 2.0, y), vec2(WIDE, HIGH));
    let middle = UiBuilder::new().max_rect(rect).id_salt("repair").layout(Layout::top_down(Align::Center));
    let packages = &cx.ed.projects.packages;
    match (packages.repair(message), moved::wanted(message)) {
        (Some(repair), _) => repair.button(&mut ui.new_child(middle), cx),
        (None, Some(name)) => {
            let text = format!("The package {name} is in the game now. Start it again");
            ui.new_child(middle).label(RichText::new(text).color(theme::good()));
        }
        _ => {}
    }
}
pub fn note(ui: &mut Ui, cx: &mut Cx) {
    let packages = &cx.ed.projects.packages;
    let Some(text) = cx.ed.problem.clone().or(packages.hint().cloned()) else { return };
    let (Some(repair), is_hint) = (packages.repair(&text), cx.ed.problem.is_none()) else { return };
    let line = Stroke::new(1.0, theme::bad());
    Frame::new().fill(theme::popup()).stroke(line).corner_radius(6).inner_margin(12).show(ui, |ui| {
        ui.add(Label::new(RichText::new(format!("{}  {text}", icons::WARNING)).color(theme::bright())).wrap());
        ui.add_space(8.0);
        let size = vec2(ui.available_width().min(WIDE), HIGH);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        banner(ui, cx, &repair, rect, is_hint);
    });
    ui.add_space(22.0);
}
pub fn banner(ui: &mut Ui, cx: &mut Cx, repair: &Repair, rect: Rect, is_hint: bool) {
    let line = UiBuilder::new().max_rect(rect).id_salt("repair").layout(Layout::left_to_right(Align::Center));
    let ui = &mut ui.new_child(line);
    repair.button(ui, cx);
    if is_hint && ui.add(Button::new("Not now").min_size(vec2(0.0, HIGH))).clicked() {
        cx.ed.projects.packages.repairs.later = true;
    }
}
fn await_upgrade(game: &Path) {
    let end = Instant::now() + AT_WORK;
    while skald_upgrade::unfinished(game) && Instant::now() < end {
        sleep(Duration::from_millis(50));
    }
}
pub(super) fn step(cx: &mut Cx) {
    let game = cx.ed.docs.p.game().to_path_buf();
    let now = (stand(cx), skald_upgrade::unfinished(&game));
    let works = cx.ed.projects.packages.is_busy();
    let all = &mut cx.ed.projects.packages.repairs;
    if let Some(look) = all.look.take_if(|look| look.is_finished()) {
        let old = look.join().unwrap_or_default();
        if let Some(told) = old.as_ref().filter(|_| all.old.is_none()) {
            log::warn!("{told}");
        }
        all.old = old;
    }
    if !works && all.at != Some(now) {
        (all.at, all.there) = (Some(now), named(&game));
        let look = move || {
            await_upgrade(&game);
            let old = skald_upgrade::hint(&game);
            crate::wake::draw();
            old
        };
        all.look = std::thread::Builder::new().name("old names".into()).spawn(look).ok();
    }
}
