//! Welche Griffe die Dinge einer 2D-Szene haben, und Linien, die zeigen, was sie bedeuten.
use super::{
    Grip,
    write::{Axes, Sets, Side},
};
use crate::{inside::View, pose};
use glam::{EulerRot, Vec2};
use skald_core::scene::flat2d::{BodyDesc, BodyKind, BodyShape};
use skald_edit::{Item, Kind, Project, ThingKind, Value};

#[derive(Default)]
pub struct Found {
    pub grips: Vec<Grip>,
    pub lines: Vec<Vec<Vec2>>,
}
/// Die Zahlen, die in 2D zählen, und die dritte, wenn sie dasteht
fn pair(v: Option<Value>) -> Option<(Vec2, Option<f64>)> {
    let v = v?;
    let n = |i: usize| v.get(i).and_then(Value::as_f64);
    Some((Vec2::new(n(0)? as f32, n(1)? as f32), n(2)))
}
fn four(v: Option<Value>) -> Option<[f32; 4]> {
    let v = v?;
    let n = |i: usize| v.get(i).and_then(Value::as_f64).map(|v| v as f32);
    Some([n(0)?, n(1)?, n(2)?, n(3)?])
}
impl Found {
    pub fn add(&mut self, w: &View, p: &Project, i: Item) {
        // Die Zeilen eines [[place]] teilen sich, was hier zu ziehen wäre
        let Some(info) = p.info(i.thing).filter(|_| i.row.is_none()) else { return };
        match (info.kind, info.key.as_str()) {
            (Kind::Thing(ThingKind::Light), _) => {
                if let Some((at, _)) = pair(p.get(i, "pos")) {
                    self.lamp(p, i, "", Axes { at, ..Default::default() });
                }
            }
            (Kind::Thing(ThingKind::Entity), _) => {
                let Some(o) = pose::get(p, i) else { return };
                let turn = o.rot.to_euler(EulerRot::YXZ).2;
                let axes = Axes { at: o.pos.truncate(), turn, scale: o.scale.truncate() };
                if p.get(i, "body").is_some() {
                    self.body(p, i, axes);
                }
                if p.get(i, "light").is_some() {
                    let own = pair(p.get(i, "light.pos"));
                    let (at, high) = own.unwrap_or_default();
                    let mid = axes.out(at);
                    self.put(i, "Lamp", "light.pos".into(), mid, Sets::Spot { axes, high });
                    self.lamp(p, i, "light.", Axes { at: mid, ..axes });
                }
            }
            (_, "pool") => self.area(p, i, "area"),
            (_, "canvas") => {
                self.area(p, i, "bounds");
                self.spot(i, "Middle of the picture", "at", pair(p.get(i, "at")).unwrap_or_default());
            }
            (_, "map") => self.spot(i, "Corner of the map", "pos", pair(p.get(i, "pos")).unwrap_or_default()),
            (_, "link") => self.link(w, p, i),
            _ => {}
        }
    }
    fn put(&mut self, item: Item, name: &'static str, path: String, at: Vec2, sets: Sets) {
        self.grips.push(Grip { item, name, path, at, sets });
    }
    /// Ein Punkt der Welt
    fn spot(&mut self, i: Item, name: &'static str, path: &str, (at, high): (Vec2, Option<f64>)) {
        self.put(i, name, path.into(), at, Sets::Spot { axes: Axes::default(), high });
    }
    /// `by`: `light.` an einem Ding, leer bei `[[light]]`
    fn lamp(&mut self, p: &Project, i: Item, by: &str, a: Axes) {
        let get = |k: &str| p.value(i, &format!("{by}{k}"));
        let range = get("range").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let path = |k: &str| format!("{by}{k}");
        self.put(i, "Range", path("range"), a.at + Vec2::X * range, Sets::Reach { from: a.at });
        if get("kind").is_none_or(|k| k != "spot") {
            return;
        }
        if let Some((to, high)) = pair(p.get(i, &path("target"))) {
            self.lines.push(vec![a.at, to]);
            self.put(i, "Shines at", path("target"), to, Sets::Spot { axes: Axes::default(), high });
            return;
        }
        let (dir, _) = pair(p.get(i, &path("dir"))).unwrap_or((Vec2::NEG_Y, None));
        let to = a.at + Vec2::from_angle(a.turn).rotate(dir.normalize_or(Vec2::NEG_Y)) * (range * 0.6).max(0.5);
        self.lines.push(vec![a.at, to]);
        self.put(i, "Shines towards", path("dir"), to, Sets::Way { from: a.at, turn: a.turn });
    }
    fn body(&mut self, p: &Project, i: Item, axes: Axes) {
        let read = |v: Value| serde_json::from_value::<BodyDesc>(v).ok();
        let Some(d) = p.get(i, "body").and_then(read) else { return };
        // Nur Loses dreht sich mit, siehe `box2` im Kern
        let axes = Axes { turn: if d.kind == BodyKind::Loose { axes.turn } else { 0.0 }, ..axes };
        let axes = Axes { scale: axes.scale.abs(), ..axes };
        let (mid, half) = (d.mid(Vec2::ONE), d.half(Vec2::ONE));
        let sides: &[(&str, Vec2)] = match d.shape {
            BodyShape::Circle => &[("Size of the body", Vec2::X)],
            BodyShape::Box => &[
                ("Right side of the body", Vec2::X),
                ("Left side of the body", Vec2::NEG_X),
                ("Top of the body", Vec2::Y),
                ("Bottom of the body", Vec2::NEG_Y),
            ],
        };
        for &(name, side) in sides {
            let sets = Sets::Body {
                axes,
                lo: mid - half,
                hi: mid + half,
                side,
                round: d.shape == BodyShape::Circle,
                free: d.offset.is_some(),
            };
            self.put(i, name, "body".into(), axes.out(mid + side * half), sets);
        }
    }
    /// Links, unten, rechts, oben: vier Seiten und vier Ecken
    fn area(&mut self, p: &Project, i: Item, path: &str) {
        let Some(area) = four(p.get(i, path)) else { return };
        let [l, b, r, t] = area;
        let ring = [[l, b], [r, b], [r, t], [l, t], [l, b]];
        self.lines.push(ring.map(Vec2::from).to_vec());
        let all: [(&str, Side, Side); 8] = [
            ("Left edge", Side::Low, Side::None),
            ("Right edge", Side::High, Side::None),
            ("Lower edge", Side::None, Side::Low),
            ("Upper edge", Side::None, Side::High),
            ("Lower left corner", Side::Low, Side::Low),
            ("Lower right corner", Side::High, Side::Low),
            ("Upper right corner", Side::High, Side::High),
            ("Upper left corner", Side::Low, Side::High),
        ];
        for (name, x, y) in all {
            let at = Vec2::new(x.of(l, r), y.of(b, t));
            self.put(i, name, path.into(), at, Sets::Area { area, x, y });
        }
    }
    fn link(&mut self, w: &View, p: &Project, i: Item) {
        let word = |k: &str| p.get(i, k).and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
        let end = |of: &str| {
            let m = w.axes(of).filter(|_| !of.is_empty())?;
            let (_, q, at) = m.to_scale_rotation_translation();
            Some(Axes { at: at.truncate(), turn: q.to_euler(EulerRot::YXZ).2, scale: Vec2::ONE })
        };
        let mut ends = vec![];
        for (of, path, name) in [("a", "at_a", "Where it holds the first"), ("b", "at_b", "Where it holds the second")]
        {
            if let Some(axes) = end(&word(of)) {
                let (at, high) = pair(p.get(i, path)).unwrap_or_default();
                ends.push(axes.out(at));
                self.put(i, name, path.into(), axes.out(at), Sets::Spot { axes, high });
            }
        }
        if word("b").is_empty()
            && let Some(at) = pair(p.get(i, "at"))
        {
            ends.push(at.0);
            self.spot(i, "Where it hangs", "at", at);
        }
        if ends.len() > 1 {
            self.lines.push(ends);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::json;
    #[test]
    fn two_numbers_count_and_the_third_stays() {
        assert_eq!(pair(Some(json!([1, 2.5]))), Some((Vec2::new(1.0, 2.5), None)));
        assert_eq!(pair(Some(json!([1, 2.5, 3]))), Some((Vec2::new(1.0, 2.5), Some(3.0))));
        assert_eq!((pair(Some(json!("solid"))), pair(None)), (None, None));
        assert_eq!(four(Some(json!([0, 1, 2]))), None);
    }
}
