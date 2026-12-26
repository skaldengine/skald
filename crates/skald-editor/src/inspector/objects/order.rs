use crate::theme::icons;
use skald_edit::ObjectValues;

const ORDER: [&str; 9] = ["model", "character", "sprite", "body", "body2d", "collider", "light", "camera", "sound"];
const STRONG: [&str; 15] = [
    "character",
    "car",
    "vehicle",
    "boat",
    "plane",
    "camera",
    "light",
    "fire",
    "effect",
    "sprite",
    "sound",
    "wheel",
    "rope",
    "ladder",
    "model",
];

pub fn rank(component: &str) -> usize {
    ORDER.iter().position(|o| *o == component).unwrap_or(ORDER.len())
}
pub fn icon(component: &str) -> &'static str {
    match component {
        "model" => icons::CUBE,
        "character" => icons::PERSON_SIMPLE_RUN,
        "sprite" => icons::IMAGE,
        "body" | "body2d" | "falls" => icons::ARROW_LINE_DOWN,
        "collider" => icons::SHIELD,
        "light" => icons::LIGHTBULB,
        "camera" => icons::VIDEO_CAMERA,
        "sound" => icons::SPEAKER_HIGH,
        "vehicle" | "car" => icons::CAR,
        "wheel" => icons::CIRCLE,
        "fire" => icons::FIRE,
        "effect" => icons::SPARKLE,
        "boat" => icons::BOAT,
        "plane" => icons::AIRPLANE,
        "ladder" | "climb" => icons::LADDER,
        "rope" => icons::LINE_SEGMENTS,
        "breaks" => icons::HAMMER,
        _ => icons::CODE,
    }
}
pub fn strongest(values: &ObjectValues) -> &'static str {
    let first = STRONG.iter().find(|c| values.has(c)).copied();
    let other = || values.components().keys().next().map(String::as_str);
    first.or_else(other).map_or(icons::CUBE_TRANSPARENT, icon)
}
