//! Eine Fläche, auf der ein Bild liegt: verschieben, vergrößern und umrechnen zwischen Bild und Fenster.
use egui::{Pos2, Rect, Response, Ui, Vec2, pos2};

const ZOOM: [f32; 2] = [0.05, 64.0];

/// Vorgabe: Alles passt hinein, auch wenn der Bereich größer oder kleiner wird
#[derive(Clone, Copy, Default)]
pub struct View {
    zoom: f32,
    /// Was links oben in der Ecke liegt
    pan: Vec2,
}
/// Umrechnung für dieses Bild
#[derive(Clone, Copy)]
pub struct Screen {
    pub area: Rect,
    pub zoom: f32,
    pan: Vec2,
}
impl View {
    /// Ziehen verschiebt, das Mausrad vergrößert. `all`: was auf der Fläche liegt, `r`: die Fläche
    pub fn run(&mut self, ui: &Ui, r: &Response, all: Rect) -> Screen {
        let area = r.rect;
        let own = self.zoom > 0.0;
        let mut v = *self;
        if !own {
            let k = area.size() / all.size().max(Vec2::splat(1.0));
            v.zoom = (k.x.min(k.y) * 0.92).clamp(ZOOM[0], ZOOM[1]);
            v.pan = all.center().to_vec2() - area.size() / v.zoom / 2.0;
        }
        let mut moved = own;
        if r.dragged() {
            (v.pan, moved) = (v.pan - r.drag_delta() / v.zoom, true);
        }
        if let Some(m) = r.hover_pos() {
            let (wheel, pinch) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta()));
            let by = (wheel * 0.004).exp() * pinch;
            if by != 1.0 {
                let new = (v.zoom * by).clamp(ZOOM[0], ZOOM[1]);
                v.pan += (m - area.min) * (1.0 / v.zoom - 1.0 / new);
                (v.zoom, moved) = (new, true);
            }
        }
        if moved {
            *self = v;
        }
        Screen { area, zoom: v.zoom, pan: v.pan }
    }
}
impl Screen {
    pub fn at(&self, p: Pos2) -> Pos2 {
        self.area.min + (p.to_vec2() - self.pan) * self.zoom
    }
    pub fn back(&self, p: Pos2) -> Pos2 {
        pos2(0.0, 0.0) + (p - self.area.min) / self.zoom + self.pan
    }
    pub fn rect(&self, r: Rect) -> Rect {
        Rect::from_min_max(self.at(r.min), self.at(r.max))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::vec2;
    #[test]
    fn a_point_of_the_window_is_a_point_of_the_picture() {
        let area = Rect::from_min_size(pos2(10.0, 20.0), vec2(300.0, 200.0));
        let s = Screen { area, zoom: 4.0, pan: vec2(8.0, -3.0) };
        let p = pos2(12.0, 5.0);
        assert!((s.back(s.at(p)) - p).length() < 1e-4);
        assert_eq!(s.at(pos2(8.0, -3.0)), area.min);
        assert_eq!(s.rect(Rect::from_min_size(p, vec2(2.0, 1.0))).size(), vec2(8.0, 4.0));
    }
}
