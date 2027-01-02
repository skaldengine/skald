mod pick;
mod stock;

use crate::{
    Action,
    asset::{Asset, AssetKind},
    editor::Cx,
    job::Job,
    log::{Level, post},
    theme::{self, icons},
    toast::Tone,
    viewport,
};
use egui::{Align2, Context, FontId, Frame, Id, LayerId, Margin, Order, Stroke, TextEdit, Ui, vec2};
use pick::Pick;
use std::{collections::VecDeque, path::Path};
use stock::Stock;

pub const ACTIONS: &[Action] = &[
    Action::new("file.import", "Import models …", "Ctrl+Shift+I", |cx| {
        cx.ed.import.pick = Some(Pick::open(cx.ed.import.last.clone()));
    })
    .icon(icons::DOWNLOAD_SIMPLE)
    .menu("File")
    .gap(),
    Action::new("figure.new", "Figure to play", "", |cx| {
        let name = stock::free(&cx.ed.root.game(&cx.ed.game), "hero");
        let args = ["model", "new", &name, "--like", "figure"].map(String::from).into();
        cx.ed.import.queue.push_back(Task { name, args, after: After::Stands });
    })
    .icon(icons::PERSON_SIMPLE_RUN)
    .menu("Create")
    .when(|cx| !cx.ed.look.flat),
    Action::new("model.new", "New model from stock …", "", |cx| {
        cx.ed.import.stock = Some(Stock::models(&cx.ed.root.game(&cx.ed.game)));
    })
    .icon(icons::CUBE)
    .menu("Create"),
    Action::new("surface.new", "New material from stock …", "", |cx| {
        cx.ed.import.stock = Some(Stock::surfaces(&cx.ed.root.game(&cx.ed.game)));
    })
    .icon(icons::PALETTE)
    .menu("Create"),
];

#[derive(Clone, Copy, PartialEq)]
enum After {
    Told,
    Stands,
    Surface,
}
struct Task {
    name: String,
    args: Vec<String>,
    after: After,
}
#[derive(Default)]
pub struct Import {
    queue: VecDeque<Task>,
    now: Option<(Task, Job)>,
    pick: Option<Pick>,
    stock: Option<Stock>,
    fresh: Option<Asset>,
    last: Option<std::path::PathBuf>,
}
impl Import {
    pub fn is_busy(&self) -> bool {
        self.now.is_some() || !self.queue.is_empty()
    }
}
pub fn known(p: &Path) -> bool {
    let end = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    skald_read::MODELS.iter().chain(&skald_read::SCENES).chain(&skald_read::MOTIONS).any(|e| *e == end)
}
fn words(s: &str) -> Vec<String> {
    let (mut out, mut quoted, mut open) = (vec![], false, false);
    for c in s.chars() {
        if c == '"' {
            quoted = !quoted;
        } else if c.is_whitespace() && !quoted {
            open = false;
            continue;
        }
        if !std::mem::replace(&mut open, true) {
            out.push(String::new());
        }
        if let Some(w) = out.last_mut().filter(|_| c != '"') {
            w.push(c);
        }
    }
    out
}
fn short(p: &str) -> String {
    Path::new(p).file_name().map_or(p.into(), |n| n.to_string_lossy().into_owned())
}
fn window<T>(ctx: &Context, id: &'static str, add: impl FnOnce(&mut Ui) -> T) -> T {
    let area = egui::Area::new(Id::unique(id)).order(Order::Foreground).anchor(Align2::CENTER_TOP, vec2(0.0, 90.0));
    area.show(ctx, |ui| {
        crate::named::Named::named(&*ui, egui::Role::Dialog, id);
        let f = Frame::new().fill(theme::popup()).corner_radius(12).stroke(Stroke::new(1.0, theme::rim()));
        f.shadow(ui.visuals().window_shadow).inner_margin(Margin::same(14)).show(ui, add).inner
    })
    .inner
}
fn field(t: &mut String) -> TextEdit<'_> {
    TextEdit::singleline(t).desired_width(f32::INFINITY).margin(Margin::symmetric(8, 5))
}
impl Import {
    pub fn open(&self) -> bool {
        self.pick.is_some() || self.stock.is_some()
    }
    fn add(&mut self, p: &Path, options: &str) {
        let file = p.to_string_lossy().into_owned();
        let name = short(&file);
        let args = ["import".into(), file].into_iter().chain(words(options)).collect();
        self.queue.push_back(Task { name, args, after: After::Told });
    }
}

pub fn drops(ctx: &Context, cx: &mut Cx) {
    let (over, dropped) = ctx.input(|i| (!i.raw.hovered_files.is_empty(), i.raw.dropped_files.clone()));
    if over {
        let all = ctx.content_rect();
        let g = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("import drop")));
        g.rect_filled(all, 0.0, theme::shade(150));
        let text = format!("{}  Drop to import into the game", icons::DOWNLOAD_SIMPLE);
        g.text(all.center(), Align2::CENTER_CENTER, text, FontId::proportional(20.0), theme::bright());
    }
    for f in dropped {
        let p = f.path();
        if p.is_dir() || known(p) {
            cx.ed.import.add(p, "");
        } else {
            let t = format!(
                "{} is no model. The import reads {}, .bvh, .vrma and folders",
                short(&p.to_string_lossy()),
                skald_read::endings()
            );
            cx.ed.toasts.add(Tone::Bad, t);
        }
    }
}
pub fn step(ctx: &Context, cx: &mut Cx) {
    pick::ui(ctx, cx);
    stock::ui(ctx, cx);
    if let Some((_, job)) = &mut cx.ed.import.now
        && let Some((good, out)) = job.done()
    {
        let task = cx.ed.import.now.take().map(|n| n.0);
        match task {
            Some(t) if t.after == After::Told => told(cx, &t.name, good, &out),
            Some(t) => made(cx, &t, good, &out),
            None => {}
        }
    }
    let ed = &mut *cx.ed;
    if let Some(new) = ed.import.fresh.take_if(|a| ed.library.get(a).is_some()) {
        viewport::place(cx, &new);
    }
    if cx.ed.import.now.is_some() {
        return;
    }
    let Some(o) = cx.ed.import.queue.pop_front() else { return };
    let args: Vec<&str> = o.args.iter().map(String::as_str).collect();
    match Job::start(&cx.ed.root, &cx.ed.game, &args, ctx) {
        Ok(j) => {
            cx.ed
                .toasts
                .add(Tone::Info, format!("{} {}", if o.after == After::Told { "Importing" } else { "Making" }, o.name));
            cx.ed.import.now = Some((o, j));
        }
        Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{} could not be started: {e:#}", o.name)),
    }
}
fn made(cx: &mut Cx, t: &Task, good: bool, out: &str) {
    let name = &t.name;
    if good {
        cx.ed.library.again();
        if t.after == After::Surface {
            cx.ed.toasts.add(Tone::Good, format!("Made {name}. Drag it from the files onto a thing"));
            cx.ed.open_material(name);
        } else if cx.ed.look.flat || cx.ed.play.on() {
            cx.ed.toasts.add(Tone::Good, format!("Made {name}. Drag it from the files into the scene"));
            cx.ed.find_in("library", name);
        } else {
            cx.ed.toasts.add(Tone::Good, format!("Made {name}. It stands where the camera looks"));
            cx.ed.import.fresh = Some(Asset { kind: AssetKind::Prefab, name: name.clone() });
        }
        return;
    }
    let last = out.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("no reason given");
    let text = format!("{name} could not be made: {}", last.trim_start_matches("Error: "));
    post(Level::Error, text.clone());
    cx.ed.toasts.add(Tone::Bad, text);
}
fn told(cx: &mut Cx, name: &str, good: bool, out: &str) {
    let lines: Vec<&str> = out.lines().map(str::trim_end).filter(|l| !l.is_empty()).collect();
    for l in &lines {
        let bad = l.trim_start().starts_with("Failed:") || !good && lines.last() == Some(l);
        post(if bad { Level::Error } else { Level::Info }, l.to_string());
    }
    let notes = lines.iter().filter(|l| l.trim_start().starts_with("Note:")).count();
    let last = lines.last().copied().unwrap_or("no reason given");
    let some = lines.iter().rfind(|l| l.starts_with("Imported "));
    let (tone, text) = match (good, notes) {
        (false, _) if some.is_some() => (Tone::Bad, format!("{}. The console says why", some.unwrap_or(&""))),
        (false, _) => (Tone::Bad, format!("{name} could not be imported: {}", last.trim_start_matches("Error: "))),
        (_, 0) => (Tone::Good, format!("Imported {name}")),
        (_, 1) => (Tone::Good, format!("Imported {name}. The console has a note about it")),
        (_, n) => (Tone::Good, format!("Imported {name}. The console has {n} notes about it")),
    };
    cx.ed.toasts.add(tone, text);
    cx.ed.library.again();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn models_are_told_from_other_files() {
        assert!(known(Path::new("a/Chair.FBX")) && known(Path::new("walk.bvh")) && known(Path::new("x.glb")));
        assert!(!known(Path::new("wood.png")) && !known(Path::new("castle.blend")));
        assert_eq!(short("a/b/c.fbx"), "c.fbx");
        assert_eq!(
            words(r#" --split  --bones "C:\my rigs\ä b.toml" "" "#),
            ["--split", "--bones", r"C:\my rigs\ä b.toml", ""]
        );
    }
}
