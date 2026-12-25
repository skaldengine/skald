use crate::story::Spot;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Pile = BTreeMap<String, u32>;

#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BagDesc {
    pub weight: f32,
    pub places: u32,
    pub money: Option<String>,
    pub slots: Vec<String>,
    pub items: Pile,
    #[serde(rename = "box")]
    pub boxes: BTreeMap<String, ChestDesc>,
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct ChestDesc {
    pub title: String,
    pub weight: f32,
    pub places: u32,
    pub items: Pile,
    pub when: Option<String>,
    pub shut: String,
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct RecipeDesc {
    pub needs: Pile,
    pub tools: Vec<String>,
    pub gives: Pile,
    pub at: Option<String>,
    pub group: String,
    pub secs: f32,
    pub when: Option<String>,
    pub locked: String,
    pub secret: bool,
    pub order: i32,
    pub run: Option<String>,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct ShopDesc {
    pub title: String,
    pub text: String,
    pub picture: Option<String>,
    pub money: Option<String>,
    pub sells: f32,
    pub buys: f32,
    pub kinds: Vec<String>,
    pub purse: Option<u32>,
    pub restock: f32,
    pub stock: Vec<StockDesc>,
}
impl Default for ShopDesc {
    fn default() -> Self {
        Self {
            title: String::new(),
            text: String::new(),
            picture: None,
            money: None,
            sells: 1.0,
            buys: 0.4,
            kinds: vec![],
            purse: None,
            restock: 0.0,
            stock: vec![],
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct StockDesc {
    pub item: String,
    pub count: Option<u32>,
    pub price: Option<u32>,
    pub when: Option<String>,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LevelsDesc {
    pub first: f32,
    pub grow: f32,
    pub most: u32,
    pub points: u32,
    pub gift: Vec<GiftDesc>,
}
impl Default for LevelsDesc {
    fn default() -> Self {
        Self { first: 100.0, grow: 1.25, most: 50, points: 1, gift: vec![] }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct GiftDesc {
    pub level: u32,
    pub text: String,
    pub run: Option<String>,
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct HintDesc {
    pub title: String,
    pub text: String,
    pub icon: Option<String>,
    pub when: Option<String>,
    pub done: Option<String>,
    pub action: Option<String>,
    pub times: Option<u32>,
    pub after: f32,
    pub secs: Option<f32>,
    pub order: i32,
    pub again: bool,
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct FeatDesc {
    pub name: String,
    pub text: String,
    pub icon: Option<String>,
    pub when: Option<String>,
    pub count: Option<String>,
    pub of: Option<f32>,
    pub secret: bool,
    pub order: i32,
    pub run: Option<String>,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct MapDesc {
    pub title: String,
    pub picture: Option<String>,
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub floor: Option<f32>,
    pub cut: f32,
    pub contour: f32,
    pub walls: bool,
    pub size: u32,
    pub fog: f32,
    pub place: Vec<PlaceDesc>,
}
impl Default for MapDesc {
    fn default() -> Self {
        Self {
            title: String::new(),
            picture: None,
            from: [-60.0; 2],
            to: [60.0; 2],
            floor: None,
            cut: 2.2,
            contour: 0.0,
            walls: true,
            size: 768,
            fog: 0.0,
            place: vec![],
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct PlaceDesc {
    pub id: String,
    pub name: String,
    pub text: String,
    pub at: Option<Spot>,
    pub icon: Option<String>,
    pub known: bool,
    pub near: Option<f32>,
    pub when: Option<String>,
}
