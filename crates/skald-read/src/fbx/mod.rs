//! FBX und OBJ lesen und als glTF im Speicher ausgeben. Das Entziffern besorgt `ufbx`, das alle Fassungen seit den Neunzigern
//! kennt, und rechnet dabei Einheit und Achsen um: Meter, y nach oben, nach vorn +z wie in glTF.
//!
//! Danach weiß niemand mehr, woher die Datei kam. Was der Import aus Modellen macht, steht nur einmal da.
mod look;
mod mesh;
pub(crate) mod mix;
mod moves;
mod nodes;
pub mod obj;
mod shapes;
mod skin;
#[cfg(test)]
mod tests;
pub(crate) mod tex;

use crate::gltf::Doc;
use anyhow::{Context, Result, anyhow};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use ufbx::{AllocatorOpts, FileFormat, LoadOpts, Scene};

/// So viele Bytes darf eine Datei ausgepackt belegen
const MOST: usize = 4 << 30;

/// Eine Datei, die gerade zu glTF wird
struct Build<'a> {
    scene: &'a Scene,
    doc: Doc,
    /// Ordner der Datei und ihr Name ohne Endung, darin werden Bilder gesucht
    dir: PathBuf,
    stem: String,
    /// Benutzte Materialien der Datei in der Reihenfolge der Ausgabe, mit den Namen ihrer UV-Sätze
    looks: Vec<(u32, Vec<String>)>,
    /// Netz und seine Materialien → Netz und Haut in der Ausgabe
    done: HashMap<(u32, Vec<u32>), Option<mesh::Made>>,
    /// Woher ein Bild stammt → Textur in der Ausgabe
    pictures: HashMap<String, Option<usize>>,
    /// Ecken aller Netze bisher
    corners: usize,
}

pub fn open(path: &Path) -> Result<Doc> {
    let b = crate::load(path)?;
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    parse(&b, path.parent().unwrap_or(Path::new(".")), &stem).with_context(|| path.display().to_string())
}
/// `dir` und `stem`: wo die Bilder liegen könnten
pub fn parse(b: &[u8], dir: &Path, stem: &str) -> Result<Doc> {
    build(b, dir, stem, LoadOpts { file_format: FileFormat::Fbx, ..options() })
        .context("the FBX file cannot be read. Export it again as binary FBX 2014 or newer")
}
fn room() -> AllocatorOpts {
    AllocatorOpts { memory_limit: MOST, ..Default::default() }
}
fn options<'a>() -> LoadOpts<'a> {
    LoadOpts {
        temp_allocator: room(),
        result_allocator: room(),
        ignore_missing_external_files: true,
        clean_skin_weights: true,
        use_blender_pbr_material: true,
        generate_missing_normals: true,
        normalize_normals: true,
        node_depth_limit: 1000,
        // Alles, was glTF nicht kennt, steckt danach in den Ecken oder in gewöhnlichen Knoten
        geometry_transform_handling: ufbx::GeometryTransformHandling::ModifyGeometry,
        inherit_mode_handling: ufbx::InheritModeHandling::Compensate,
        space_conversion: ufbx::SpaceConversion::ModifyGeometry,
        target_axes: ufbx::axes_right_handed_y_up(),
        target_unit_meters: 1.0,
        ..Default::default()
    }
}
fn build(b: &[u8], dir: &Path, stem: &str, o: LoadOpts) -> Result<Doc> {
    let scene = ufbx::load_memory(b, o).map_err(|e| anyhow!("{}", e.description))?;
    let mut x = Build {
        scene: &scene,
        doc: Doc::fresh(),
        dir: dir.into(),
        stem: stem.into(),
        looks: vec![],
        done: HashMap::new(),
        pictures: HashMap::new(),
        corners: 0,
    };
    // Wer die Lage aus einem anderen Programm kennt, muss wissen, wie die Datei vorher lag
    if scene.settings.original_axis_up == ufbx::CoordinateAxis::PositiveZ {
        x.doc.j["asset"]["extras"] = serde_json::json!({"up": "z"});
    }
    x.nodes()?;
    x.looks()?;
    x.moves();
    x.losses();
    x.doc.guard()?;
    Ok(x.doc)
}
impl Build<'_> {
    fn note(&mut self, n: impl Into<String>) {
        self.doc.notes.insert(n.into());
    }
    /// Was die Datei enthält und kein glTF daraus wird
    fn losses(&mut self) {
        let s = self.scene;
        if s.nurbs_surfaces.count > 0 || s.nurbs_curves.count > 0 || s.procedural_geometries.count > 0 {
            self.note("Curved surfaces (NURBS) are left out. Convert them to polygons before exporting");
        }
        if s.cache_deformers.count > 0 {
            self.note("Movements from a cache file are left out. Export them as bones or as shapes");
        }
        if s.meshes.iter().any(|m| m.subdivision_display_mode != ufbx::SubdivisionDisplayMode::Disabled) {
            self.note(
                "Objects with a smooth preview arrive with their coarse mesh. Apply the smoothing to get the fine one",
            );
        }
    }
}
/// Name eines Dings in der Datei
fn name(e: &ufbx::Element) -> String {
    e.name.to_string()
}
fn three(v: &ufbx::Vec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}
