//! Bilder eines Materials: eingebettet, neben der Datei oder in einem der üblichen Ordner. Fehlt eines, geht der
//! Import ohne es weiter und sagt, welches.
use super::Build;
use crate::{picture, project::inside};
use image::RgbaImage;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use ufbx::{MaterialMap, Texture};

/// Endungen, unter denen dasselbe Bild auch liegen darf
const ENDS: [&str; 8] = ["png", "jpg", "jpeg", "tga", "webp", "bmp", "dds", "ktx2"];

/// Das Bild hinter einem Verweis. Vor ihm können Knoten eines fremden Programms stehen
pub fn plain(t: &Texture) -> &Texture {
    t.file_textures.first().map_or(t, |f| f.as_ref())
}
/// Bild an einem Wert, wenn es gelten soll
pub fn of(m: &MaterialMap) -> Option<&Texture> {
    m.texture.as_ref().filter(|_| m.texture_enabled && !m.feature_disabled).map(|t| plain(t))
}
/// Zerlegt auch Pfade von Windows, wenn hier etwas anderes läuft
fn tidy(p: &str) -> String {
    p.replace('\\', "/")
}

impl Build<'_> {
    /// Nummer der Textur in der Ausgabe, `None`, wenn es das Bild nicht gibt
    pub fn picture(&mut self, t: &Texture) -> Option<usize> {
        let named = [&t.relative_filename, &t.filename, &t.absolute_filename].into_iter().find(|f| !f.is_empty());
        let named = named.map(|f| tidy(f)).unwrap_or_else(|| t.element.name.to_string());
        let own = if t.content.is_empty() { named.clone() } else { format!("{named}@{:p}", t.content.as_ptr()) };
        if let Some(i) = self.pictures.get(&own) {
            return *i;
        }
        let short = named.rsplit('/').next().unwrap_or_default().to_string();
        let i = self.load(t, &named, &short);
        self.pictures.insert(own, i);
        i
    }
    fn load(&mut self, t: &Texture, named: &str, short: &str) -> Option<usize> {
        let b = if t.content.is_empty() {
            let Some(p) = find(&self.dir, &self.stem, named, short) else {
                self.note(format!("The picture '{short}' is missing. Put it next to the model and import again"));
                return None;
            };
            match crate::load(&p) {
                Ok(b) => b,
                Err(e) => {
                    self.note(format!("The picture '{short}' is left out: {e:#}"));
                    return None;
                }
            }
        } else {
            t.content.to_vec()
        };
        if let Err(e) = picture::read(&b, short) {
            self.note(format!("The picture '{short}' is left out: {e:#}"));
            return None;
        }
        let view = self.doc.add_bytes(b);
        let i = self.doc.add("images", json!({"name": short, "bufferView": view}));
        Some(self.doc.add("textures", json!({"source": i})))
    }
    /// Ein Bild, das es in der Datei so nicht gibt
    pub fn made(&mut self, img: RgbaImage) -> usize {
        self.doc.made.push(img.into());
        let i = self.doc.add("images", json!({"made": self.doc.made.len() - 1}));
        self.doc.add("textures", json!({"source": i}))
    }
    pub fn pixels(&self, texture: usize) -> RgbaImage {
        self.doc.image(texture).unwrap_or_else(|_| RgbaImage::from_pixel(1, 1, image::Rgba([255; 4])))
    }
}
/// Verweis auf eine Textur mit UV-Satz und Lage, wie glTF ihn schreibt
pub fn link(texture: usize, t: &Texture, uvs: &[String]) -> Value {
    let set = uvs.iter().position(|n| n.as_str() == &*t.uv_set).unwrap_or(0);
    let mut j = json!({"index": texture, "texCoord": set});
    if t.has_uv_transform {
        let m = &t.uv_to_texture;
        // v zählt hier von unten, in glTF von oben. Beides eingesetzt bleiben diese Achsen und dieser Versatz
        let (x, y) = ((m.m00, -m.m10), (-m.m01, m.m11));
        let long = x.0.hypot(x.1);
        let (sin, cos) = if long > 1e-9 { (-x.1 / long, x.0 / long) } else { (0.0, 1.0) };
        j["extensions"]["KHR_texture_transform"] = json!({
            "offset": [m.m01 + m.m03, 1.0 - m.m11 - m.m13],
            "rotation": sin.atan2(cos),
            "scale": [long, y.0 * sin + y.1 * cos],
        });
    }
    j
}
/// Wo das Bild liegt: am genannten Ort unter dem Modell, sonst unter seinem Namen in den üblichen Ordnern, sonst mit
/// anderer Endung
pub fn find(dir: &Path, stem: &str, named: &str, short: &str) -> Option<PathBuf> {
    // Ganze Pfade zeigen auf einen anderen Rechner oder ins Netz, und mit `..` käme die Datei überallhin
    if let Some(p) = inside(dir, named).filter(|p| p.is_file()) {
        return Some(p);
    }
    let own = [
        String::new(),
        "textures".into(),
        "Textures".into(),
        format!("{stem}.fbm"),
        "..".into(),
        "../textures".into(),
        "../Textures".into(),
    ];
    let files: Vec<PathBuf> = own
        .iter()
        .filter_map(|d| std::fs::read_dir(dir.join(d)).ok())
        .flat_map(|d| d.flatten().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    let low = short.to_lowercase();
    let cut = low.rsplit_once('.').map_or(low.as_str(), |c| c.0);
    let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    let other = |p: &PathBuf| {
        let n = name(p);
        n.rsplit_once('.').is_some_and(|(s, e)| s == cut && !s.is_empty() && ENDS.contains(&e))
    };
    files.iter().find(|p| name(p) == low).or_else(|| files.iter().find(|p| other(p))).cloned()
}
