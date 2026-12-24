//! Simulationen: Tausende, die von selbst handeln. Kein Objekt je Ding, sondern Tabellen mit Spalten, über die Regeln
//! und feste Systeme auf allen Kernen rechnen. Gleiche Saat und gleiche Befehle ergeben immer dasselbe.
//!
//! Weiß nichts von Bildern, Skripten und Szenen. Beschreibung für Benutzer: docs/en/simulation.md
pub mod chance;
mod clock;
mod deed;
pub mod desc;
mod exact;
pub mod factory;
pub mod flow;
pub mod ground;
mod layer;
pub mod roads;
pub mod rule;
mod save;
mod series;
pub mod share;
mod sim;
mod spots;
pub mod table;
pub mod together;
pub mod town;
pub mod trial;

pub use clock::Clock;
pub use deed::{Deed, Done};
pub use desc::SimDesc;
pub use factory::Factory;
pub use ground::{Flat, Ground, Land};
pub use layer::{Layer, LayerDesc};
pub use rule::{Ask, Happening};
pub use series::Series;
pub use sim::{Kind, Sim};
pub use spots::Spots;
pub use table::{Id, Table};
pub use town::Town;
