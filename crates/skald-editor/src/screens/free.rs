use super::{
    deeds,
    shot::{Shown, path, place},
};
use crate::{
    editor::Cx,
    flat2d::table::Screen as Glass,
    named::Named,
    theme::{self, icons},
};
use egui::{Frame, Id, Margin, Order, Rect, Role, Stroke, Ui, vec2};
use skald_edit::{Value, actions::Args, json};
use skald_screen::{Block, Kind, Screen, Size};

const KEYS: [&str; 4] = ["anchor", "x", "y", "room"];

#[derive(Clone, PartialEq, Debug)]
pub struct Spot {
    pub anchor: String,
    pub at: [f64; 2],
}
impl Spot {
    pub fn nearest(r: Rect, size: &Size, ltr: bool) -> Self {
        let (wide, k) = (size.units(), size.text / 100.0);
        let [left, top, w, h] = [r.left(), r.top(), r.width(), r.height()].map(f64::from);
        let left = if size.rtl && !ltr { wide - left - w } else { left };
        let ((across, x), (along, y)) =
            (side(left, w, wide, ["left", "right"]), side(top, h, 1080.0, ["top", "bottom"]));
        let anchor = match (along, across) {
            ("", "") => "center".into(),
            _ => format!("{along} {across}").trim().to_string(),
        };
        Self { anchor, at: [x / k, y / k] }
    }
    pub fn whole(self) -> Self {
        Self { at: self.at.map(f64::round), ..self }
    }
    pub fn values(&self) -> Value {
        json!({ "anchor": self.anchor, "x": tenth(self.at[0]), "y": tenth(self.at[1]) })
    }
}
fn side(from: f64, size: f64, all: f64, names: [&'static str; 2]) -> (&'static str, f64) {
    let (mid, end) = (from + (size - all) / 2.0, from + size - all);
    match () {
        _ if mid.abs() <= from.abs().min(end.abs()) => ("", mid),
        _ if from.abs() <= end.abs() => (names[0], from),
        _ => (names[1], end),
    }
}
fn tenth(v: f64) -> Value {
    let v = (v * 10.0).round() / 10.0;
    if v == v.trunc() { json!(v as i64) } else { json!(v) }
}

pub fn is_free(b: &Block) -> bool {
    b.up.is_some() && b.values.contains_key("anchor")
}
pub fn is_ltr(b: &Block) -> bool {
    b.values.get("ltr").and_then(|v| v.as_bool()) == Some(true)
}
pub fn may(s: &Screen, at: usize) -> bool {
    let Some(up) = s.blocks[at].up.filter(|_| !is_free(&s.blocks[at])) else { return false };
    let cuts = |b: &Block| {
        matches!(b.kind, Kind::Scroll | Kind::List | Kind::Button)
            || b.values.get("clip").is_some_and(|v| v.as_bool() != Some(false))
    };
    let mut all = std::iter::successors(Some(up), |i| s.blocks[*i].up);
    s.blocks[up].kind != Kind::Stack && all.all(|i| !cuts(&s.blocks[i]))
}
fn sizes(up: &Block, b: &Block, r: [f64; 2]) -> Vec<(&'static str, Value)> {
    let stretched = up.values.get("align").and_then(|v| v.as_str()) == Some("stretch");
    let (row, grid) = (up.kind == Kind::Row, up.kind == Kind::Grid);
    let bound = |key: &str| if key == "w" { row || stretched || grid } else { row && stretched || grid };
    let one = |(key, size): (&'static str, f64)| {
        let old = b.values.get(key)?;
        let number = old.as_float().or_else(|| old.as_integer().map(|n| n as f64));
        let share = old.as_str().is_some_and(|t| t.ends_with('%'));
        let moves = number.is_some_and(|n| (n - size).abs() > 0.5) || share && bound(key);
        moves.then(|| (key, tenth(size)))
    };
    [("w", r[0]), ("h", r[1])].into_iter().filter_map(one).collect()
}
fn freed(s: &Shown, at: usize) -> Option<Value> {
    let (b, size) = (&s.screen.blocks[at], &s.frame.size);
    let r = place(s.frame.blocks.iter().find(|p| !p.hidden && path(&p.id) == b.name)?.rect?);
    let mut with = Spot::nearest(r, size, is_ltr(b)).values();
    let room = [r.width(), r.height()].map(|v| f64::from(v) * 100.0 / size.text);
    with["room"] = json!(room.map(tenth));
    for (key, value) in sizes(&s.screen.blocks[b.up?], b, room) {
        with[key] = value;
    }
    Some(with)
}

pub fn leave(cx: &Cx) -> Option<Args> {
    let (own, mut args) = (&cx.ed.screens, deeds::picked(cx)?);
    let s = own.shot.shown()?;
    let at = s.screen.find(own.pick.as_deref()?).filter(|at| may(&s.screen, *at))?;
    args.0.insert("with".into(), freed(s, at)?);
    Some(args)
}
pub fn back(cx: &Cx) -> Option<Args> {
    let mut args = deeds::picked(cx)?;
    let b = cx.ed.screens.picked().filter(|b| is_free(b))?;
    let own = KEYS.iter().filter(|k| b.values.contains_key(**k));
    args.0.insert("with".into(), own.map(|k| (k.to_string(), Value::Null)).collect::<serde_json::Map<_, _>>().into());
    Some(args)
}
fn press(ui: &mut Ui, cx: &mut Cx, title: &str, sign: &str, id: &'static str, help: &str) {
    let r = ui.button(format!("{sign}  {title}"));
    r.named(Role::Button, title);
    if r.on_hover_text(help).clicked() {
        cx.ed.run(id);
        cx.ed.screens.hint = None;
    }
}
pub fn buttons(ui: &mut Ui, cx: &mut Cx) {
    let help = "Takes it out of its row: drag it anywhere in the picture. Its neighbours stay where they are";
    if leave(cx).is_some() {
        press(ui, cx, "Place freely", icons::ARROWS_OUT_CARDINAL, "screens.free", help);
    } else if back(cx).is_some() {
        let help = "Puts it where it stood among its neighbours";
        press(ui, cx, "Back into the row", icons::ARROW_U_UP_LEFT, "screens.back", help);
    }
}
pub fn hint(ui: &Ui, cx: &mut Cx, s: &Shown, v: &Glass, area: Rect) {
    let Some(name) = cx.ed.screens.hint.clone().filter(|n| cx.ed.screens.pick.as_ref() == Some(n)) else { return };
    let Some(at) = s.screen.find(&name).filter(|at| may(&s.screen, *at)) else { return };
    let Some(r) = s.frame.blocks.iter().find(|p| path(&p.id) == name).and_then(|p| p.rect) else { return };
    let up = s.screen.blocks[at].up.map_or(Kind::Column, |up| s.screen.blocks[up].kind);
    let window = egui::Area::new(Id::unique("place freely")).order(Order::Foreground).constrain_to(area);
    window.fixed_pos(v.rect(place(r)).left_bottom() + vec2(0.0, 8.0)).show(ui.ctx(), |ui| {
        ui.named(Role::Group, "Free or in a row");
        let f = Frame::new().fill(theme::popup()).corner_radius(12).stroke(Stroke::new(1.0, theme::rim()));
        f.inner_margin(Margin::symmetric(8, 5)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("In a {up} a drag only changes the order"));
                buttons(ui, cx);
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    fn near(r: [f32; 4], size: &Size) -> (String, [f64; 2]) {
        let s = Spot::nearest(Rect::from_min_size(pos2(r[0], r[1]), vec2(r[2], r[3])), size, false);
        (s.anchor, s.at)
    }
    #[test]
    fn a_block_holds_on_to_the_nearest_corner_or_middle() {
        let size = Size::new(1920, 1080);
        assert_eq!(near([40.0, 30.0, 200.0, 50.0], &size), ("top left".into(), [40.0, 30.0]));
        assert_eq!(near([1680.0, 1000.0, 200.0, 50.0], &size), ("bottom right".into(), [-40.0, -30.0]));
        assert_eq!(near([870.0, 500.0, 200.0, 50.0], &size), ("center".into(), [10.0, -15.0]));
        assert_eq!(near([860.0, 20.0, 200.0, 50.0], &size), ("top".into(), [0.0, 20.0]));
        assert_eq!(near([0.0, 0.0, 1920.0, 1080.0], &size), ("center".into(), [0.0, 0.0]));
        assert_eq!(near([40.0, 510.0, 200.0, 60.0], &size), ("left".into(), [40.0, 0.0]));
        let other = Size { rtl: true, text: 200.0, ..size };
        assert_eq!(near([40.0, 30.0, 200.0, 50.0], &other), ("top right".into(), [-20.0, 15.0]));
    }
    #[test]
    fn only_what_stands_in_a_row_and_is_not_cut_off_can_leave() {
        let block =
            |name: &str, kind: &str, more: &str| format!("[[block]]\nname = \"{name}\"\nkind = \"{kind}\"\n{more}\n");
        let all = [
            ("a", "column", ""),
            ("a/one", "space", ""),
            ("a/two", "space", "anchor = \"top\""),
            ("a/all", "stack", ""),
            ("a/all/one", "space", ""),
            ("a/all/row", "row", ""),
            ("a/all/row/one", "space", ""),
            ("a/more", "scroll", ""),
            ("a/more/row", "row", ""),
            ("a/more/row/one", "space", ""),
            ("a/cut", "row", "clip = true"),
            ("a/cut/one", "space", ""),
        ];
        let text: String = all.iter().map(|b| block(b.0, b.1, b.2)).collect();
        let s = skald_screen::read("screens/a.toml", &text).unwrap();
        let can: Vec<&str> = (0..all.len()).filter(|i| may(&s, *i)).map(|i| all[i].0).collect();
        assert_eq!(can, ["a/one", "a/all", "a/all/row/one", "a/more", "a/cut"]);
    }
}
