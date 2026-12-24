//! Was neben einem glTF liegt: Puffer und Bilder. Wo gesucht wird, entscheidet nicht die Datei. Führt ein Pfad aus dem
//! Ordner des Modells hinaus, zählt nur noch sein letzter Teil.
use super::{Doc, container::unescape, index};
use crate::project::inside;
use anyhow::{Result, bail, ensure};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Die genannte Datei, sonst eine mit diesem Namen neben dem Modell
pub(super) fn find(dir: &Path, u: &str) -> Result<PathBuf> {
    let shown = |u: &str| u.replace(char::is_control, " ");
    ensure!(!u.contains("://"), "'{}' is a web address. Save the file next to the model", shown(u));
    let plain = unescape(u);
    let name = plain.rsplit(['/', '\\']).next().unwrap_or_default();
    let own = inside(dir, &plain);
    // Manche Programme schreiben den Namen, wie er ist, auch mit einem % darin
    let all = [own.clone(), inside(dir, u), inside(dir, name)];
    if let Some(p) = all.into_iter().flatten().find(|p| p.is_file()) {
        return Ok(p);
    }
    let plain = shown(&plain);
    ensure!(own.is_some(), "'{plain}' lies outside the folder of the model. Put the file next to the model");
    bail!("'{plain}' is missing. Put the file next to the model")
}

impl Doc {
    /// Ein fehlendes Bild hält das Modell nicht auf: Es kommt aus den Materialien heraus und steht in den Hinweisen
    pub(super) fn leave_missing(&mut self) {
        let (mut lost, mut why) = (BTreeSet::new(), BTreeSet::new());
        for (i, t) in self.list("textures").iter().enumerate() {
            let uri = Self::behind(t).and_then(|k| self.list("images").get(k)?["uri"].as_str());
            let Some(u) = uri.filter(|u| !u.starts_with("data:")) else { continue };
            if let Err(e) = find(&self.dir, u) {
                lost.insert(i);
                why.insert(format!("A picture is left out: {e}"));
            }
        }
        if lost.is_empty() {
            return;
        }
        self.notes.extend(why);
        self.j["materials"].as_array_mut().into_iter().flatten().for_each(|m| unlink(m, &lost));
    }
}
/// Verweise auf diese Texturen herausnehmen, auch aus Erweiterungen. Sie stehen unter Namen wie `normalTexture`
fn unlink(v: &mut Value, lost: &BTreeSet<usize>) {
    let Some(o) = v.as_object_mut() else { return };
    o.retain(|k, x| !(k.ends_with("Texture") && index(&x["index"]).is_some_and(|i| lost.contains(&i))));
    o.values_mut().for_each(|x| unlink(x, lost));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn a_path_never_leaves_the_folder_of_the_model() {
        let top = std::env::temp_dir().join(format!("skald_beside_{}", std::process::id()));
        let dir = top.join("mein Stück");
        std::fs::create_dir_all(dir.join("tex")).unwrap();
        for f in ["secret.png", "mein Stück/größe 1.png", "mein Stück/tex/50%20.png", "mein Stück/tex/a.png"] {
            std::fs::write(top.join(f), "x").unwrap();
        }
        for (u, want) in [
            ("gr%C3%B6%C3%9Fe%201.png", "größe 1.png"),
            ("gr%F6%DFe%201.png", "größe 1.png"),
            ("größe 1.png", "größe 1.png"),
            ("tex/50%20.png", "tex/50%20.png"),
            ("tex\\a.png", "tex/a.png"),
            ("../../gr%C3%B6%C3%9Fe 1.png", "größe 1.png"),
            ("C:\\work\\größe 1.png", "größe 1.png"),
        ] {
            assert_eq!(find(&dir, u).unwrap(), dir.join(want), "{u}");
        }
        for u in ["../secret.png", "..%2Fsecret.png", "tex/../../secret.png", "/secret.png", "//host/secret.png"] {
            assert!(find(&dir, u).unwrap_err().to_string().contains("outside the folder"), "{u}");
        }
        for u in ["secret.png", "", ".", "tex"] {
            assert!(find(&dir, u).is_err(), "{u}");
        }
        std::fs::remove_dir_all(top).unwrap();
    }
    #[test]
    fn a_model_comes_without_the_pictures_that_are_missing() {
        let dir = std::env::temp_dir().join(format!("skald_missing_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("there.png"), "x").unwrap();
        let j = json!({"asset": {"version": "2.0"}, "images": [{"uri": "gone.png"}, {"uri": "there.png"}],
            "textures": [{"source": 0}, {"source": 1}, {"extensions": {"EXT_texture_webp": {"source": 0}}}],
            "materials": [{"normalTexture": {"index": 1}, "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}},
                "extensions": {"KHR_materials_clearcoat": {"clearcoatTexture": {"index": 2}, "clearcoatFactor": 1}}}]});
        std::fs::write(dir.join("m.gltf"), j.to_string()).unwrap();
        let d = Doc::open(&dir.join("m.gltf")).unwrap();
        let want = json!({"normalTexture": {"index": 1}, "pbrMetallicRoughness": {},
            "extensions": {"KHR_materials_clearcoat": {"clearcoatFactor": 1}}});
        assert_eq!(d.j["materials"][0], want);
        assert_eq!(d.notes.len(), 1, "{:?}", d.notes);
        assert!(d.notes.iter().all(|n| n.contains("'gone.png' is missing")));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
