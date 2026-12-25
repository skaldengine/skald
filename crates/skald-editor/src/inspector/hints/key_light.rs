use super::Hint::{self, *};

const SHARE: Hint = Range(0.0, 3.0, "×");
const TONE: Hint = Maybe(&Color, "[1.0, 0.8, 0.6]");

pub const KEY_LIGHT: &[(&str, &str, &str, Hint)] = &[
    ("key_light", "key", "Strength", Maybe(&SHARE, "0.35")),
    ("key_light", "rim", "Strength", Maybe(&SHARE, "0.9")),
    ("key_light", "fill", "Strength", Maybe(&SHARE, "0.12")),
    ("key_light", "key_color", "Colours", TONE),
    ("key_light", "rim_color", "Colours", TONE),
    ("key_light", "fill_color", "Colours", TONE),
    ("key_light", "contrast", "Background", Maybe(&Range(0.0, 4.0, ""), "0.9")),
    ("key_light", "adapt", "Background", Maybe(&Range(0.0, 4.0, ""), "1.5")),
    ("key_light", "floor", "Where", Maybe(&Range(0.0, 1.0, ""), "0.02")),
    ("key_light", "far", "Where", Maybe(&Range(1.0, 100.0, " m"), "22")),
];
