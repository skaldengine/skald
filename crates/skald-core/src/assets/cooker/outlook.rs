//! Fernsichten von Zonen: wo ihre Dateien liegen, und die verkleinerten Textursätze, aus denen sie gemalt werden.
use super::{Cooker, stamp};
use crate::files;
use anyhow::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use skald_asset::{
    RawMesh, TEX_VERSION, Texture, make,
    outlook::{Outlook, Swatch},
};
use std::{
    fs,
    path::PathBuf,
    sync::Arc,
    time::{Duration, SystemTime},
};

/// So beginnt der Name jeder Fernsicht: Modell, Material und Textursatz heißen gleich
const FOLDER: &str = "outlook";
/// Alte Stände bleiben so lange liegen: Wer eine Änderung zurücknimmt, wartet nicht noch einmal
const AGE: Duration = Duration::from_secs(14 * 24 * 3600);
/// Was benutzt wird, gilt nach so langer Zeit wieder als neu
const TOUCH: Duration = Duration::from_secs(24 * 3600);

/// Was außer Netz und Textur zu einer Fernsicht gehört
#[derive(Serialize, Deserialize, Clone, Copy, Default, Debug, PartialEq)]
pub struct OutlookInfo {
    /// Farbe und Stärke ihres hellsten Leuchtens
    pub glow: [f32; 3],
}
/// Gehört dieser Name zu einer Fernsicht?
pub fn is_outlook(name: &str) -> bool {
    name.strip_prefix(FOLDER).is_some_and(|n| n.starts_with('/'))
}
/// Anfang des Namens aller Fernsichten dieser Zone
pub(in crate::assets) fn outlook_name(scene: &str) -> String {
    format!("{FOLDER}/{}-", scene.replace(['/', '\\', '.'], "_"))
}

impl Cooker {
    /// Zwei Spiele dürfen Zonen gleichen Namens haben: Beim Entwickeln liegt jede beim Aufbereiteten ihres Spiels
    pub(super) fn outlook_file(&self, name: &str, ext: &str) -> PathBuf {
        let dir = if files::finished() { &self.cooked } else { &self.own };
        files::place(dir, &format!("{name}.{ext}"))
    }
    pub fn outlook_info(&self, name: &str) -> Option<OutlookInfo> {
        serde_json::from_str(&files::read_to_string(self.outlook_file(name, "look")).ok()?).ok()
    }
    /// Steht diese Fernsicht fertig da?
    pub(in crate::assets) fn has_outlook(&self, name: &str) -> bool {
        let f = self.outlook_file(name, "skm");
        if !files::exists(&f) {
            return false;
        }
        let old = |m: fs::Metadata| m.modified().ok()?.elapsed().ok();
        if !files::finished() && fs::metadata(&f).ok().and_then(old).is_some_and(|a| a > TOUCH) {
            let _ = fs::File::options().write(true).open(&f).and_then(|f| f.set_modified(SystemTime::now()));
        }
        true
    }
    /// Die erste, deren Name so beginnt. Im fertigen Spiel gibt es die Quellen nicht mehr, aus denen er sich ergibt
    pub(in crate::assets) fn find_outlook(&self, first: &str) -> Option<String> {
        let all = files::list(self.outlook_file(first, "skm").parent()?).into_iter();
        let models = all.filter(|p| p.extension().is_some_and(|x| x == "skm"));
        let mut names = models.filter_map(|p| Some(format!("{FOLDER}/{}", p.file_stem()?.to_str()?)));
        names.find(|n| n.starts_with(first))
    }
    /// `cut`: Materialien darin, deren Umriss die Textur ausschneidet. Das Netz kommt zuletzt: Gibt es das, ist alles da
    pub(in crate::assets) fn keep_outlook(&self, name: &str, o: Outlook, cut: &[String]) -> Result<()> {
        let sets = self.set_files(name).1;
        let out = self.outlook_file(name, "skm");
        fs::create_dir_all(out.parent().unwrap())?;
        o.sets.par_iter().zip(&sets).try_for_each(|(t, f)| t.save(f))?;
        let info = OutlookInfo { glow: o.glow };
        self.replace(&self.outlook_file(name, "look"), serde_json::to_string(&info)?.as_bytes())?;
        let tmp = files::beside(&out);
        drop(o.mesh.cook(cut, &[])?.save(&tmp)?);
        Ok(fs::rename(tmp, out)?)
    }
    /// Fernsichten wegräumen, die lange niemand mehr wollte
    pub(in crate::assets) fn tidy_outlooks(&self) {
        let old = |p: &PathBuf| {
            let age = fs::metadata(p).ok()?.modified().ok()?.elapsed().ok()?;
            Some(age > AGE)
        };
        let all = files::list(self.own.join(FOLDER));
        for f in all.iter().filter(|p| p.extension().is_some_and(|x| x == "skm") && old(p) == Some(true)) {
            let Some(stem) = f.file_stem().and_then(|s| s.to_str()) else { continue };
            for ext in ["skm", "look", "0.skt", "1.skt", "2.skt"] {
                let _ = fs::remove_file(f.with_file_name(format!("{stem}.{ext}")));
            }
        }
    }
    /// Das Rohnetz eines Modells, `None`: Es liegt nur noch aufbereitet vor
    pub(in crate::assets) fn raw(&self, name: &str) -> Result<Option<RawMesh>> {
        let raw = self.mesh_files(name).0;
        if self.track_file(name).is_some_and(|f| f == raw) {
            return self.raw_track(&raw).map(Some);
        }
        if raw.is_file() { RawMesh::load(&raw).map(Some) } else { Ok(None) }
    }
    /// Ein Textursatz, so klein, wie er für Fernsichten reicht. Einmal gerechnet, gilt er für alle Orte
    pub(in crate::assets) fn swatch(&self, set: &str) -> Result<Arc<Swatch>> {
        files::check_name(set)?;
        let (dir, outs) = self.set_files(set);
        let stamps = || -> Vec<String> {
            ["base", "orm", "mask"].iter().filter_map(|k| stamp(&dir.join(format!("{set}_{k}.png")))).collect()
        };
        let mut st = stamps();
        if st.is_empty() && !files::exists(&outs[0]) && make::basic_set(&self.made.join("textures"), set)? {
            st = stamps();
        }
        if st.is_empty() {
            // Ohne die Bilder bleibt die mittlere Farbe
            let mean = |k: usize| -> Result<[f32; 4]> { Ok(Texture::fit(&outs[k], 4)?.0.mean) };
            let ([r, g, b, _], [ao, rough, metal, mask]) = (mean(0)?, mean(2)?);
            return Ok(Arc::new(Swatch::plain([r, g, b, ao, rough, metal, mask])));
        }
        let out = self.own.join(FOLDER).join(format!("{}.swatch", set.replace(['/', '\\', '.'], "_")));
        let key = format!("{TEX_VERSION}-{}", st.join("-"));
        if self.fresh(&out, &key)
            && let Some(s) = fs::read(&out).ok().and_then(|b| Swatch::read(&b))
        {
            return Ok(Arc::new(s));
        }
        let s = Swatch::of(&dir, set)?;
        self.replace(&out, &s.bytes())?;
        self.done(&out, &key)?;
        Ok(Arc::new(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_of_far_views_are_their_own() {
        let n = outlook_name("north/castle.old");
        assert_eq!(n, "outlook/north_castle_old-");
        assert!(is_outlook(&n) && !is_outlook("outlooks/x") && !is_outlook("castle"));
    }
}
