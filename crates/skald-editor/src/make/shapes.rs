use super::{add, new, run};
use crate::{action::Action, editor::Cx, edits::objects, pose::round, shell::menu, theme::icons, viewport};
use egui::Ui;
use glam::Vec3;
use skald_edit::{ThingKind, Value, shape_values};

pub const TOP: &str = "shapes";
pub const CHILD: &str = "shapes.child";
const TITLE: &str = "3D object";
const MENU: &str = "Create/3D object";
const LIFT: f32 = 0.01;

const fn shape(id: &'static str, title: &'static str, icon: &'static str, run: fn(&mut Cx)) -> Action {
    new(id, title, MENU, icon, run).when(|cx| !cx.ed.look.flat)
}
pub const ACTIONS: &[Action] = &[
    shape("make.cube", "Cube", icons::CUBE, |cx| ahead(cx, "cube")),
    shape("make.sphere", "Sphere", icons::SPHERE, |cx| ahead(cx, "sphere")),
    shape("make.cylinder", "Cylinder", icons::CYLINDER, |cx| ahead(cx, "cylinder")),
    shape("make.capsule", "Capsule", icons::PILL, |cx| ahead(cx, "capsule")),
    shape("make.plane", "Plane", icons::SQUARE, |cx| ahead(cx, "plane")),
    shape("make.ramp", "Ramp", icons::TRIANGLE, |cx| ahead(cx, "ramp")),
];

fn ahead(cx: &mut Cx, kind: &str) {
    run(cx, &format!("Create a {kind}"), |cx| {
        let (at, stands) = viewport::floor(cx);
        let lift = if stands && kind == "plane" { LIFT } else { 0.0 };
        cx.ed.docs.p.supply_shape(kind)?;
        let mut values = Value::from(shape_values(kind)?);
        values["pos"] = round(at + Vec3::Y * lift, 100.0);
        add(cx, ThingKind::Entity, kind, values)
    });
    cx.ed.library.again();
}
fn below(cx: &mut Cx, kind: &str) {
    let file = cx.ed.stage_file();
    let parent = cx.ed.select.primary();
    let made = cx.ed.edit(&format!("Create a {kind}"), |p| {
        p.supply_shape(kind)?;
        objects::add_free(p, &file, parent, kind, None, shape_values(kind)?.into())
    });
    if let Some(made) = made {
        cx.ed.library.again();
        cx.ed.select.only(made);
    }
}
pub fn list(ui: &mut Ui, cx: &mut Cx, child: bool) {
    ui.add_enabled_ui(!cx.ed.look.flat, |ui| {
        ui.menu_button(format!("{}   {TITLE}", icons::DOTS_THREE), |ui| {
            ui.set_min_width(160.0);
            for a in ACTIONS {
                match a.id.strip_prefix("make.").filter(|_| child) {
                    Some(kind) => {
                        if ui.button(format!("{}   {}", a.icon, a.title)).clicked() {
                            below(cx, kind);
                            ui.close();
                        }
                    }
                    None => menu::item(ui, cx, a),
                }
            }
        });
    });
}
