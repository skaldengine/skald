//! Die Dateien hinter einem USD: ein Ordner oder ein Archiv. Gelesen wird nur, was neben oder unter der ersten Datei
//! liegt. Ein Verweis hinaus wird gemeldet.
use super::zip::Zip;
use crate::{fbx::tex::find, picture, project::Stage, project::inside};
use anyhow::{Context, Result};
use serde_json::json;
use std::{
    collections::HashMap,
    io::Read,
    path::{Path, PathBuf},
};

pub struct Files {
    dir: PathBuf,
    stem: String,
    zip: Option<Zip>,
    /// Name der Datei, mit der alles anfängt. Alle Namen gelten von ihrem Ordner aus
    pub main: String,
    /// Bild → Nummer in `images`
    pictures: HashMap<String, Option<usize>>,
    /// Was nicht mitkommt, und wo
    pub lost: Vec<(&'static str, String)>,
}
impl Files {
    pub fn open(path: &Path) -> Result<Self> {
        let text = |n: Option<&std::ffi::OsStr>| n.unwrap_or_default().to_string_lossy().into_owned();
        let zip = if packed(path) { Some(Zip::open(crate::load(path)?)?) } else { None };
        Ok(Self {
            dir: path.parent().unwrap_or(Path::new("")).into(),
            stem: text(path.file_stem()),
            main: zip.as_ref().map_or_else(|| text(path.file_name()), |z| z.first.clone()),
            zip,
            pictures: HashMap::new(),
            lost: vec![],
        })
    }
    fn has(&self, name: &str) -> bool {
        match &self.zip {
            Some(z) => z.get(name).is_some(),
            None => inside(&self.dir, name).is_some_and(|p| p.is_file()),
        }
    }
    pub fn read(&self, name: &str) -> Result<Vec<u8>> {
        match &self.zip {
            Some(z) => Ok(z.get(name).with_context(|| format!("'{name}' is not in the archive"))?.to_vec()),
            None => crate::load(&inside(&self.dir, name).with_context(|| format!("'{name}' is in another folder"))?),
        }
    }
    /// Wohin ein Name zeigt, der in der Datei `from` steht. `None`: Es gibt dort nichts
    pub fn resolve(&self, from: &str, name: &str) -> Option<String> {
        let name = name.replace('\\', "/");
        let up = from.rsplit_once('/').map_or("", |p| p.0);
        [join(up, &name), join("", &name)].into_iter().flatten().find(|n| self.has(n))
    }
    /// Nummer eines Bilds in der Ausgabe
    pub fn picture(&mut self, out: &mut Stage, name: &str) -> Option<usize> {
        if let Some(i) = self.pictures.get(name) {
            return *i;
        }
        let own = name.replace("<UDIM>", "1001").replace('\\', "/");
        if name.contains("<UDIM>") {
            out.lose("These pictures consist of several tiles, only the first one is taken", name);
        }
        let short = own.rsplit('/').next().unwrap_or_default().to_string();
        let i = match &self.zip {
            // In einem Archiv liegt alles beisammen, da genügt der Name
            Some(z) => match z.get(&own) {
                Some(b) => match picture::read(b, &short) {
                    Ok(_) => {
                        let view = out.doc.add_bytes(b.to_vec());
                        Some(out.doc.add("images", json!({"name": short, "bufferView": view})))
                    }
                    Err(e) => {
                        out.lose("These pictures cannot be read and are left out", format!("{short} ({e:#})"));
                        None
                    }
                },
                None => {
                    out.lose("These pictures are missing", short);
                    None
                }
            },
            None => match find(&self.dir, &self.stem, &own, &short) {
                Some(p) => out.picture(&p),
                None => {
                    out.lose("These pictures are missing. Put them next to the model and import again", short);
                    None
                }
            },
        };
        self.pictures.insert(name.into(), i);
        i
    }
}
/// Ist es ein Archiv? Die Endung sagt nichts, auch hinter `.usd` steckt manchmal eines
fn packed(path: &Path) -> bool {
    let mut b = [0; 2];
    std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut b)).is_ok() && b == *b"PK"
}
/// Ein Weg von einem Ordner aus. Was hinausführt, gibt es nicht
fn join(up: &str, name: &str) -> Option<String> {
    if name.is_empty() || name.starts_with('/') || name.contains([':', '[']) {
        return None;
    }
    let mut out: Vec<&str> = up.split('/').filter(|p| !p.is_empty()).collect();
    for p in name.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                out.pop()?;
            }
            p => out.push(p),
        }
    }
    Some(out.join("/"))
}

#[cfg(test)]
mod tests {
    use super::join;
    #[test]
    fn a_way_stays_inside() {
        let is = |a: &str, b: &str, want: Option<&str>| assert_eq!(join(a, b).as_deref(), want, "{a} {b}");
        is("", "./tex/a.png", Some("tex/a.png"));
        is("parts/red", "../../tex/a.png", Some("tex/a.png"));
        is("parts", "../../a.png", None);
        is("", "/etc/passwd", None);
        is("", "https://x.org/a.usd", None);
        is("", "a.usdz[b.usda]", None);
    }
}
