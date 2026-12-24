//! Aussehen der Schlüssel aus `docs/en/traffic.md`.
use super::Hint::{self, *};
use crate::asset::AssetKind;

const LAMP: Hint = Asset(AssetKind::Model);

pub const TRAFFIC: &[(&str, &str, &str, Hint)] = &[
    ("traffic", "density", "Traffic", Range(0.0, 40.0, " /km")),
    ("traffic", "count", "Traffic", Maybe(&Whole(&Range(0.0, 1000.0, ""), 0), "100")),
    ("traffic", "side", "Traffic", Choice(&["right", "left"])),
    ("traffic", "speed", "Traffic", Range(5.0, 200.0, " km/h")),
    ("traffic", "seed", "Traffic", Auto),
    ("traffic", "horn", "Traffic", Auto),
    ("traffic", "near", "Distance", Range(30.0, 300.0, " m")),
    ("traffic", "far", "Distance", Range(30.0, 1500.0, " m")),
    ("traffic", "roads", "Roads", Rare),
    ("traffic", "car", "Cars", Tables("traffic_car")),
    ("traffic", "road", "Roads", Tables("traffic_road")),
    ("traffic", "junction", "Junctions", Tables("junction")),
    ("traffic", "lamps.post", "Traffic lights", LAMP),
    ("traffic", "lamps.red", "Traffic lights", LAMP),
    ("traffic", "lamps.yellow", "Traffic lights", LAMP),
    ("traffic", "lamps.green", "Traffic lights", LAMP),
];
