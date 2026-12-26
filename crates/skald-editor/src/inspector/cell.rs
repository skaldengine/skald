use super::{hints::Hint, schema::Field};
use crate::theme::ROW;
use egui::{Align, Layout, Pos2, Rangef, Rect, Ui, UiBuilder, pos2, vec2};
use skald_edit::Value;

const LEFT: f32 = 0.38;
const BACK: f32 = 26.0;
const INSET: f32 = 10.0;
pub const NARROW: f32 = 330.0;

pub struct Slots {
    pub name: f32,
    pub note: Rect,
    pub back: Rect,
    value: Rect,
}
impl Slots {
    pub fn new(wide: f32, note: f32, below: bool) -> Self {
        let free = wide - BACK - note;
        let left = left(wide);
        let at = |x: f32, y: f32, w: f32| Rect::from_min_size(pos2(x, y), vec2(w.max(10.0), ROW));
        let (name, value) =
            if below { (free, at(INSET, ROW, wide - INSET - 4.0)) } else { (left, at(left + 4.0, 0.0, free - left)) };
        Self { name: name.max(40.0), value, note: at(free + 6.0, 0.0, note - 2.0), back: at(wide - 20.0, 0.0, 20.0) }
    }
    pub fn at(slot: Rect, row: Pos2) -> Rect {
        slot.translate(row.to_vec2())
    }
    pub fn show<R>(&self, ui: &mut Ui, row: Pos2, body: impl FnOnce(&mut Ui) -> R) -> R {
        let place = Self::at(self.value, row);
        let layout = Layout::top_down(Align::Min);
        let mut inner = ui.new_child(UiBuilder::new().max_rect(place).layout(layout));
        let own = Rect::from_x_y_ranges(place.x_range().expand(2.0), Rangef::EVERYTHING);
        inner.set_clip_rect(ui.clip_rect().intersect(own));
        inner.set_width(place.width());
        let out = body(&mut inner);
        let high = inner.min_rect().height().max(ROW);
        ui.advance_cursor_after_rect(Rect::from_min_size(place.min, vec2(place.width(), high)));
        out
    }
}
pub fn left(wide: f32) -> f32 {
    (wide * LEFT).clamp(76.0, 190.0)
}
pub fn below(wide: f32, f: &Field, value: &Value) -> bool {
    wide < NARROW && many(f.hint, if value.is_null() { &f.default } else { value })
}
pub fn many(hint: Hint, value: &Value) -> bool {
    let Some(all) = value.as_array() else { return false };
    match hint {
        Hint::Maybe(inner, _) | Hint::Whole(inner, _) => many(*inner, value),
        Hint::Points(_) | Hint::Curve(..) | Hint::Ramp => !all.is_empty(),
        Hint::Grid(k) => k > 2,
        Hint::Auto | Hint::Rare | Hint::Free | Hint::Either(_) => numbers(all),
        Hint::Step(..) | Hint::Range(..) | Hint::Log(..) | Hint::Point => numbers(all),
        _ => false,
    }
}

fn numbers(all: &[Value]) -> bool {
    (3..=4).contains(&all.len()) && all.iter().all(Value::is_number)
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::json;

    #[test]
    fn three_numbers_go_under_their_name_when_there_is_no_room_beside_it() {
        let step = Hint::Step(0.01, " m");
        assert!(many(step, &json!([1, 2, 3])));
        assert!(!many(step, &json!([1, 2])) && !many(step, &json!(1)) && !many(Hint::Color, &json!([1, 1, 1])));
        assert!(!many(Hint::Channels, &json!([1, 2, 3])));
        assert!(many(Hint::Ramp, &json!([[0, 1, 1, 1, 1]])) && !many(Hint::Ramp, &json!([])));
    }
    #[test]
    fn nothing_of_a_row_sticks_out() {
        for wide in [120.0, 260.0, 300.0, 360.0, 700.0] {
            for (note, below) in [(0.0, false), (52.0, false), (0.0, true)] {
                let s = Slots::new(wide, note, below);
                assert!(s.name <= wide && s.value.right() <= wide && s.back.right() <= wide, "{wide} {note} {below}");
                assert!(below || s.value.left() >= s.name && s.value.right() <= s.back.left(), "{wide} {note}");
            }
        }
    }
    #[test]
    fn something_too_wide_does_not_make_the_window_wider() {
        egui::__run_test_ui(|ui| {
            ui.set_max_width(300.0);
            let (slots, row) = (Slots::new(300.0, 0.0, false), ui.cursor().min);
            let before = ui.min_rect().right();
            slots.show(ui, row, |ui| ui.allocate_space(vec2(900.0, 40.0)));
            assert!(ui.min_rect().right() <= before.max(row.x + 300.0));
            assert!(ui.min_rect().height() >= 40.0);
        });
    }
}
