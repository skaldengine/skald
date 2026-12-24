//! Netz ohne Engine: Pakete, Verschlüsselung, Verbindungen, geteilter Zustand, Rückspulen. Kennt weder Welt noch Skripte,
//! wartet nie und liest keine Uhr: Wer es benutzt, sagt ihm die Zeit. Beschreibung in docs/en/networking.md.
pub mod bits;
pub mod conn;
pub mod directory;
pub mod door;
pub mod lan;
pub mod line;
pub mod relay;
pub mod roll;
pub mod secret;
pub mod share;
