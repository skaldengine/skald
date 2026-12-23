//! Aussehen des Editors: Farben, Schriften, Abstände und die kleinen Bausteine, aus denen alle Bereiche bestehen.
mod colors;
mod fonts;
pub mod icons;
pub mod widgets;

pub use colors::*;
pub use fonts::{icon, small, solid, strong};

use egui::{CornerRadius, Margin, Shadow, Stroke, Style, TextStyle, Visuals, style::WidgetVisuals, vec2};

/// Höhe einer Zeile in Listen, Bäumen und im Inspektor
pub const ROW: f32 = 22.0;

/// Einmal je Fenster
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
    p.menu_margin = Margin::same(5);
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

fn visuals() -> Visuals {
    let mut v = Visuals::dark();
    let r = CornerRadius::same(4);
    let look = |fill, line, text| WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: Stroke::new(1.0, line),
        fg_stroke: Stroke::new(1.2, text),
        corner_radius: r,
        expansion: 0.0,
    };
    v.widgets.noninteractive = look(PANEL, LINE, TEXT);
    v.widgets.inactive = look(RAISED, LINE, TEXT);
    v.widgets.hovered = look(HOVER, EDGE, BRIGHT);
    v.widgets.active = look(PRESSED, ACCENT_DIM, BRIGHT);
    v.widgets.open = look(HOVER, EDGE, BRIGHT);
    v.override_text_color = None;
    v.weak_text_color = Some(WEAK);
    v.selection.bg_fill = SELECT;
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = LINK;
    v.faint_bg_color = STRIPE;
    v.extreme_bg_color = WELL;
    v.text_edit_bg_color = Some(WELL);
    v.warn_fg_color = WARN;
    v.error_fg_color = BAD;
    v.panel_fill = PANEL;
    v.window_fill = POPUP;
    v.window_stroke = Stroke::new(1.0, EDGE);
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(6);
    v.window_shadow = Shadow { offset: [0, 14], blur: 36, spread: 0, color: shade(130) };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: shade(110) };
    v.indent_has_left_vline = false;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.45 };
    v.disabled_alpha = 0.4;
    v
}
