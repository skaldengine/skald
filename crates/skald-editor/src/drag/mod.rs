use crate::{asset::Asset, buttons::Button, tree::Dragged};
use egui::{Context, DragAndDrop};
use skald_edit::{Item, Value};

pub const BUTTONS: &[Button] = &[];

#[derive(Clone, PartialEq, Debug)]
pub enum Load {
    Files(Vec<String>),
    Assets(Vec<Asset>),
    Objects(Vec<Item>),
    Component { name: String, values: Value },
    Color([f32; 4]),
    Text(String),
}

pub fn start(ctx: &Context, load: Load) {
    DragAndDrop::set_payload(ctx, load);
}
pub fn held(ctx: &Context) -> Option<Load> {
    let things = || DragAndDrop::payload::<Dragged>(ctx).map(|d| d.0.iter().map(|t| Item::from(*t)).collect());
    DragAndDrop::payload::<Load>(ctx).map(|l| (*l).clone()).or_else(|| things().map(Load::Objects))
}
pub fn asset(ctx: &Context) -> Option<Asset> {
    match &*DragAndDrop::payload::<Load>(ctx)? {
        Load::Assets(all) if all.len() == 1 => Some(all[0].clone()),
        _ => None,
    }
}
pub fn done(ctx: &Context) {
    DragAndDrop::clear_payload(ctx);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asset::AssetKind;
    use skald_edit::ThingId;
    #[test]
    fn whoever_asks_gets_what_hangs_on_the_mouse() {
        let ctx = Context::default();
        assert!(held(&ctx).is_none() && asset(&ctx).is_none());
        let one = |name: &str| Asset { kind: AssetKind::Model, name: name.into() };
        start(&ctx, Load::Assets(vec![one("rock")]));
        assert_eq!(asset(&ctx), Some(one("rock")));
        start(&ctx, Load::Assets(vec![one("rock"), one("fir")]));
        assert_eq!(asset(&ctx), None);
        DragAndDrop::set_payload(&ctx, Dragged(vec![ThingId(4)]));
        assert_eq!(held(&ctx), Some(Load::Objects(vec![ThingId(4).into()])));
        done(&ctx);
        assert!(held(&ctx).is_none());
    }
}
