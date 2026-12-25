use super::Hint::{self, *};
use crate::asset::AssetKind;

pub const OBJECT: &[(&str, &str, &str, Hint)] = &[
    ("object", "active", "Transform", Auto),
    ("object", "at", "Transform", Words),
    ("object", "prefab", "Prefab", Asset(AssetKind::Prefab)),
    ("object", "without", "Prefab", Words),
    ("object", "set", "Prefab", Rare),
];
