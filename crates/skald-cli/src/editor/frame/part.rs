use skald_editor::shell::bar::{BUTTON, Bar, LOW};

#[derive(Clone, PartialEq, Debug)]
pub struct Shape {
    pub high: i32,
    pub button: i32,
    pub free: Vec<[i32; 2]>,
    pub still: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Inside,
    Bar,
    Large,
    Top,
    TopLeft,
    TopRight,
}
fn px(v: f32, k: f32) -> i32 {
    (v * k).round() as i32
}
impl Shape {
    pub fn first(k: f32) -> Self {
        Self { high: px(LOW, k), button: px(BUTTON, k), free: vec![[0, i32::MAX]], still: false }
    }
    pub fn of(bar: &Bar, k: f32, still: bool) -> Self {
        let free = bar.free.iter().map(|r| [px(r.min, k), px(r.max, k)]).collect();
        Self { high: px(bar.high, k), button: px(BUTTON, k), free, still }
    }
    pub fn part(&self, [x, y]: [i32; 2], wide: i32, edge: i32) -> Part {
        if self.still {
            return Part::Inside;
        }
        let from_right = wide - 1 - x;
        if y < edge {
            return match x {
                _ if x < edge => Part::TopLeft,
                _ if from_right < edge => Part::TopRight,
                _ => Part::Top,
            };
        }
        if y >= self.high {
            return Part::Inside;
        }
        match from_right / self.button.max(1) {
            1 => Part::Large,
            0 | 2 => Part::Inside,
            _ if self.free.iter().any(|[from, to]| (*from..*to).contains(&x)) => Part::Bar,
            _ => Part::Inside,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_editor::egui::Rangef;

    #[test]
    fn free_places_move_the_window_and_buttons_stay_buttons() {
        let bar = Bar { own: true, high: 38.0, free: vec![Rangef::new(100.0, 300.0)], ..Default::default() };
        for k in [1.0, 1.25, 1.5] {
            let (s, edge, wide) = (Shape::of(&bar, k, false), px(8.0, k), px(800.0, k));
            let at = |x: f32, y: f32| s.part([px(x, k), px(y, k)], wide, edge);
            assert_eq!([at(50.0, 20.0), at(200.0, 20.0), at(350.0, 20.0)], [Part::Inside, Part::Bar, Part::Inside]);
            assert_eq!([at(780.0, 20.0), at(731.0, 20.0), at(685.0, 20.0)], [Part::Inside, Part::Large, Part::Inside]);
            assert_eq!([at(2.0, 2.0), at(200.0, 2.0), at(798.0, 2.0)], [Part::TopLeft, Part::Top, Part::TopRight]);
            assert_eq!([at(200.0, 37.0), at(200.0, 39.0)], [Part::Bar, Part::Inside]);
        }
    }
    #[test]
    fn a_large_window_has_no_edge_and_a_caught_mouse_hits_only_the_game() {
        let mut s = Shape::first(1.0);
        assert_eq!([s.part([0, 0], 800, 0), s.part([731, 0], 800, 0)], [Part::Bar, Part::Large]);
        s.still = true;
        assert_eq!([s.part([0, 0], 800, 8), s.part([731, 10], 800, 8)], [Part::Inside; 2]);
    }
}
