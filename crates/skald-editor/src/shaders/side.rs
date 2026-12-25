//! Neben dem Text: ein Bild des Shaders, seine Werte und Knöpfe, um ihn zu benutzen. Werte gelten zum Ausprobieren, bis
//! man ihn benutzt, oder sie gehören gleich einem Material oder Schritt des Spiels.
use super::{
    assign::{self, It},
    defaults, nodes,
    role::{self, Model, Role, Shape, Table, roles},
    users::{self, User},
};
use crate::{
    asset::AssetKind,
    editor::Cx,
    inspector::{form::Change, shade},
    preview,
    theme::{self, icons, widgets},
};
use egui::{ComboBox, Rect, RichText, ScrollArea, Ui, UiBuilder, vec2};
use skald_edit::{Item, ThingId, Value};
use skald_render::{Given, OwnKind, OwnShader, Shelf};

#[derive(Default)]
pub struct Side {
    /// So sah er aus, als er zuletzt etwas taugte
    last: Option<OwnShader>,
    role: Option<Role>,
    shape: Shape,
    paused: bool,
    /// Dessen Werte stehen da, `None`: die zum Ausprobieren
    user: Option<ThingId>,
    users: (u64, String, Vec<User>),
    /// Das ausgewählte Ding zu diesem Stand des Textes
    chosen: (u64, Option<Item>, Option<Model>),
}
impl Side {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, s: &Shelf, (name, text, fixed): (&str, &str, bool)) {
        let all: Vec<&OwnShader> = s.shaders.iter().filter(|o| o.parts().0 == name).collect();
        let old = self.last.take().filter(|o| o.parts().0 == name);
        if old.is_none() {
            (self.role, self.user) = (None, None);
        }
        let now = all.iter().find(|a| old.as_ref().is_some_and(|o| o.name == a.name)).or(all.first());
        let Some(mut o) = now.map(|o| (*o).clone()).or(old) else {
            let broken = s.faults().any(|f| f.0.split(':').next() == Some(name));
            let (icon, title, more) = match () {
                _ if s.is_flat(name) => (icons::SQUARE, "It draws in 2D", "A 2D scene shows it as soon as it is saved"),
                _ if cx.ed.shaders.proof.busy() => (icons::HOURGLASS, "Reading it", "This takes a moment"),
                _ if broken => (icons::WARNING, "It does not work yet", "The red line in the text says why"),
                _ => (icons::PUZZLE_PIECE, "Only to include", "It has none of the functions the engine calls"),
            };
            return widgets::empty(ui, icon, title, more);
        };
        ui.spacing_mut().item_spacing.y = 3.0;
        if all.len() > 1 {
            let mut to = None;
            let shown = o.parts().1.unwrap_or("As it is");
            let list = ComboBox::from_id_salt("variant")
                .width(ui.available_width() - 8.0)
                .icon(widgets::caret)
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for a in &all {
                        if ui.selectable_label(a.name == o.name, a.parts().1.unwrap_or("As it is")).clicked() {
                            to = Some((*a).clone());
                        }
                    }
                });
            crate::named::Named::named(&list.response, egui::Role::ComboBox, "Variant");
            if let Some(a) = to {
                (o, self.user) = (a, None);
            }
        }
        self.shader(ui, cx, &o, (text, fixed));
        self.last = Some(o);
    }
    fn shader(&mut self, ui: &mut Ui, cx: &mut Cx, o: &OwnShader, (text, fixed): (&str, bool)) {
        let now = cx.ed.docs.p.revision();
        if self.users.0 != now || self.users.1 != o.name {
            self.users = (now, o.name.clone(), users::of(cx, &o.name));
        }
        let user = self.users.2.iter().find(|u| Some(u.id) == self.user).cloned();
        if user.is_none() {
            self.user = None;
        }
        let user = self.whose(ui, cx, user);
        let values: Table = match &user {
            Some(u) => cx.ed.docs.p.get(u.id, "values").and_then(|v| v.as_object().cloned()).unwrap_or_default(),
            None => {
                let tried = cx.ed.shaders.tried.get(&o.name).cloned();
                tried.unwrap_or_else(|| role::values(&o.name, text))
            }
        };
        let all = roles(o.does);
        let own = user.as_ref().map(|u| u.role).or(self.role).filter(|r| all.contains(r));
        let part = own.or(all.first().copied()).unwrap_or(Role::Cell);
        if user.is_none() && all.len() > 1 {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for r in &all {
                    let (icon, title) = r.title();
                    if widgets::tool(ui, true, *r == part, theme::icon(icon), title, 28.0).clicked() {
                        self.role = Some(*r);
                    }
                }
            });
        }
        // Breit: Bild daneben, sonst darüber
        let all = ui.available_rect_before_wrap();
        let wide = all.width() > all.height() * 1.4;
        let side = if wide { (all.width() * 0.45).min(all.height()) } else { all.width().min(all.height() * 0.5) };
        let side = side.clamp(80.0, 420.0);
        let pic = Rect::from_min_size(all.min, vec2(if wide { side } else { all.width() }, side));
        self.picture(ui, cx, (o, text), (part, user.as_ref(), &values), pic);
        let rest = if wide { all.with_min_x(pic.right() + 8.0) } else { all.with_min_y(pic.bottom() + 5.0) };
        ui.scope_builder(UiBuilder::new().max_rect(rest), |ui| {
            self.buttons(ui, cx, (o, text, fixed), (part, user.as_ref(), &values));
            self.values(ui, cx, o, user.as_ref(), values);
        });
    }
    /// Wessen Werte: zum Ausprobieren, oder die von jemandem im Spiel
    fn whose(&mut self, ui: &mut Ui, cx: &mut Cx, now: Option<User>) -> Option<User> {
        if self.users.2.is_empty() {
            return None;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            let mut to = now.clone();
            let shown = now.as_ref().map_or("Try it out", |u| u.title.as_str());
            let room = ui.available_width() - if now.is_some() { 36.0 } else { 8.0 };
            let b = ComboBox::from_id_salt("whose").width(room).icon(widgets::caret).selected_text(shown);
            let list = b.height(360.0).show_ui(ui, |ui| {
                if ui.selectable_label(now.is_none(), "Try it out").clicked() {
                    to = None;
                }
                for u in &self.users.2 {
                    if ui.selectable_label(Some(u.id) == self.user, u.title.as_str()).clicked() {
                        to = Some(u.clone());
                    }
                }
            });
            crate::named::Named::named(&list.response, egui::Role::ComboBox, "Used by");
            if let Some(u) = &now
                && widgets::mini(ui, icons::CROSSHAIR, "Show it").clicked()
            {
                match &u.material {
                    Some(m) => cx.ed.open_material(m),
                    None if u.role == Role::Particle => {
                        let file = cx.ed.docs.p.info(u.id).map(|i| i.file).unwrap_or_default();
                        cx.ed.open_effect(file.trim_start_matches("effects/").trim_end_matches(".toml"));
                    }
                    None => cx.ed.select.set([u.id.into()]),
                }
            }
            self.user = to.as_ref().map(|u| u.id);
            to
        })
        .inner
    }
    fn picture(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        (o, text): (&OwnShader, &str),
        (part, user, values): (Role, Option<&User>, &Table),
        pic: Rect,
    ) {
        let say = |ui: &mut Ui, title: &str, more: &str| {
            ui.scope_builder(UiBuilder::new().max_rect(pic), |ui| widgets::empty(ui, part.title().0, title, more));
        };
        if let Some(why) = part.unseen() {
            return say(ui, "No picture of this one", why);
        }
        // Die Engine zeichnet mit dem letzten guten Stand, und nur dessen Werte kennt sie
        let shelf = cx.live.as_ref().and_then(|l| l.r.as_ref()).map(|r| r.res.own.shelf.clone());
        let Some((_, known)) = shelf.as_ref().and_then(|s| s.find(&o.name)) else {
            let more = if cx.live.is_none() { "The game is still loading" } else { "It is being translated" };
            return say(ui, "In a moment", more);
        };
        let fits = |k: &String, v: &mut Value| {
            serde_json::from_value::<Given>(v.clone()).is_ok_and(|g| known.fits(k, &g).is_ok())
        };
        let mut values = values.clone();
        values.retain(fits);
        let mat = match user.and_then(|u| u.material.as_ref().and(cx.ed.docs.p.values(u.id)?.as_object())) {
            Some(t) => t.clone(),
            None => role::table(&o.name, text, o.does, |s| cx.ed.library.has(AssetKind::Texture, s)),
        };
        let mat = role::with(mat, &o.name, &values);
        if part == Role::Thing && self.shape == Shape::Chosen {
            self.choose(cx);
        }
        let Some((kind, t)) = role::stage(part, (&o.name, text), (&mat, &values), (self.shape, self.chosen.2.as_ref()))
        else {
            return;
        };
        let key = format!("{} {part:?} {:?}", o.name, self.shape);
        preview::trial(ui, cx, kind, t, (&key, self.paused), pic);
    }
    /// Das ausgewählte Ding, damit es als Bühne dient. Ist keines ausgewählt, bleibt das letzte
    fn choose(&mut self, cx: &mut Cx) {
        let (now, item) = (cx.ed.docs.p.revision(), cx.ed.select.primary());
        let Some(i) = item.filter(|_| (self.chosen.0, self.chosen.1) != (now, item)) else { return };
        let Some((name, worn)) = users::worn(cx, i) else { return };
        let worn = worn.into_iter().map(|(slot, m)| (slot, users::look(cx, &m))).collect();
        self.chosen = (now, item, Some(Model { name, worn }));
    }
    fn buttons(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        (o, text, fixed): (&OwnShader, &str, bool),
        (part, user, values): (Role, Option<&User>, &Table),
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if part == Role::Thing {
                for (s, icon, tip) in [
                    (Shape::Ball, icons::SPHERE, "On a ball"),
                    (Shape::Cube, icons::CUBE, "On a cube"),
                    (Shape::Ground, icons::SQUARE, "On the ground"),
                    (Shape::Chosen, icons::SELECTION, "On the thing you select in the scene"),
                ] {
                    if widgets::tool(ui, true, self.shape == s, theme::icon(icon), tip, 28.0).clicked() {
                        self.shape = s;
                    }
                }
            }
            let (icon, tip) = if self.paused { (icons::PLAY, "Let time pass") } else { (icons::PAUSE, "Stop time") };
            if part.unseen().is_none() && widgets::mini(ui, icon, tip).clicked() {
                self.paused = !self.paused;
            }
            if user.is_none() && cx.ed.shaders.tried.contains_key(&o.name) {
                let tip = "Back to the values that are in the file";
                if widgets::mini(ui, icons::ARROW_COUNTER_CLOCKWISE, tip).clicked() {
                    cx.ed.shaders.tried.remove(&o.name);
                }
                let tip = "Write these values into the shader as its defaults";
                if !fixed && widgets::mini(ui, icons::FLOPPY_DISK_BACK, tip).clicked() {
                    let name = o.parts().0;
                    if nodes::has(cx, name) {
                        nodes::defaults(cx, name, values);
                    } else {
                        let (new, file) = (defaults::write(text, &o.values, values), format!("shaders/{name}.slang"));
                        cx.ed.edit(&format!("New defaults in {file}"), |p| p.set_text(&file, &new));
                    }
                }
            }
            if user.is_none() {
                let it = It { shader: o, text, values };
                ui.menu_button(format!("{}  Use it", icons::PAINT_BUCKET), |ui| assign::menu(ui, cx, &it));
            }
            if cx.ed.shaders.proof.busy() {
                ui.add(egui::Spinner::new().size(14.0).color(theme::WEAK));
            }
        });
        ui.add_space(3.0);
    }
    fn values(&mut self, ui: &mut Ui, cx: &mut Cx, o: &OwnShader, user: Option<&User>, now: Table) {
        // Der Speicher eines Schritts findet sich nach seinem Namen, den stellt niemand ein
        let all: Vec<_> = o.values.iter().filter(|v| v.kind != OwnKind::Grid).map(|v| (v.clone(), v.given())).collect();
        if all.is_empty() {
            let t = "It has no values yet. Every line in `struct Values { … }` becomes one, `// 0 to 1` behind it \
                     gives it limits";
            ui.label(RichText::new(t).size(12.0).color(theme::FAINT));
            return;
        }
        let items: Vec<Item> = user.iter().map(|u| u.id.into()).collect();
        let new = ScrollArea::vertical().auto_shrink(false).id_salt(("values", &o.name)).show(ui, |ui| {
            let new = shade::rows(ui, cx, &items, &Value::Object(now), &all);
            ui.add_space(12.0);
            new
        });
        let Some(Change::All(Value::Object(new))) = new.inner else { return };
        let Some(u) = user else {
            cx.ed.shaders.tried.insert(o.name.clone(), new);
            return;
        };
        cx.ed.step(ui.ctx(), &format!("Values of {}", u.title), |p| match new.is_empty() {
            true => p.unset(u.id, "values"),
            false => p.set(u.id, "values", Value::Object(new)),
        });
    }
}
