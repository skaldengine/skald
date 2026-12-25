//! Slang-Shader übersetzen. Das Ergebnis liegt unter dem Fingerabdruck seines Quelltexts im Cache.
use super::{OWN, PipeDesc, Pipelines, ShaderPaths, needs::reads_without_format};
use anyhow::{Context, Result, anyhow, ensure};
use ash::vk;
use rayon::prelude::*;
use std::{
    collections::{BTreeSet, HashMap},
    hash::{Hash, Hasher},
    io::Cursor,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU32, Ordering},
};

impl Pipelines {
    /// Quelltext eines Shaders
    pub fn text(&self, file: &str) -> Result<String> {
        self.make.paths.text(file)
    }
    /// Übersetzte Shader zum jetzigen Stand, zum Ausliefern
    pub fn files(&self) -> Result<Vec<PathBuf>> {
        self.make.paths.ship(&self.descs)
    }
}
impl ShaderPaths {
    /// Alles, was diese Pipelines lesen werden, auch die noch nie gebauten. Was fehlt, wird hier übersetzt: Wo das
    /// fertige Spiel läuft, kann das niemand mehr
    pub(super) fn ship(&self, all: &[PipeDesc]) -> Result<Vec<PathBuf>> {
        let mut v = BTreeSet::new();
        for d in all.iter().filter(|d| !self.gone(d.file)) {
            for (e, stage) in &d.entries {
                let file = self.real(d.file, e);
                let out = self.spv(file, e, self.source_hash(file)?);
                if !skald_files::exists(&out) {
                    self.compile(file, e, *stage, &out)?;
                }
                v.insert(out);
            }
        }
        Ok(v.into_iter().collect())
    }
    /// Eine Datei des Spiels heißt `own/…`, siehe `own.rs`
    fn find(&self, file: &str) -> PathBuf {
        match file.strip_prefix(OWN) {
            Some(n) => self.own.files.get(n).cloned().unwrap_or_else(|| self.src.join(n)),
            None => self.src.join(file),
        }
    }
    pub(super) fn text(&self, file: &str) -> Result<String> {
        if let Some(t) = self.own.made.get(file) {
            return Ok(t.clone());
        }
        let name = file.strip_prefix(OWN).unwrap_or(file);
        skald_files::read_to_string(self.find(file)).with_context(|| format!("shaders/{name} is missing"))
    }
    /// Alle Shader übersetzen, ohne Grafikkarte. Rückgabe: wie viele es sind
    pub fn compile_all(&self) -> Result<usize> {
        let all: Vec<PathBuf> =
            skald_files::list(&self.src).into_iter().filter(|f| f.extension().is_some_and(|e| e == "slang")).collect();
        let n = all.par_iter().map(|f| {
            let file = f.file_name().unwrap_or_default().to_string_lossy();
            let (list, hash) = (entries(&skald_files::read_to_string(f)?), self.source_hash(&file)?);
            list.par_iter().try_for_each(|(stage, e)| self.code(&file, e, *stage, hash).map(|_| ()))?;
            Ok(list.len())
        });
        n.sum()
    }
    pub(super) fn source_hash(&self, file: &str) -> Result<u64> {
        let mut seen = BTreeSet::new();
        let mut stack = vec![file.to_string()];
        let mut h = std::hash::DefaultHasher::new();
        while let Some(f) = stack.pop() {
            if !seen.insert(f.clone()) {
                continue;
            }
            let src = self.text(&f)?;
            src.hash(&mut h);
            for l in src.lines() {
                if let Some(n) = included(l).filter(|_| f.starts_with(OWN)) {
                    let name = f.trim_start_matches(OWN);
                    skald_files::check_name(n).with_context(|| format!("shaders/{name}: {}", l.trim()))?;
                }
                if let Some(r) = l.trim().strip_prefix("#include \"") {
                    let r = r.trim_end_matches('"');
                    // Eine Datei des Spiels bindet zuerst andere des Spiels ein, dann die der Engine
                    let mine = f.starts_with(OWN) && self.own.files.contains_key(r);
                    stack.push(if mine { format!("{OWN}{r}") } else { r.to_string() });
                }
            }
        }
        Ok(h.finish() | 1)
    }

    /// Ein mitgelieferter Shader, sonst der Ort im Cache
    pub(super) fn spv(&self, file: &str, entry: &str, hash: u64) -> PathBuf {
        let name = format!("{}_{entry}_{hash:016x}.spv", file.trim_end_matches(".slang").replace('/', "_"));
        let ready = self.ready.join(&name);
        if skald_files::exists(&ready) { ready } else { self.spirv.join(name) }
    }
    /// Woran sich ablesen lässt, wie lange diese Pipeline ungefähr dauert: die Länge ihrer übersetzten Shader. Fehlt einer,
    /// muss er erst durch den Übersetzer, und das dauert am längsten
    pub(super) fn weight(&self, d: &PipeDesc, hash: &HashMap<String, u64>) -> u64 {
        let one = |(e, _): &(&str, vk::ShaderStageFlags)| {
            let file = self.real(d.file, e);
            skald_files::size(self.spv(file, e, hash[file])).unwrap_or(1 << 32)
        };
        d.entries.iter().map(one).sum()
    }
    /// Übersetzter Shader, aus dem Cache oder frisch.
    pub(super) fn code(&self, file: &str, entry: &str, stage: vk::ShaderStageFlags, hash: u64) -> Result<Vec<u32>> {
        let out = self.spv(file, entry, hash);
        if !skald_files::exists(&out) {
            self.compile(file, entry, stage, &out)?;
        }
        Ok(ash::util::read_spv(&mut Cursor::new(skald_files::read(out)?))?)
    }
    fn compile(&self, file: &str, entry: &str, stage: vk::ShaderStageFlags, out: &Path) -> Result<()> {
        ensure!(
            !skald_files::finished(),
            "This game was built without its shader {file} [{entry}]. Build it again with skald build."
        );
        let st = STAGES.iter().find(|s| s.1 == stage).map_or("fragment", |s| s.0);
        std::fs::create_dir_all(&self.spirv)?;
        // Zwei Pipelines können denselben Eintrag gleichzeitig übersetzen, jede schreibt in ihre eigene Datei
        static NR: AtomicU32 = AtomicU32::new(0);
        let tmp = out.with_extension(format!("{}-{}.tmp", std::process::id(), NR.fetch_add(1, Ordering::Relaxed)));
        let made = self.own.made.contains_key(file).then(|| self.unpack()).transpose()?;
        let r = Command::new(&self.slangc)
            .arg(made.map_or_else(|| self.find(file), |d| d.join(file)))
            .args(["-entry", entry, "-stage", st, "-target", "spirv", "-profile", "spirv_1_6", "-O2"])
            .args(["-matrix-layout-column-major", "-fvk-use-scalar-layout", "-fvk-use-entrypoint-name"])
            .args(["-default-image-format-unknown", "-warnings-disable", "39001,41012,39029,30856,41017"])
            .arg("-I")
            .arg(&self.src)
            .arg("-o")
            .arg(&tmp)
            .output()
            .with_context(|| {
                format!(
                    "The shader compiler slangc could not be started ({}).\n\
                         It belongs into tools/slang of the engine: unpack Skald again, or in its repository run \
                         scripts/setup.ps1 (Windows) or scripts/setup.sh (Linux).\n\
                         To use your own slangc, set the environment variable SKALD_SLANGC.",
                    self.slangc.display()
                )
            })?;
        if !r.status.success() {
            return Err(anyhow!(
                "{file} [{entry}]\n{}{}",
                String::from_utf8_lossy(&r.stdout),
                String::from_utf8_lossy(&r.stderr)
            ));
        }
        if reads_without_format(&std::fs::read(&tmp)?) {
            std::fs::remove_file(&tmp).ok();
            return Err(anyhow!(
                "{file} [{entry}]\nIt reads a storage image without stating its format, which older graphics cards \
                 cannot do. Declare the image as WTexture2D and read it with rw_load()."
            ));
        }
        if let Err(e) = std::fs::rename(&tmp, out) {
            std::fs::remove_file(&tmp).ok();
            ensure!(out.exists(), "{} could not be written: {e}", out.display());
        }
        Ok(())
    }
}
fn included(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let rest = match line.strip_prefix('#') {
        Some(l) => l.trim_start().strip_prefix("include")?,
        None => ["import", "__import", "__include"].iter().find_map(|k| line.strip_prefix(k))?,
    };
    let rest = rest.trim_start();
    let end = if rest.starts_with('<') { '>' } else { '"' };
    rest.strip_prefix(['"', '<'])?.split(end).next()
}
/// Was in einem Shader mit `[shader("…")]` beginnt: Stufe und Name
pub(super) fn entries(src: &str) -> Vec<(vk::ShaderStageFlags, String)> {
    let name = |t: &str| {
        // Der Name steht vor der ersten Klammer, die nicht zu einem Attribut gehört
        let mut rest = t;
        while let Some(r) = rest.trim_start().strip_prefix('[') {
            rest = r.split_once(']')?.1;
        }
        Some(rest.split_once('(')?.0.split_whitespace().last()?.to_string())
    };
    let one = |t: &str| {
        let (stage, rest) = t.split_once("\")]")?;
        Some((STAGES.iter().find(|s| s.0 == stage)?.1, name(rest)?))
    };
    src.split("[shader(\"").skip(1).filter_map(one).collect()
}
const STAGES: [(&str, vk::ShaderStageFlags); 9] = [
    ("compute", vk::ShaderStageFlags::COMPUTE),
    ("mesh", vk::ShaderStageFlags::MESH_EXT),
    ("amplification", vk::ShaderStageFlags::TASK_EXT),
    ("vertex", vk::ShaderStageFlags::VERTEX),
    ("raygeneration", vk::ShaderStageFlags::RAYGEN_KHR),
    ("miss", vk::ShaderStageFlags::MISS_KHR),
    ("closesthit", vk::ShaderStageFlags::CLOSEST_HIT_KHR),
    ("anyhit", vk::ShaderStageFlags::ANY_HIT_KHR),
    ("fragment", vk::ShaderStageFlags::FRAGMENT),
];

#[test]
fn included_files_are_found_in_every_spelling() {
    for l in
        ["#include \"a/b.slang\"", "  #  include <a/b.slang> // x", "import \"a/b.slang\";", "__include \"a/b.slang\";"]
    {
        assert_eq!(included(l), Some("a/b.slang"), "{l}");
    }
    for l in ["float a = importance;", "import noise;", "// #include \"a.slang\"", "#define A \"b\"", ""] {
        assert_eq!(included(l), None, "{l}");
    }
}
#[test]
fn entries_are_found_behind_their_attributes() {
    let src = "// x\n[shader(\"compute\")]\n[numthreads(8, 8, 1)]\nvoid first(uint3 id: SV_X) { a[0](1); }\n\
               [shader(\"mesh\")] [outputtopology(\"triangle\")] [numthreads(64, 1, 1)]\nvoid second(\nuint g) {}";
    let v = entries(src);
    assert_eq!(v[0], (vk::ShaderStageFlags::COMPUTE, "first".into()));
    assert_eq!(v[1], (vk::ShaderStageFlags::MESH_EXT, "second".into()));
}
