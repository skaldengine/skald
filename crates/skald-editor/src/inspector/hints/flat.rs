//! Aussehen der Schlüssel aus `docs/en/2d.md`. Bild und Körper sind Tabellen oder nur ein Name, deshalb stehen sie als
//! Ganzes da, und nur, wo der Text sie nennt.
use super::Hint::{self, *};

pub const FLAT: &[(&str, &str, &str, Hint)] =
    &[("entity", "sprite", "2D", Rare), ("entity", "body", "2D", Rare), ("prefab", "columns", "Rows", Words)];
