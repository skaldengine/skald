//! Die Teile eines Effekts untereinander: Quellen, Rauch, Druckwelle, Licht und Klang.
use super::{Sheet, presets::PRESETS};
use crate::named::Named;
use crate::{
    asset::AssetKind,
    editor::Cx,
    theme::{self, icons, widgets},
    toast::Tone,
};
use egui::{Align, Align2, Color32, FontId, Layout, Rgba, Sense, Ui, UiBuilder, vec2};
use skald_edit::{ThingId, Value, json};

/// Ein Teil. `id` fehlt bei Effekten, die nicht im Spiel liegen
pub struct Part {
    pub kind: String,
    pub id: Option<ThingId>,
    /// Bei Quellen: die wievielte
    pub nr: Option<usize>,
    v: Value,
}
const MAKES: [(&str, &str, &str); 6] = [
    ("volume", icons::CLOUD, "Smoke and fire as a volume"),
    ("flow", icons::FIRE, "Smoke that flows"),
    ("push", icons::BROADCAST, "Shock wave"),
    ("light", icons::LIGHTBULB, "Light"),
    ("sound", icons::SPEAKER_HIGH, "Sound"),
    ("", icons::SLIDERS_HORIZONTAL, "The whole effect"),
];
impl Part {
    fn title(&self) -> String {
        if self.kind != "emitter" {
            return MAKES.iter().find(|m| m.0 == self.kind).map_or(self.kind.clone(), |m| m.2.into());
        }
        match self.v["name"].as_str().filter(|n| !n.is_empty()) {
            Some(n) => n.into(),
            None => format!("Particles {}", self.nr.unwrap_or(0) + 1),
        }
    }
    fn icon(&self) -> &'static str {
        if self.kind != "emitter" {
            return MAKES.iter().find(|m| m.0 == self.kind).map_or(icons::CIRCLE, |m| m.1);
        }
        if self.v["model"].as_str().is_some_and(|m| !m.is_empty()) {
            return icons::CUBE;
        }
        match self.v["look"].as_str().unwrap_or("smoke") {
            "smoke" => icons::CLOUD,
            "glow" => icons::SPARKLE,
            "spark" => icons::SHOOTING_STAR,
            "flame" => icons::FIRE,
            "drop" => icons::DROP,
            "leaf" => icons::LEAF,
            "flash" => icons::LIGHTNING,
            "star" => icons::STAR,
            "chunk" | "shard" => icons::DIAMOND,
            "paper" => icons::NOTE,
            "bubble" | "ring" | "shell" | "coin" | "vortex" | "rune" => icons::CIRCLE,
            "zap" | "arc" | "crack" => icons::LIGHTNING,
            "stain" => icons::DROP,
            "haze" | "shock" => icons::WAVES,
            _ => icons::DOTS_NINE,
        }
    }
    /// So hell, wie es der Bildschirm zeigen kann
    fn ink(&self) -> Option<Color32> {
        let key =
            if ["emitter", "light", "volume", "flow"].contains(&self.kind.as_str()) { "color" } else { return None };
        let c = [0, 1, 2].map(|i| self.v[key][i].as_f64().unwrap_or(1.0) as f32);
        let top = c.iter().fold(1.0f32, |a, b| a.max(*b));
        Some(Rgba::from_rgb(c[0] / top, c[1] / top, c[2] / top).into())
    }
}
/// Teile des offenen Effekts in der Reihenfolge der Datei. `text`: wenn er nicht im Spiel liegt
pub fn all(cx: &Cx, file: &str, text: &str) -> Vec<Part> {
    let mut nr = 0;
    let mut part = |kind: &str, id: Option<ThingId>, v: Value| {
        let own = (kind == "emitter").then_some(nr);
        nr += own.is_some() as usize;
        Part { kind: kind.into(), id, nr: own, v }
    };
    if cx.ed.effects.own {
        let p = &cx.ed.docs.p;
        return p
            .list(file)
            .iter()
            .map(|i| part(&i.key, Some(i.id), p.values(i.id).cloned().unwrap_or_default()))
            .collect();
    }
    let v: Value =
        toml::from_str::<toml::Table>(text).ok().and_then(|t| serde_json::to_value(t).ok()).unwrap_or_default();
    let mut out = vec![];
    for k in ["emitter", "volume", "flow", "push", "light", "sound"] {
        match &v[k] {
            Value::Array(a) => out.extend(a.iter().map(|v| part(k, None, v.clone()))),
            Value::Null => {}
            v => out.push(part(k, None, v.clone())),
        }
    }
    out
}

/// Was jemand mit einem Teil vorhat
enum Do {
    Pick,
    Only,
    Copy,
    Drop,
}
pub(super) fn ui(ui: &mut Ui, cx: &mut Cx, sheet: &mut Sheet, all: &[Part]) {
    ui.spacing_mut().item_spacing.y = 1.0;
    for p in all {
        let Some(what) = row(ui, sheet, p) else { continue };
        match (what, p.id) {
            (Do::Pick, _) => sheet.pick = p.id,
            (Do::Only, _) => sheet.only = if sheet.only == p.nr { None } else { p.nr },
            (Do::Copy, Some(id)) => {
                let new = cx.ed.edit(&format!("Duplicate {}", p.title()), |d| d.duplicate(&[id.into()]));
                sheet.pick = new.and_then(|n| n.first().map(|i| i.thing)).or(sheet.pick);
                sheet.only = None;
            }
            (Do::Drop, Some(id)) => {
                cx.ed.edit(&format!("Remove {}", p.title()), |d| d.delete(&[id.into()]));
                (sheet.pick, sheet.only) = (None, None);
            }
            _ => {}
        }
    }
}
fn row(ui: &mut Ui, sheet: &Sheet, p: &Part) -> Option<Do> {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 25.0), Sense::click());
    let on = p.id.is_some() && sheet.pick == p.id;
    resp.named(egui::Role::Row, &p.title()).on(on);
    let fill = match (on, resp.hovered()) {
        (true, _) => theme::ACCENT_DIM,
        (_, true) => theme::HOVER,
        _ => theme::WELL,
    };
    let g = ui.painter();
    g.rect_filled(r, 4.0, fill);
    let mid = Align2::CENTER_CENTER;
    g.text(r.left_center() + vec2(14.0, 0.0), mid, p.icon(), FontId::proportional(14.0), theme::TEXT);
    let room = r.width() - 120.0;
    let ink = if on { theme::BRIGHT } else { theme::TEXT };
    let name = widgets::cut(ui, &p.title(), 12.5, ink, room);
    let wide = name.size().x;
    ui.painter().galley(r.left_center() + vec2(28.0, -name.size().y / 2.0), name, ink);
    if let Some(c) = p.ink() {
        ui.painter().circle_filled(r.left_center() + vec2(38.0 + wide, 0.0), 4.0, c);
    }
    let mut out = resp.clicked().then_some(Do::Pick);
    let side = UiBuilder::new().max_rect(r.with_min_x(r.right() - 82.0)).id_salt((&p.kind, p.nr, p.id));
    let mut ui = ui.new_child(side.layout(Layout::right_to_left(Align::Center)));
    ui.spacing_mut().item_spacing.x = 0.0;
    if p.id.is_some() && !p.kind.is_empty() {
        if widgets::mini(&mut ui, icons::TRASH, "Remove it").clicked() {
            out = Some(Do::Drop);
        }
        if p.nr.is_some() && widgets::mini(&mut ui, icons::COPY, "Duplicate").clicked() {
            out = Some(Do::Copy);
        }
    }
    if p.nr.is_some() {
        let only = sheet.only == p.nr;
        let tip = if only { "Show the whole effect again" } else { "Show only this one in the preview" };
        if widgets::tool(&mut ui, true, only, theme::icon(icons::EYE), tip, 26.0).clicked() {
            out = Some(Do::Only);
        }
    }
    out
}

/// Knopf mit der Liste dessen, was dazukommen kann
pub(super) fn add(ui: &mut Ui, cx: &mut Cx, sheet: &mut Sheet, file: &str, all: &[Part]) {
    let mut new = None;
    ui.menu_button(format!("{}  Add", icons::PLUS), |ui| {
        for (title, icon, text) in PRESETS {
            if ui.button(format!("{icon}   {title}")).clicked() {
                new = Some(emitter(cx, file, all, title, text));
                ui.close();
            }
        }
        ui.separator();
        for (kind, icon, title) in MAKES.iter().filter(|m| !m.0.is_empty()) {
            let free = *kind == "volume" || !all.iter().any(|p| p.kind == *kind);
            if ui.add_enabled(free, egui::Button::new(format!("{icon}   {title}"))).clicked() {
                new = Some(other(cx, file, kind, title));
                ui.close();
            }
        }
    });
    if let Some(id) = new.flatten() {
        (sheet.pick, sheet.only) = (Some(id), None);
    }
}
fn emitter(cx: &mut Cx, file: &str, all: &[Part], title: &str, text: &str) -> Option<ThingId> {
    let last = all.iter().rfind(|p| p.kind == "emitter").and_then(|p| p.id);
    cx.ed.edit(&format!("Add {}", title.to_lowercase()), |p| {
        let free = |n: &str| p.free_name(file, n);
        let name = text.split('"').nth(1).map(|n| (n, free(n)));
        let text = name.map_or(text.into(), |(old, new)| text.replacen(old, &new, 1));
        p.insert(file, last, &format!("[[emitter]]\n{text}"))
    })
}
fn other(cx: &mut Cx, file: &str, kind: &str, title: &str) -> Option<ThingId> {
    let need = |cx: &mut Cx, what: &str| {
        cx.ed.toasts.add(Tone::Info, what);
        None
    };
    let v = match kind {
        "volume" => {
            let have = cx.live.as_ref().map(|l| l.a.list("volumes", "vol")).unwrap_or_default();
            let Some(f) = have.first() else {
                return need(cx, "The game has no volumes/ yet. The manual says under Effects how to make one");
            };
            json!({ "file": f, "height": 3, "seconds": 2 })
        }
        "sound" => {
            let Some(s) = cx.ed.library.names(AssetKind::Sound).next().map(String::from) else {
                return need(cx, "There is no sound in sounds/ yet");
            };
            json!({ "name": s })
        }
        "light" => json!({ "at": [0, 0.3, 0], "color": [1, 0.7, 0.4], "power": 12, "range": 8 }),
        "flow" => json!({ "area": [0.4, 0.1, 0.4], "size": 4 }),
        _ => json!({ "radius": 6, "power": 12, "life": 0.5 }),
    };
    cx.ed.edit(&format!("Add {}", title.to_lowercase()), |p| p.add_table(file, kind, kind == "volume", v))
}
