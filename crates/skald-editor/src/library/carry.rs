use super::{
    cards::{Card, join, last, parent},
    deed, packs,
};
use crate::{
    drag::{self, Load},
    editor::Cx,
    theme, viewport,
};
use egui::{Id, LayerId, Order, Rect, Stroke, StrokeKind, Ui, vec2};
use skald_edit::{Item, Value};

enum Wish {
    Move(Vec<(String, String)>),
    Prefab(Vec<Item>),
    No(String),
}

pub fn load(cx: &Cx, card: &Card) -> Load {
    let desk = &cx.ed.library.desk;
    let all: Vec<&Card> = if desk.has(card) { desk.picked.iter().collect() } else { vec![card] };
    let assets: Vec<_> = all.iter().filter_map(|c| Some(c.entry.as_ref()?.asset.clone())).collect();
    if assets.len() == all.len() {
        return Load::Assets(assets);
    }
    if let Some(name) = card.path.as_deref().filter(|_| all.len() == 1).and_then(packs::component) {
        return Load::Component { name, values: Value::Null };
    }
    Load::Files(all.iter().filter_map(|c| c.path.clone()).collect())
}
fn wish(cx: &Cx, load: &Load, dir: &str) -> Option<Wish> {
    let files = match load {
        Load::Files(f) => f.clone(),
        Load::Assets(all) => {
            let path = |a| cx.ed.library.get(a).and_then(|e| e.path.clone());
            let own: Vec<String> = all.iter().filter_map(path).collect();
            if own.len() < all.len() {
                return Some(Wish::No("This is no file of its own, it cannot be moved".into()));
            }
            own
        }
        Load::Objects(all) if dir == "prefabs" || dir.starts_with("prefabs/") => {
            return Some(Wish::Prefab(all.clone()));
        }
        Load::Objects(_) => return Some(Wish::No("Drop it on the folder prefabs to make a prefab of it".into())),
        _ => return None,
    };
    let moves: Vec<_> = files.into_iter().filter(|f| parent(f) != dir && f != dir).collect();
    if moves.is_empty() {
        return None;
    }
    if let Some(name) = moves.iter().find_map(|f| packs::of(f)) {
        return Some(Wish::No(format!("This comes from the package {name} and stays there")));
    }
    let moves: Vec<(String, String)> = moves.into_iter().map(|f| (f.clone(), join(dir, last(&f)))).collect();
    let no = moves.iter().find_map(|(from, to)| cx.ed.docs.p.why_not(from, to));
    Some(no.map_or(Wish::Move(moves), Wish::No))
}
pub fn target(ui: &Ui, cx: &mut Cx, r: Rect, dir: &str) -> bool {
    let Some(load) = drag::held(ui.ctx()).filter(|_| ui.rect_contains_pointer(r)) else { return false };
    let wish = match wish(cx, &load, dir) {
        Some(_) if cx.ed.play.on() => Wish::No("Stop playing first".into()),
        Some(w) => w,
        None => return false,
    };
    let place = if dir.is_empty() { "the top folder" } else { dir };
    let (text, ink) = match &wish {
        Wish::Move(all) if all.len() == 1 => (format!("Move {} to {place}", last(&all[0].0)), theme::accent()),
        Wish::Move(all) => (format!("Move {} files to {place}", all.len()), theme::accent()),
        Wish::Prefab(all) => (format!("Make a prefab of {}", crate::edits::count(all.len())), theme::accent()),
        Wish::No(why) => (why.clone(), theme::bad()),
    };
    ui.painter().rect_stroke(r.shrink(1.0), 4.0, Stroke::new(1.5, ink), StrokeKind::Inside);
    if let Some(m) = ui.ctx().pointer_latest_pos() {
        let g = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::unique("drop on files")));
        viewport::label(&g, m + vec2(18.0, 30.0), &text);
    }
    if ui.input(|i| i.pointer.any_released()) {
        drag::done(ui.ctx());
        match wish {
            Wish::Move(all) => deed::carry(cx, all),
            Wish::Prefab(all) => deed::prefab(cx, all, dir),
            Wish::No(why) => cx.ed.toasts.add(crate::toast::Tone::Info, why),
        }
    }
    true
}
