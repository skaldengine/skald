use super::Hint::{self, *};

pub const RACE: &[(&str, &str, &str, Hint)] = &[
    ("entity", "car", "Script", Maybe(&Auto, "\"gt\"")),
    ("scatter", "road", "Where", Step(0.1, " m")),
    ("scatter", "verge", "Where", Step(0.1, " m")),
];
