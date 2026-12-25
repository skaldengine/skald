//! Teile eines Prefabs: ansehen, für alle Exemplare ändern oder nur für dieses eine, auch in Prefabs in Prefabs.
use super::{
    form,
    schema::{self, Field},
};
use crate::named::Named;
use crate::{
    editor::{Cx, Editor},
    theme::{self, ROW, icons, widgets},
};
use egui::{Align2, FontId, RichText, Sense, Ui, vec2};
use skald_edit::{Item, ThingId, ThingKind};

/// Welches Teil gerade offen ist
#[derive(Default)]
pub struct Parts {
    /// Exemplar in der Szene
    of: Option<ThingId>,
    /// Vom Exemplar bis zum Teil, siehe [`skald_edit::Project::part_path`]
    chain: Vec<ThingId>,
    /// Änderungen gelten für jedes Exemplar
    all: bool,
}
impl Parts {
    pub fn open(&mut self, of: ThingId, chain: Vec<ThingId>) {
        (self.of, self.chain) = (Some(of), chain);
    }
    pub fn chain(&self, of: ThingId) -> &[ThingId] {
        if self.of == Some(of) { &self.chain } else { &[] }
    }
}
impl Editor {
    /// Klick auf etwas, das schon ausgewählt ist: das Teil darunter, sonst wieder das Ganze
    pub fn part_clicked(&mut self, item: Option<Item>, id: Option<u32>) {
        let again = item.filter(|i| self.select.primary() == Some(*i));
        let part = again.and_then(|i| Some((i.thing, self.docs.map.part.get(&id?)?.clone())));
        let (of, chain) = part.map_or((None, vec![]), |(t, c)| (Some(t), c));
        (self.parts.of, self.parts.chain) = (of, chain);
    }
    /// Dinge der Welt, die zum offenen Teil gehören
    pub fn part_ids(&self) -> Vec<u32> {
        let Some(of) = self.parts.of.filter(|o| self.select.primary() == Some((*o).into())) else { return vec![] };
        let (c, m) = (&self.parts.chain, &self.docs.map);
        let mine = |id: &u32| !c.is_empty() && m.part.get(id).is_some_and(|p| p.starts_with(c));
        m.ids(of.into()).into_iter().filter(mine).collect()
    }
}

/// Unter dem Kopf des Inspektors. Rückgabe: Ein Teil ist offen, die Felder des Ganzen bleiben weg
pub fn ui(ui: &mut Ui, cx: &mut Cx, of: ThingId, filter: &str) -> bool {
    let p = &cx.ed.docs.p;
    let chain = cx.ed.parts.chain(of).to_vec();
    // Das Teil kann inzwischen gelöscht sein
    let chain = if chain.iter().all(|t| p.exists(*t)) { chain } else { vec![] };
    cx.ed.parts.open(of, chain.clone());
    if chain.is_empty() {
        let n = p.parts(of).len();
        let title = format!("Parts ({n})");
        let inside = |ui: &mut Ui| {
            if widgets::mini(ui, icons::SIGN_IN, "Open the prefab in place, to add, move and delete its parts")
                .clicked()
            {
                cx.ed.run("prefab.open");
            }
        };
        if widgets::section_as(ui, "parts", &title, icons::PACKAGE, true, inside) {
            list(ui, cx, of, &chain);
            ui.add_space(5.0);
        }
        return false;
    }
    path(ui, cx, of, &chain);
    scope(ui, cx, of, &chain);
    ui.add_space(4.0);
    list(ui, cx, of, &chain);
    let last = chain[chain.len() - 1];
    let Some(info) = cx.ed.docs.p.info(last) else { return true };
    let fields = schema::fields(info.kind, &info.key);
    if cx.ed.parts.all {
        form::show(ui, cx, &[last.into()], fields, filter);
    } else if let Some(own) = own(cx, &chain, fields) {
        form::show(ui, cx, &[of.into()], &own, filter);
    } else {
        ui.add_space(4.0);
        ui.label("This part has no name yet. It needs one before one copy can differ from the others.");
        if ui.button("Give it a name").clicked() {
            let c = chain.clone();
            cx.ed.edit("Name the part", |p| c.iter().try_for_each(|t| p.part_name(*t).map(drop)));
        }
    }
    true
}
/// Dieselben Felder, aber geschrieben wird `set.<teil>.<feld>` am Exemplar. Vorgabe ist, was im Prefab steht
fn own(cx: &Cx, chain: &[ThingId], fields: &[Field]) -> Option<Vec<Field>> {
    let p = &cx.ed.docs.p;
    let last = *chain.last()?;
    p.part_path(chain, "")?;
    // Name und Ordner gehören dem Prefab, und eine ganze Tabelle lässt sich nur dort anlegen
    let fits = |f: &&Field| {
        !["name", "group"].contains(&&*f.path) && f.part.as_ref().is_none_or(|t| p.get(last, t.as_str()).is_some())
    };
    let one = |f: &Field| {
        let default = p.part_value(chain, &f.path).unwrap_or(f.default.clone());
        let path = p.part_path(chain, &f.path)?;
        Some(Field { path, part: None, default, ..f.clone() })
    };
    fields.iter().filter(fits).map(one).collect()
}
/// Vom Exemplar bis hierher, jede Stufe führt zurück
fn path(ui: &mut Ui, cx: &mut Cx, of: ThingId, chain: &[ThingId]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let whole = cx.ed.docs.name(of.into());
        let mut to = ui.link(format!("{}  {whole}", icons::PACKAGE)).clicked().then_some(0);
        for (k, t) in chain.iter().enumerate() {
            ui.label(RichText::new(icons::CARET_RIGHT).size(10.0).color(theme::FAINT));
            let name = cx.ed.docs.name((*t).into());
            if k + 1 == chain.len() {
                ui.label(theme::strong(name));
            } else if ui.link(name).clicked() {
                to = Some(k + 1);
            }
        }
        if let Some(n) = to {
            cx.ed.parts.open(of, chain[..n].to_vec());
        }
    });
}
/// Nur hier oder überall?
fn scope(ui: &mut Ui, cx: &mut Cx, of: ThingId, chain: &[ThingId]) {
    let n = copies(cx, of, chain);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.selectable_value(&mut cx.ed.parts.all, false, "Only this copy");
        let all = if n == 1 { "The prefab".into() } else { format!("All {n} copies") };
        let tip =
            "Changes the file of the prefab: every copy in every scene follows, unless it says something else itself";
        ui.selectable_value(&mut cx.ed.parts.all, true, all).on_hover_text(tip);
        let out = cx.ed.docs.p.part_left_out(of, chain);
        let (icon, tip) = if out {
            (icons::EYE_SLASH, "This copy goes without the part. Click to bring it back")
        } else {
            (icons::EYE, "Leave the part out of this copy")
        };
        if widgets::mini(ui, icon, tip).clicked() {
            let c = chain.to_vec();
            let label = if out { "Bring the part back" } else { "Leave the part out" };
            cx.ed.edit(label, |p| {
                c.iter().try_for_each(|t| p.part_name(*t).map(drop))?;
                p.leave_out(of, &c, !out)
            });
        }
    });
}
/// Exemplare des Prefabs, in dessen Datei das Teil steht, in allem, was offen ist
fn copies(cx: &Cx, of: ThingId, chain: &[ThingId]) -> usize {
    let p = &cx.ed.docs.p;
    let holder = chain.len().checked_sub(2).map_or(of, |k| chain[k]);
    let name = p.get(holder, "prefab").and_then(|v| Some(v.as_str()?.to_string()));
    name.map_or(1, |n| p.instances(&n).len().max(1))
}
/// Teile des Exemplars oder des offenen Prefabs darin
fn list(ui: &mut Ui, cx: &mut Cx, of: ThingId, chain: &[ThingId]) {
    let parts = cx.ed.docs.p.parts(*chain.last().unwrap_or(&of));
    if parts.is_empty() {
        return;
    }
    let area =
        egui::ScrollArea::vertical().id_salt(("parts", chain.len())).max_height(ROW * 8.0).auto_shrink([false, true]);
    area.show_rows(ui, ROW, parts.len(), |ui, range| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for t in &parts[range] {
            let Some(info) = cx.ed.docs.p.info(*t) else { continue };
            let mut here = chain.to_vec();
            here.push(*t);
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
            resp.named(egui::Role::Row, &info.label);
            let g = ui.painter();
            if resp.hovered() {
                g.rect_filled(r, 3.0, theme::HOVER);
            }
            let changed = cx
                .ed
                .docs
                .p
                .part_path(&here, "")
                .is_some_and(|w| cx.ed.docs.p.get(of, w.trim_end_matches('.')).is_some());
            let out = cx.ed.docs.p.part_left_out(of, &here);
            let (left, small) = (Align2::LEFT_CENTER, FontId::proportional(12.0));
            let ink = if out { theme::FAINT } else { theme::TEXT };
            g.text(r.left_center() + vec2(10.0, 0.0), left, icons::of_kind(&info.key), small.clone(), theme::WEAK);
            let end = g.text(r.left_center() + vec2(30.0, 0.0), left, &info.label, small.clone(), ink).right();
            let more = match (out, changed, info.key == ThingKind::Prefab.key()) {
                (true, ..) => "left out here",
                (_, true, _) => "changed here",
                (_, _, true) => icons::CARET_RIGHT,
                _ => "",
            };
            let color = if changed { theme::ACCENT } else { theme::FAINT };
            if end < r.right() - 90.0 {
                g.text(
                    r.right_center() - vec2(8.0, 0.0),
                    Align2::RIGHT_CENTER,
                    more,
                    FontId::proportional(11.0),
                    color,
                );
            }
            if resp.clicked() {
                cx.ed.parts.open(of, here);
            }
        }
    });
}
