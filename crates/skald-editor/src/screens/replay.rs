use glam::Vec2;
use serde_json::Value;
use skald_core::{
    text::{Color, Flow},
    ui::Ui,
};

const WHITE: Color = [1.0; 4];
const BLANK: Color = [0.5, 0.5, 0.55, 0.35];

struct Words<'a>(&'a [Value]);
impl Words<'_> {
    fn get(&self, i: usize) -> &Value {
        self.0.get(i).unwrap_or(&Value::Null)
    }
    fn n(&self, i: usize) -> f32 {
        self.get(i).as_f64().unwrap_or(0.0) as f32
    }
    fn rect(&self, i: usize) -> [f32; 4] {
        std::array::from_fn(|k| self.n(i + k))
    }
    fn text(&self, i: usize) -> &str {
        self.get(i).as_str().unwrap_or_default()
    }
    fn ink(&self, i: usize) -> Option<Color> {
        ink(self.get(i))
    }
}
pub fn ink(v: &Value) -> Option<Color> {
    let n = |i: usize| v.get(i)?.as_f64().map(|v| v as f32);
    Some([n(0)?, n(1)?, n(2)?, n(3).unwrap_or(1.0)])
}
fn number(v: &Value, key: &str) -> Option<f32> {
    v.get(key)?.as_f64().map(|v| v as f32)
}
fn four(v: Option<&Value>) -> Option<[f32; 4]> {
    let v = v?;
    let one = v.as_f64().map(|n| [n as f32; 4]);
    one.or_else(|| Some([0, 1, 2, 3].map(|i| v.get(i).and_then(Value::as_f64).unwrap_or(0.0) as f32)))
}

pub fn play(ui: &mut Ui, drawn: &[Value]) {
    for line in drawn.iter().filter_map(Value::as_array) {
        let Some((name, rest)) = line.split_first() else { continue };
        one(ui, name.as_str().unwrap_or_default(), &Words(rest));
    }
}
fn one(ui: &mut Ui, name: &str, a: &Words) {
    let k = ui.k;
    match name {
        "label" => label(ui, a),
        "icon" => {
            let color = a.ink(4).unwrap_or(WHITE);
            if !ui.icon(a.text(0), a.n(1), a.n(2), a.n(3), color, a.n(5)) {
                blank(ui, [a.n(1), a.n(2), a.n(3), a.n(3)]);
            }
        }
        "image" => {
            let Some(sheet) = ui.kit.pictures.get(a.text(0)).cloned() else { return blank(ui, a.rect(1)) };
            let o = a.get(5);
            let color = o.get("color").and_then(ink).unwrap_or(WHITE);
            let uv = four(o.get("uv")).unwrap_or([0.0, 0.0, 1.0, 1.0]);
            let slice = four(o.get("slice")).unwrap_or_default();
            ui.image(&sheet, a.rect(1), uv, color, number(o, "radius").unwrap_or(0.0), slice);
        }
        "box" => {
            let o = a.get(4);
            let of = |key: &str| number(o, key).unwrap_or(0.0);
            let color = |key: &str| o.get(key).and_then(ink).unwrap_or_default();
            ui.framed(a.rect(0), color("fill"), of("radius"), of("edge"), color("line")).soft = of("soft") * k;
        }
        "rect" => {
            let [x, y, w, h] = a.rect(0);
            ui.rect(x, y, w, h, a.ink(4).unwrap_or(WHITE), a.n(5), a.n(6));
        }
        "gradient" => {
            let [x, y, w, h] = a.rect(0);
            let from = a.ink(4).unwrap_or(WHITE);
            ui.gradient(x, y, w, h, from, a.ink(5).unwrap_or(from), a.get(6).as_bool().unwrap_or(true));
        }
        "line" => {
            let ([x, y, tx, ty], from) = (a.rect(0), a.ink(5).unwrap_or(WHITE));
            ui.stroke([x, y], [tx, ty], a.n(4), from, a.ink(6).unwrap_or(from), a.n(7));
        }
        "push" => {
            let o = a.get(0);
            let of = |key: &str, usual: f32| number(o, key).unwrap_or(usual);
            let pivot = o.get("pivot").map_or(Vec2::ZERO, |p| {
                let n = |i: usize| p.get(i).and_then(Value::as_f64).unwrap_or(0.0) as f32;
                Vec2::new(n(0), n(1))
            });
            let by = Vec2::new(of("x", 0.0), of("y", 0.0));
            ui.push(by, pivot, Vec2::splat(of("scale", 1.0)), of("turn", 0.0), of("alpha", 1.0));
        }
        "clip" => {
            let [x, y, w, h] = a.rect(0);
            ui.clip(x, y, w, h);
        }
        "pop" if ui.depth() > 0 => ui.pop(),
        _ => {}
    }
}
fn blank(ui: &mut Ui, r: [f32; 4]) {
    ui.framed(r, [0.0, 0.0, 0.0, 0.25], 4.0, 1.5, BLANK);
    ui.line([r[0], r[1]], [r[0] + r[2], r[1] + r[3]], 1.5, BLANK);
}
fn label(ui: &mut Ui, a: &Words) {
    let o = a.get(3);
    let name = o.get("style").and_then(Value::as_str).unwrap_or_default();
    let Ok(mut s) = ui.kit.style(name).or_else(|_| ui.kit.style("")) else { return };
    let put = |to: &mut f32, key: &str| *to = number(o, key).unwrap_or(*to);
    put(&mut s.size, "size");
    put(&mut s.spacing, "spacing");
    put(&mut s.line, "line");
    put(&mut s.shadow, "shadow");
    put(&mut s.bold, "bold");
    s.color = o.get("color").and_then(ink).unwrap_or(s.color);
    s.font = o.get("font").and_then(Value::as_str).map_or(s.font, String::from);
    let yes = |key: &str| o.get(key).and_then(Value::as_bool).unwrap_or(false);
    let flow = Flow {
        max: number(o, "max").unwrap_or(f32::INFINITY),
        align: number(o, "align").unwrap_or(0.0),
        even: yes("even"),
        mirror: yes("mirror"),
    };
    let l = ui.kit.clone().layout(a.text(2), &s, flow);
    let from = number(o, "first").map_or(0, |n| (n as u16).max(1) - 1);
    let rows = from..from.saturating_add(number(o, "rows").map_or(u16::MAX, |n| n as u16));
    let shown = number(o, "shown").unwrap_or(f32::MAX);
    let y = a.n(1) - l.h * number(o, "valign").unwrap_or(0.0);
    ui.rich_rows(a.n(0), y, &l, number(o, "alpha").unwrap_or(1.0), shown, rows);
}
