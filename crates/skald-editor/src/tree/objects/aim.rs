use crate::{
    asset::Asset,
    drag::Load,
    editor::{Cx, Editor},
    edits::objects::{self, named},
    inspector::objects::dragged,
    toast::Tone,
};
use egui::{Context, DragAndDrop, Pos2, Rect};
use skald_edit::{Item, json};

const FOLDER: &str = "scripts/components/";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Aim {
    Child(Item),
    Before(Item),
    After(Item),
    End,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Held {
    Objects(Vec<Item>),
    Asset(Asset),
    Script(String),
}

pub fn held(ctx: &Context) -> Option<Held> {
    if let Some(items) = dragged(ctx) {
        return Some(Held::Objects(items));
    }
    if let Some(one) = DragAndDrop::payload::<Asset>(ctx) {
        return one.kind.stands().then(|| Held::Asset((*one).clone()));
    }
    match &*DragAndDrop::payload::<Load>(ctx)? {
        Load::Assets(all) => all.iter().find(|a| a.kind.stands()).cloned().map(Held::Asset),
        Load::Files(all) => {
            let name = all.iter().find_map(|f| f.strip_prefix(FOLDER)?.strip_suffix(".luau"));
            name.map(|n| Held::Script(n.into()))
        }
        Load::Component { name, .. } => Some(Held::Script(name.clone())),
        _ => None,
    }
}
pub fn pick(held: &Held, item: Item, is_root: bool, row: Rect, at: Pos2) -> Option<Aim> {
    let part = (at.y - row.top()) / row.height();
    match held {
        Held::Objects(all) if all.contains(&item) => None,
        Held::Objects(_) if !is_root && part < 0.25 => Some(Aim::Before(item)),
        Held::Objects(_) if !is_root && part > 0.75 => Some(Aim::After(item)),
        _ => Some(Aim::Child(item)),
    }
}
pub fn put(cx: &mut Cx, held: Held, aim: Aim, local: bool) {
    match held {
        Held::Objects(items) => shift(cx.ed, &items, aim, local),
        Held::Script(name) => {
            if let Aim::Child(item) = aim {
                cx.ed.act_on("component.add", &[item], json!({ "name": name }));
                cx.ed.select.only(item);
            }
        }
        Held::Asset(asset) => {
            let parent = if let Aim::Child(item) = aim { Some(item) } else { None };
            let pos = match parent {
                Some(_) => json!([0, 0, 0]),
                None => crate::pose::round(crate::viewport::ahead(cx), 100.0),
            };
            let file = cx.ed.stage_file();
            match objects::from_asset(&mut cx.ed.docs.p, &file, parent, &asset, pos) {
                Ok(item) => cx.ed.select.only(item),
                Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
            }
        }
    }
}
fn shift(ed: &mut Editor, items: &[Item], aim: Aim, local: bool) {
    let items = objects::tops(&ed.docs.p, items);
    let file = ed.stage_file();
    let moved = ed.edit("", |p| {
        let mut more = json!({ "keep": if local { "local" } else { "world" } });
        let near = match aim {
            Aim::Child(item) => Some(("to", item)),
            Aim::Before(item) => Some(("before", item)),
            Aim::After(item) => Some(("after", item)),
            Aim::End => None,
        };
        match near {
            Some(("to", item)) if p.object_at(item).is_some_and(|(all, i)| all.is_root(i)) => {
                more["root"] = true.into()
            }
            Some((key @ "to", item)) => more[key] = named(p, item)?.1.into(),
            Some((key, item)) => more[key] = objects::addressed(p, &[item])?.1.swap_remove(0).into(),
            None => more["root"] = true.into(),
        }
        let answer = objects::run(p, "object.move", &items, more)?;
        Ok(objects::found(p, &file, &answer))
    });
    if let Some(new) = moved.filter(|new| !new.is_empty()) {
        ed.select.set(new);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::ThingId;

    #[test]
    fn a_row_has_three_places_to_drop_on() {
        let row = Rect::from_min_size(Pos2::ZERO, egui::vec2(100.0, 20.0));
        let (one, two) = (Item::from(ThingId(1)), Item::from(ThingId(2)));
        let held = Held::Objects(vec![one]);
        let at = |y: f32| pick(&held, two, false, row, Pos2::new(5.0, y));
        assert_eq!([at(2.0), at(10.0), at(19.0)], [Aim::Before(two), Aim::Child(two), Aim::After(two)].map(Some));
        assert_eq!(pick(&held, one, false, row, Pos2::new(5.0, 10.0)), None);
        assert_eq!(pick(&held, two, true, row, Pos2::new(5.0, 2.0)), Some(Aim::Child(two)));
        assert_eq!(pick(&Held::Script("spin".into()), two, false, row, Pos2::new(5.0, 2.0)), Some(Aim::Child(two)));
    }
}
