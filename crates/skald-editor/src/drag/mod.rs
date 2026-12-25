use crate::{asset::Asset, buttons::Button};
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
