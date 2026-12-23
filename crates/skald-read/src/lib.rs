//! Fremde Dateien lesen: Modelle, Figuren, Bewegungen und Bilder aus anderen Programmen.
//!
//! Alles kommt als [`gltf::Doc`] heraus, gleich woher es stammt. Was daraus im Spiel wird, entscheidet `skald import`.
//! Das fertige Spiel braucht nichts hiervon, deshalb hängt nur das Werkzeug an diesem Crate.
//!
//! Den Dateien ist nicht zu trauen. Jede Länge und jeder Verweis wird geprüft, bevor er gilt, und ein Fehler ist ein
//! Satz, der sagt, was nicht stimmt.
pub mod gltf;
pub mod picture;
