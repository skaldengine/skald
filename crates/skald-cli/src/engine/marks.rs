//! Ansicht 8: Skelette, stehende Füße und Wege aller Figuren über dem fertigen Bild.
use glam::{Mat4, Vec3};
use skald_core::{
    text::Kit,
    ui::{Text, Ui},
    world::{CHAR, World},
};
use skald_render::View;
use std::sync::Arc;

pub const VIEW: u32 = 8;

pub fn draw(w: &World, v: &mut View, size: [u32; 2]) {
    let mut ui = Ui::new(Arc::new(Kit::bare(w.ui.font.clone())));
    ui.begin(size);
    let see = Mat4::look_at_rh(v.cam.pos, v.cam.target, Vec3::Y);
    let k = 540.0 / (v.cam.fov.to_radians() * 0.5).tan();
    let mid = ui.width * 0.5;
    let on = |p: Vec3| [mid + p.x * k / -p.z, 540.0 - p.y * k / -p.z];
    let mut marks = vec![];
    for e in w.entities.of(CHAR) {
        let Some(c) = &e.char else { continue };
        marks.clear();
        let text = c.anim.marks(e.pos, &mut marks);
        for m in &marks {
            let (a, b) = (see.transform_point3(m.a), see.transform_point3(m.b));
            if a.z < -0.1 && b.z < -0.1 {
                ui.line(on(a), on(b), m.wide, m.color);
            }
        }
        let head = see.transform_point3(e.pos + Vec3::Y * 2.05 * e.scale.y);
        if !text.is_empty() && head.z < -0.1 {
            let [x, y] = on(head);
            ui.text(x, y, &text, Text { size: 17.0, align: 0.5, shadow: 1.0, ..Text::default() });
        }
    }
    v.ui.append(&mut ui.items);
}
