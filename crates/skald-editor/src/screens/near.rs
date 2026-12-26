use super::shot::place;
use egui::{Rect, Vec2};
use skald_screen::Placed;

const ROOM: f32 = 40.0;
const LEAST: f32 = 0.45;
const MOST: f32 = 0.75;

#[derive(Default)]
pub struct Near {
    pub whole: bool,
    part: Option<Rect>,
}
impl Near {
    pub fn again(&mut self) {
        self.part = None;
    }
    pub fn frame(&mut self, whole: Rect, all: &[Placed], rests: bool) -> Rect {
        if self.whole {
            return whole;
        }
        if let Some(seen) = seen(whole, all).filter(|_| rests || self.part.is_none()) {
            let fits = self.part.is_some_and(|p| whole.contains_rect(p) && p.contains_rect(seen));
            if !fits {
                self.part = Some(part(whole, seen));
            }
        }
        self.part.unwrap_or(whole)
    }
}
fn seen(whole: Rect, all: &[Placed]) -> Option<Rect> {
    let one = |p: &Placed| {
        let r = place(p.rect.filter(|_| !p.hidden && !p.id.is_empty())?).intersect(whole);
        let r = p.clip.map_or(r, |c| r.intersect(place(c)));
        r.is_positive().then_some(r)
    };
    all.iter().filter_map(one).reduce(Rect::union)
}
fn part(whole: Rect, seen: Rect) -> Rect {
    let size = (seen.size() + Vec2::splat(ROOM * 2.0)).max(whole.size() * LEAST);
    if size.x > whole.width() * MOST || size.y > whole.height() * MOST {
        return whole;
    }
    let most = whole.max - size;
    let at = (seen.center() - size / 2.0).clamp(whole.min, most);
    Rect::from_min_size(at, size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};

    const WHOLE: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1920.0, 1080.0) };

    fn block(rect: [f64; 4]) -> Placed {
        Placed { id: "a".into(), rect: Some(rect), ..Default::default() }
    }
    #[test]
    fn a_small_menu_is_seen_from_near_and_a_display_on_all_sides_whole() {
        let menu = [block([760.0, 440.0, 400.0, 200.0])];
        let r = Near::default().frame(WHOLE, &menu, true);
        assert_eq!((r.center(), r.size()), (pos2(960.0, 540.0), vec2(864.0, 486.0)));
        let corner = [block([20.0, 980.0, 300.0, 80.0])];
        let r = Near::default().frame(WHOLE, &corner, true);
        assert_eq!(r.left_bottom(), WHOLE.left_bottom());
        let wide = [block([20.0, 980.0, 1880.0, 80.0])];
        assert_eq!(Near::default().frame(WHOLE, &wide, true), WHOLE);
        assert_eq!(Near::default().frame(WHOLE, &[], true), WHOLE);
    }
    #[test]
    fn the_picture_rests_until_something_leaves_it() {
        let mut n = Near::default();
        let first = n.frame(WHOLE, &[block([760.0, 440.0, 400.0, 200.0])], true);
        assert_eq!(n.frame(WHOLE, &[block([760.0, 400.0, 400.0, 280.0])], true), first);
        let grown = [block([660.0, 200.0, 600.0, 640.0])];
        assert_eq!(n.frame(WHOLE, &grown, false), first);
        let new = n.frame(WHOLE, &grown, true);
        assert!(new != first && new.contains_rect(place([660.0, 200.0, 600.0, 640.0])));
        n.whole = true;
        assert_eq!(n.frame(WHOLE, &grown, true), WHOLE);
        n.again();
        n.whole = false;
        assert_eq!(n.frame(WHOLE, &grown, true), new);
    }
    #[test]
    fn what_a_list_hides_does_not_count() {
        let long = Placed { clip: Some([760.0, 440.0, 400.0, 200.0]), ..block([760.0, 440.0, 400.0, 3000.0]) };
        assert_eq!(Near::default().frame(WHOLE, &[long], true).height(), 486.0);
        let away = Placed { hidden: true, ..block([0.0, 0.0, 1920.0, 1080.0]) };
        assert_eq!(seen(WHOLE, &[away]), None);
    }
}
