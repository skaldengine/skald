//! Haltungen von Tieren: dasselbe Format wie bei Menschen, mit anderen Schlüsseln.
use crate::inspector::{hints::Hint::*, schema::Row};
use serde_json::{Value, json};

pub const PARTS: &[(&str, &[&str])] = &[
    ("Whole body", &["shift", "turn"]),
    ("Hindquarters", &["hips", "hips_rot"]),
    ("Forequarters", &["chest", "chest_rot"]),
    ("Neck and head", &["neck", "head", "jaw", "ears"]),
    ("Tail", &["tail"]),
    ("Legs", &["foot_fl", "foot_fr", "foot_hl", "foot_hr", "loose", "exact"]),
    ("Way", &["move"]),
];

pub fn rows() -> Vec<Row> {
    let (m, deg, u) = (Step(0.005, ""), Step(0.5, "°"), Range(0.0, 1.0, ""));
    let turn = "Turn, lift, roll. A difference from what gait and ground already do";
    let shift = "Right, up, and forward is negative. In hip heights";
    vec![
        ("shift", "Position", "Whole body", m, json!(0), shift),
        ("turn", "Angle", "Whole body", deg, json!(0), turn),
        ("hips", "Position", "Hindquarters", m, json!(0), shift),
        ("hips_rot", "Angle", "Hindquarters", deg, json!(0), turn),
        ("chest", "Position", "Forequarters", m, json!(0), shift),
        ("chest_rot", "Angle", "Forequarters", deg, json!(0), turn),
        ("neck", "Neck", "Neck and head", deg, json!(0), turn),
        ("head", "Head", "Neck and head", deg, json!(0), turn),
        ("jaw", "Mouth open", "Neck and head", Range(0.0, 60.0, "°"), json!(0), ""),
        ("ears", "Ears", "Neck and head", Range(-1.0, 1.0, ""), json!(0), "-1 flat, 0 relaxed, 1 pricked"),
        ("tail", "Turn and lift", "Tail", deg, json!(0), ""),
        ("foot_fl", "Front left", "Legs", m, json!(0), shift),
        ("foot_fr", "Front right", "Legs", m, json!(0), shift),
        ("foot_hl", "Hind left", "Legs", m, json!(0), shift),
        ("foot_hr", "Hind right", "Legs", m, json!(0), shift),
        (
            "loose",
            "Hang from the body",
            "Legs",
            u,
            json!(0),
            "1: the feet do not stand. For leaps, falls, lying on the side",
        ),
        (
            "exact",
            "Feet follow exactly",
            "Legs",
            u,
            json!(0),
            "1: the feet follow at once and do not step. For scraping and strikes with a paw",
        ),
        ("move", "Way since the start", "Way", m, json!(0), "Right, forward. Carries the animal through the world"),
    ]
}
pub fn neutral(key: &str) -> Value {
    match key {
        "jaw" | "ears" | "loose" | "exact" => json!(0),
        "tail" | "move" => json!([0, 0]),
        "ease" => json!("weich"),
        _ => json!([0, 0, 0]),
    }
}
