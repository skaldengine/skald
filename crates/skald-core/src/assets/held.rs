//! Wie viel Hauptspeicher die Dateien des Spiels belegen, für `skald perf memory`.
use super::Assets;

impl Assets {
    /// Art, Anzahl und Bytes dessen, was im Hauptspeicher liegt
    pub fn held(&self) -> Vec<(&'static str, usize, u64)> {
        let (solid, solid_bytes) = self.faces.held();
        let bones: usize = self.models.values().map(|m| m.bones.len()).sum();
        let ground = self.height.as_ref();
        vec![
            ("collision and scatter surfaces", solid, solid_bytes),
            ("bones", bones, (bones * size_of::<skald_asset::Bone>()) as u64),
            ("height map", ground.is_some() as usize, ground.map_or(0, |h| h.bytes())),
        ]
    }
}
