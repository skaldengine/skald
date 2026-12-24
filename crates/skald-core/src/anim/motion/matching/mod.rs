//! Bewegungssuche (Motion Matching): Mehrmals je Sekunde wird unter allen aufgenommenen Augenblicken der gesucht, der
//! am besten zur jetzigen Haltung und zum gewünschten Weg passt. Anfahren, Halten und Wenden ergeben sich daraus von
//! selbst. Merkmale nach Clavet (GDC 2016), Suche mit Hüllquadern nach Holden („Motion Matching Code“, 2021).
mod features;
mod follow;
mod search;
mod table;
#[cfg(test)]
mod tests;

pub use features::{Row, apart, body};
pub use follow::Follow;
pub use table::{MatchDesc, Table};

/// Zeitpunkte des vorausgesagten Wegs, Sekunden
pub const AHEAD: [f32; 3] = [0.33, 0.67, 1.0];
/// Zahlen je Augenblick: Füße 6, ihr Tempo 6, Tempo der Hüfte 3, Weg 6, Blick 6, aufgefüllt auf ganze Achtergruppen
pub const WIDTH: usize = 32;
pub const USED: usize = 27;
/// Hier beginnt das Tempo der Hüfte
pub const HIPS: usize = 12;
/// So viele beschreiben die Haltung, der Rest den Weg
pub const BODY: usize = 15;
