//! Alle Dinge, nach Themen. Jedes ist eine Funktion, die am Werkzeugkasten baut. Welche es gibt, steht in `stock`.
//!
//! Maße kommen aus `k.size`, Alter aus `k.wear`, jeder Zufall aus `k`: so gibt derselbe Wunsch dasselbe Ding. Alles
//! steht auf y = 0 und schaut nach −z. Was im Boden steckt, darf darunter reichen.
pub mod canvas;
pub mod city;
pub mod fence;
pub mod house;
pub mod masonry;
pub mod nature;
pub mod opening;
pub mod rocks;
pub mod room;
pub mod store;
pub mod street;
pub mod timber;
pub mod works;
pub mod yard;
