use super::{
    Versions,
    work::{At, Detail, File, Object},
};
use crate::{
    named::Named,
    review::short,
    theme::{self, ROW, icons, widgets},
};
use egui::{Align2, Color32, FontId, Frame, Label, Margin, RichText, Role, Sense, Ui, vec2};
use serde_json::json;
use skald_edit::git::Version;

const SHOWN: usize = 300;

fn look(how: &str) -> (&'static str, Color32) {
    match how {
        "new" => (icons::PLUS_CIRCLE, theme::good()),
        "gone" => (icons::MINUS_CIRCLE, theme::bad()),
        _ => (icons::PENCIL_SIMPLE, theme::accent()),
    }
}
pub fn version(ui: &mut Ui, v: &Version, open: bool) -> bool {
    let resp = widgets::pair(ui, &v.text, &format!("{}, {}", v.by, v.ago), open);
    resp.on_hover_text(format!("{}\n{}\nNumber {}", v.text, v.when, v.version)).clicked()
}
pub fn files(ui: &mut Ui, versions: &mut Versions, of: Option<&Version>, files: &[File]) {
    ui.spacing_mut().item_spacing.y = 1.0;
    for f in files.iter().take(SHOWN) {
        let at = At { version: of.map(|v| v.version.clone()), file: Some(f.file.clone()) };
        let open = versions.open == at;
        if row(ui, f, open) {
            versions.toggle_file(at);
        }
        if open {
            one(ui, versions, of, f);
        }
    }
    if files.len() > SHOWN {
        ui.weak(format!("and {} more", files.len() - SHOWN));
    }
}
fn row(ui: &mut Ui, f: &File, open: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let says = if f.what.is_empty() { f.how.clone() } else { format!("{}: {}", f.how, f.what) };
    resp.named(Role::Row, &f.file).unfolds(open).holds(&says);
    if resp.hovered() || open {
        ui.painter().rect_filled(r, theme::ROUND, if open { theme::raised() } else { theme::hover() });
    }
    let (icon, color) = look(&f.how);
    let font = FontId::proportional(14.0);
    ui.painter().text(r.left_center() + vec2(6.0, 0.0), Align2::LEFT_CENTER, icon, font, color);
    let name = widgets::cut(ui, &f.file, 12.5, theme::text(), r.width() * 0.6);
    let left = 28.0 + name.size().x + 10.0;
    ui.painter().galley(r.left_center() + vec2(28.0, -name.size().y / 2.0), name, theme::text());
    if r.width() > left + 30.0 {
        let what = widgets::cut(ui, &f.what, 11.5, theme::weak(), r.width() - left - 6.0);
        ui.painter().galley(r.left_center() + vec2(left, -what.size().y / 2.0), what, theme::weak());
    }
    resp.on_hover_text(format!("{}\n{says}", f.file)).clicked()
}
fn one(ui: &mut Ui, versions: &mut Versions, of: Option<&Version>, f: &File) {
    let frame = Frame::new().fill(theme::well()).corner_radius(8).inner_margin(Margin::same(7));
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 3.0;
        match &versions.detail {
            Some(Ok(detail)) => details(ui, f, detail),
            Some(Err(e)) => drop(ui.add(Label::new(RichText::new(e).color(theme::bad())).wrap())),
            None => {}
        }
        ui.add_space(3.0);
        let (text, version) = match of {
            Some(v) => ("Bring back this file as it was here", v.version.as_str()),
            None => ("Take back the changes in this file", "last"),
        };
        if ui.add_enabled(!versions.waits(), egui::Button::new(text)).clicked() {
            versions.wish("git.back", json!({"version": version, "file": f.file}));
        }
    });
}
fn details(ui: &mut Ui, f: &File, detail: &Detail) {
    for o in &detail.objects {
        object(ui, o);
    }
    if detail.objects.is_empty() && detail.lines.is_empty() {
        ui.label(
            RichText::new(if f.what.is_empty() { "Not a text, so nothing to compare" } else { f.what.as_str() }).weak(),
        );
    }
    for l in detail.lines.iter().filter(|_| detail.objects.is_empty()) {
        let color = match l.chars().next() {
            Some('+') => theme::good(),
            Some('-') => theme::bad(),
            Some('@') => theme::faint(),
            _ => theme::weak(),
        };
        let text = l.strip_prefix("@ ").map_or(l.clone(), |n| format!("line {n}"));
        ui.add(Label::new(RichText::new(text).monospace().size(11.5).color(color)).truncate());
    }
}
fn object(ui: &mut Ui, o: &Object) {
    let (icon, color) = look(&o.how);
    ui.horizontal(|ui| {
        ui.label(RichText::new(icon).color(color));
        ui.label(theme::strong(&o.object).size(12.5));
        ui.label(RichText::new(&o.how).size(11.5).color(color));
    });
    for k in &o.keys {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.add_space(20.0);
            let text = |t: String, c: Color32| RichText::new(t).size(11.5).color(c);
            let value = |v: &serde_json::Value| short(&Some(v.clone()).filter(|v| !v.is_null()));
            ui.label(text(k.key.clone(), theme::weak()));
            ui.label(text(value(&k.old), theme::faint()));
            ui.label(text(icons::ARROW_RIGHT.into(), theme::faint()));
            ui.label(text(value(&k.new), theme::code()));
        });
    }
}
