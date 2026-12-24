//! Shader eines Spiels übersetzen, bevor sie gelten, und kaputte beiseitelegen: Beim Start von `skald dev` und des Editors
//! läuft das Spiel ohne sie, und an ihrer Stelle zeichnet die Engine, bis jemand die Datei behebt.
use super::{EFFECT, OwnShader, Shade, ShaderFile, Shelf, given::names, is_effect};
use anyhow::{Context, Result, anyhow, ensure};
use skald_gpu::{OWN, ShaderPaths};
use std::sync::Arc;

/// Diese Datei prüft alles, was ein Spiel für 3D mitbringt, mit einem einzigen kleinen Rechenschritt
pub(super) const CHECK: &str = "own_check.slang";

impl Shelf {
    /// Alles übersetzen, ohne Grafikkarte: Fehler nennen Datei und Zeile des Spiels
    pub fn prove(&self, paths: &ShaderPaths) -> Result<()> {
        self.sound()?;
        self.compile(paths)
    }
    /// Lesen und übersetzen, Kaputtes liegt danach beiseite. Dauert, solange der Übersetzer braucht: gehört auf einen Thread
    pub fn examined(files: &[ShaderFile], paths: &ShaderPaths) -> Self {
        let mut s = Self::load(files);
        s.sift(paths);
        s
    }
    /// Was beiseiteliegt, mit seiner Meldung. Fassungen heißen wie in [`OwnShader::name`]
    pub fn faults(&self) -> impl Iterator<Item = (&str, &str)> {
        self.faults.iter().map(|(n, why)| (n.as_str(), why.as_str()))
    }
    /// Ist jede Datei lesbar und keine beiseitegelegt?
    pub fn sound(&self) -> Result<()> {
        self.report(|_| true)
    }
    /// Dasselbe, aber wer schon in `old` kaputt war, zählt nicht: Er hält die anderen nicht auf
    pub fn newly(&self, old: &Self) -> Result<()> {
        self.report(|n| !old.is_broken(n))
    }
    fn report(&self, counts: impl Fn(&str) -> bool) -> Result<()> {
        let mut all: Vec<&str> = vec![];
        for (_, why) in self.faults.iter().filter(|f| counts(f.0)) {
            // Eine Datei, die mehrere einbinden, meldet sich bei jedem
            if !all.contains(&why.as_str()) {
                all.push(why);
            }
        }
        ensure!(all.is_empty(), "{}", all.join("\n"));
        Ok(())
    }
    /// Gibt es ihn, nur taugt er gerade nicht? Wer ihn nennt, hat keinen Fehler gemacht
    pub fn is_broken(&self, name: &str) -> bool {
        // Eine Datei, die niemand lesen kann, hat auch keine Fassungen mehr
        let whole = || name.split_once(':').is_some_and(|n| self.faults.contains_key(n.0) && self.find(name).is_none());
        self.faults.contains_key(name) || whole()
    }
    /// Textursätze, die dieser Shader mit diesen Werten braucht. Ist er kaputt, zählen alle Namen
    pub fn sets<'a>(&'a self, name: &str, s: &'a Shade) -> Vec<&'a String> {
        if self.is_broken(name) {
            return names(s).collect();
        }
        self.find(name).map_or(vec![], |f| f.1.sets(s).collect())
    }
    /// Dieser taugt nicht, `why` sagt warum. Zum Einbinden bleibt er da
    pub(super) fn set_aside(&mut self, name: &str, why: String) {
        self.shaders.retain(|s| s.name != name);
        let file = format!("{name}.slang");
        if self.sources.get(&file).is_some_and(|s| is_effect(&s.0)) {
            self.files.remove(&file);
        }
        self.faults.insert(name.into(), why);
    }
    /// Alle beiseitelegen, die sich nicht übersetzen lassen. Kostet nur dann mehr als [`Self::prove`], wenn es einen gibt
    pub(crate) fn sift(&mut self, paths: &ShaderPaths) {
        if self.compile(paths).is_ok() {
            return;
        }
        let alone = |all: &Self, shaders: Vec<OwnShader>| Self { shaders, ..all.clone() };
        for name in self.flat() {
            let one = alone(self, vec![]);
            if let Err(e) = one.with(paths).and_then(|p| one.compile_flat(&name, &p)) {
                self.set_aside(&name, format!("{e:#}"));
            }
        }
        for s in self.shaders.clone() {
            let name = s.name.clone();
            let part = s.parts().1.map_or_else(String::new, |v| format!("\n(in the variant '{v}')"));
            if let Err(e) = alone(self, vec![s]).compile_solid(paths) {
                self.set_aside(&name, format!("{e:#}{part}"));
            }
        }
        // Jeder für sich taugt, nur zusammen geht es nicht: Dann ist nicht zu sagen, an wem es liegt
        if let Err(e) = self.compile_solid(paths) {
            for s in self.shaders.clone() {
                self.set_aside(&s.name, format!("{e:#}"));
            }
        }
    }
    fn compile(&self, paths: &ShaderPaths) -> Result<()> {
        let flat = self.flat();
        if !flat.is_empty() {
            let paths = self.with(paths)?;
            flat.iter().try_for_each(|n| self.compile_flat(n, &paths))?;
        }
        self.compile_solid(paths)
    }
    /// Namen der Shader für Bilder in 2D
    fn flat(&self) -> Vec<String> {
        let all = self.sources.iter().filter(|(f, s)| is_effect(&s.0) && self.files.contains_key(*f));
        all.filter_map(|(f, _)| Some(f.strip_suffix(".slang")?.to_string())).collect()
    }
    fn with(&self, paths: &ShaderPaths) -> Result<ShaderPaths> {
        Ok(ShaderPaths { own: Arc::new(self.own()?), ..paths.clone() })
    }
    fn compile_flat(&self, name: &str, paths: &ShaderPaths) -> Result<()> {
        let file = format!("{name}.slang");
        let label = self.sources.get(&file).map_or(&file, |s| &s.1);
        paths.prove_as(&format!("{OWN}{file}"), &EFFECT).with_context(|| label.clone())
    }
    fn compile_solid(&self, paths: &ShaderPaths) -> Result<()> {
        if !self.is_solid() {
            return Ok(());
        }
        self.with(paths)?.prove(CHECK).map_err(|e| {
            let text = format!("{e:#}");
            // Gemeint ist die Datei des Spiels, nicht der Schritt, der sie prüft
            let bare = text.strip_prefix(CHECK).and_then(|t| t.split_once("]\n")).map_or(&*text, |t| t.1);
            anyhow!("{}", bare.trim())
        })
    }
}
