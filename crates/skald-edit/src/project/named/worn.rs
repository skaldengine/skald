use super::super::Project;
use skald_asset::RawMesh;

impl Project {
    pub fn models_with(&self, material: &str) -> Vec<String> {
        let all = skald_core::files::walk(self.game.join("models"));
        let has = |f: &&std::path::PathBuf| {
            f.extension().is_some_and(|e| e == "skraw")
                && RawMesh::head(f).is_ok_and(|h| h.0.iter().any(|m| m == material))
        };
        let name = |f: &std::path::PathBuf| Some(f.file_stem()?.to_str()?.to_string());
        all.iter().filter(has).filter_map(name).collect()
    }
}
