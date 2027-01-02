mod colors;
mod fonts;
pub mod icons;
pub mod logo;
pub mod widgets;

pub use colors::*;
pub use fonts::{body, bold, icon, small, solid, strong};

use egui::{
    Color32, CornerRadius, Margin, Painter, Rect, Shadow, Stroke, Style, TextStyle, Visuals, style::WidgetVisuals, vec2,
};

pub const ROW: f32 = 26.0;
pub const ROUND: f32 = 7.0;

pub fn apply(ctx: &egui::Context) {
    fonts::install(ctx);
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_style_of(egui::Theme::Dark, style());
}

fn style() -> Style {
    let mut s = Style { visuals: visuals(), animation_time: 0.09, ..Default::default() };
    s.text_styles = [
        (TextStyle::Small, fonts::body(11.0)),
        (TextStyle::Body, fonts::body(13.0)),
        (TextStyle::Button, fonts::body(13.0)),
        (TextStyle::Heading, fonts::bold(15.0)),
        (TextStyle::Monospace, egui::FontId::monospace(12.0)),
    ]
    .into();
    s.drag_value_text_style = TextStyle::Body;
    let p = &mut s.spacing;
    p.item_spacing = vec2(6.0, 4.0);
    p.button_padding = vec2(8.0, 3.0);
    p.window_margin = Margin::same(12);
    p.menu_margin = Margin::same(6);
    p.menu_spacing = 2.0;
    p.indent = 14.0;
    p.interact_size = vec2(28.0, ROW);
    p.icon_width = 15.0;
    p.icon_width_inner = 9.0;
    p.combo_width = 60.0;
    p.combo_height = 320.0;
    p.tooltip_width = 340.0;
    p.slider_rail_height = 4.0;
    p.scroll.floating = true;
    p.scroll.bar_width = 8.0;
    p.scroll.floating_width = 3.0;
    p.scroll.floating_allocated_width = 5.0;
    p.scroll.foreground_color = false;
    let i = &mut s.interaction;
    i.tooltip_delay = 0.45;
    i.selectable_labels = false;
    i.resize_grab_radius_side = 4.0;
    s
}

pub fn back(p: &Painter, r: Rect, fill: Color32) {
    p.rect_filled(r.shrink2(vec2(5.0, 0.0)), ROUND, fill);
}

pub fn glass() -> Color32 {
    panel().gamma_multiply(0.9)
}

fn visuals() -> Visuals {
    let mut v = Visuals::dark();
    let look = |fill, line, text| WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: Stroke::new(1.0, line),
        fg_stroke: Stroke::new(1.2, text),
        corner_radius: CornerRadius::same(ROUND as u8),
        expansion: 0.0,
    };
    v.widgets.noninteractive = look(panel(), line(), text());
    v.widgets.inactive = look(field(), Color32::TRANSPARENT, text());
    v.widgets.hovered = look(hover(), Color32::TRANSPARENT, bright());
    v.widgets.active = look(pressed(), Color32::TRANSPARENT, bright());
    v.widgets.open = look(hover(), Color32::TRANSPARENT, bright());
    v.override_text_color = None;
    v.weak_text_color = Some(weak());
    v.selection.bg_fill = select();
    v.selection.stroke = Stroke::new(1.0, accent());
    v.hyperlink_color = link();
    v.faint_bg_color = stripe();
    v.extreme_bg_color = well();
    v.text_edit_bg_color = Some(field());
    v.warn_fg_color = warn();
    v.error_fg_color = bad();
    v.panel_fill = panel();
    v.window_fill = popup();
    v.window_stroke = Stroke::new(1.0, rim());
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(12);
    v.window_shadow = Shadow { offset: [0, 16], blur: 44, spread: 0, color: shade(130) };
    v.popup_shadow = Shadow { offset: [0, 10], blur: 28, spread: 0, color: shade(110) };
    v.indent_has_left_vline = false;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.disabled_alpha = 0.4;
    v
}
