//! Aussehen der Schlüssel aus `docs/en/shaders.md`, die in Szenen stehen: `[[compute]]` und `[[screen]]`.
use super::Hint::{self, *};

pub const STEPS: &[(&str, &str, &str, Hint)] = &[
    ("compute", "name", "Step", Auto),
    ("compute", "shader", "Step", Shader),
    ("compute", "values", "Step", Values),
    ("compute", "size", "Memory", Step(1.0, "")),
    ("compute", "rate", "Memory", Range(1.0, 240.0, " /s")),
    ("compute", "wrap", "Memory", Auto),
    ("compute", "specks", "Particles", Step(16.0, "")),
    ("screen", "shader", "Step", Shader),
    ("screen", "strength", "Step", Range(0.0, 1.0, "")),
    ("screen", "at", "Step", Choice(&["after", "before", "solid", "light"])),
    ("screen", "name", "Step", Auto),
    ("screen", "values", "Step", Values),
];
