//! Was in `bag.toml`, `recipes.toml`, `shops/`, `experience.toml`, `hints.toml`, `feats.toml` und `maps/` stehen darf: die
//! Beschreibungen der fertigen Bausteine `skald/bag`, `craft`, `shop`, `level`, `hints`, `feats` und `map`.
use crate::story::Spot;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Ding → Anzahl
pub type Pile = BTreeMap<String, u32>;

/// `bag.toml`: wie viel man tragen kann, Plätze für Ausrüstung, Truhen
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BagDesc {
    /// So schwer darf alles zusammen sein, 0 = egal
    pub weight: f32,
    /// So viele verschiedene Dinge passen hinein, 0 = egal
    pub places: u32,
    /// Das Ding, mit dem man bezahlt
    pub money: Option<String>,
    /// Plätze für Ausrüstung in dieser Reihenfolge, auch leer zu sehen
    pub slots: Vec<String>,
    /// Was in einem neuen Spiel schon darin ist
    pub items: Pile,
    #[serde(rename = "box")]
    pub boxes: BTreeMap<String, ChestDesc>,
}
/// Truhe, Schrank, Lager
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct ChestDesc {
    pub title: String,
    pub weight: f32,
    pub places: u32,
    pub items: Pile,
    /// Geht erst auf, wenn das stimmt, sonst steht `shut` da
    pub when: Option<String>,
    pub shut: String,
}
/// `recipes.toml`
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct RecipeDesc {
    pub needs: Pile,
    /// Muss man haben, wird aber nicht verbraucht
    pub tools: Vec<String>,
    /// Was entsteht. Leer: eines von dem, wie das Rezept heißt
    pub gives: Pile,
    /// Werkstatt, ohne sie geht es überall
    pub at: Option<String>,
    pub group: String,
    /// Dauer in Sekunden
    pub secs: f32,
    /// Zu sehen, aber erst möglich, wenn das stimmt. `locked` sagt, was fehlt
    pub when: Option<String>,
    pub locked: String,
    /// Unsichtbar, bis ein Skript es lehrt
    pub secret: bool,
    pub order: i32,
    /// Luau-Anweisung danach
    pub run: Option<String>,
}
/// `shops/<id>.toml`
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct ShopDesc {
    pub title: String,
    pub text: String,
    pub picture: Option<String>,
    /// Womit man hier bezahlt, sonst `money` aus `bag.toml`
    pub money: Option<String>,
    /// Anteil am Wert, den er verlangt, und den er zahlt. 0 = er kauft nichts
    pub sells: f32,
    pub buys: f32,
    /// Nur solche Dinge kauft er, leer = alles
    pub kinds: Vec<String>,
    /// So viel Geld hat er, ohne Angabe reicht es immer
    pub purse: Option<u32>,
    /// Nach so vielen gespielten Sekunden ist alles wieder da, 0 = nie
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
    /// Ohne Angabe gehen sie nie aus
    pub count: Option<u32>,
    /// Statt des Werts aus `items.toml`
    pub price: Option<u32>,
    /// Liegt nur aus, wenn das stimmt
    pub when: Option<String>,
}
/// `experience.toml`: Erfahrung und Stufen
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LevelsDesc {
    /// Erfahrung bis Stufe 2, und das Wievielfache jede weitere Stufe kostet
    pub first: f32,
    pub grow: f32,
    pub most: u32,
    /// Punkte für Fähigkeiten je Stufe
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
/// `hints.toml`: Hinweise, die lehren, wie das Spiel geht
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct HintDesc {
    pub title: String,
    pub text: String,
    pub icon: Option<String>,
    /// Erscheint, sobald das stimmt, ohne Angabe nur mit `hints.show`
    pub when: Option<String>,
    /// Erledigt, sobald das stimmt
    pub done: Option<String>,
    /// Oder sobald diese Handlung so oft gedrückt wurde
    pub action: Option<String>,
    pub times: Option<u32>,
    /// Erst nach so vielen Sekunden, in denen `when` stimmt
    pub after: f32,
    /// Geht nach so vielen Sekunden von selbst, auch wenn niemand folgt
    pub secs: Option<f32>,
    pub order: i32,
    /// In jedem neuen Spiel wieder
    pub again: bool,
}
/// `feats.toml`: Erfolge
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct FeatDesc {
    pub name: String,
    pub text: String,
    pub icon: Option<String>,
    pub when: Option<String>,
    /// Ausdruck mit dem Stand, dazu `of`: „7 / 10“
    pub count: Option<String>,
    pub of: Option<f32>,
    /// Steht nur als „???“ in der Liste, bis es so weit ist
    pub secret: bool,
    pub order: i32,
    pub run: Option<String>,
}
/// `maps/<szene>.toml`
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct MapDesc {
    pub title: String,
    /// Bild aus `ui/`, ohne es malt die Engine die Karte selbst
    pub picture: Option<String>,
    /// Ecke links oben und rechts unten: x und z
    pub from: [f32; 2],
    pub to: [f32; 2],
    /// Höhe des Bodens in einem Haus, `cut` darüber wird geschnitten
    pub floor: Option<f32>,
    pub cut: f32,
    pub contour: f32,
    pub walls: bool,
    /// Punkte an der längeren Seite
    pub size: u32,
    /// So weit deckt man auf, in Metern. 0 = kein Nebel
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
    /// Schon bekannt, sonst wird der Ort entdeckt, sobald man so nah ist
    pub known: bool,
    pub near: Option<f32>,
    /// Steht nur da, wenn das stimmt
    pub when: Option<String>,
}
