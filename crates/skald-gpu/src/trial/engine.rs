use super::{Ended, How, change::Change, child_for, empty, kinds::kind_of};
use crate::pipeline::order::types_first;
use anyhow::{Context, Result, ensure};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

pub const KEPT: &str = "spirv-that-works";
const LONGEST: Duration = Duration::from_secs(60);
const WINDOW: Duration = Duration::from_secs(10);
const PROGRAM: &str = if cfg!(windows) { "skald.exe" } else { "skald" };

#[derive(Clone, Copy, PartialEq)]
pub enum Go {
    Shot,
    Edit,
    Test,
    Play,
    Fixed,
}
impl Go {
    pub const ALL: [Go; 5] = [Go::Shot, Go::Edit, Go::Test, Go::Play, Go::Fixed];

    pub fn name(self) -> &'static str {
        match self {
            Go::Shot => "a picture of the game, without a window",
            Go::Edit => "the editor, without a window",
            Go::Test => "the editor plays the game, without a window",
            Go::Play => "the game in a window for some seconds",
            Go::Fixed => "the game in a window, quality low from the beginning",
        }
    }
    pub fn window(self) -> bool {
        matches!(self, Go::Play | Go::Fixed)
    }
}

pub struct Way {
    pub name: String,
    changes: Vec<Change>,
    files: HashMap<String, Vec<u32>>,
}
impl Way {
    pub fn of(changes: &[Change]) -> Self {
        let name = changes.iter().map(|c| c.name()).collect::<Vec<_>>().join(", ");
        Self { name, changes: changes.into(), files: HashMap::new() }
    }
    fn more(home: &Path) -> Vec<Self> {
        let mut all: Vec<PathBuf> =
            fs::read_dir(home.join("ways")).into_iter().flatten().flatten().map(|d| d.path()).collect();
        all.sort();
        let files = |d: &Path| {
            let all = fs::read_dir(d).into_iter().flatten().flatten().map(|f| f.path());
            all.filter_map(|f| Some((f.file_stem()?.to_str()?.to_string(), code(&f).ok()?))).collect()
        };
        let name = |d: &Path| d.file_name().unwrap_or_default().to_string_lossy().into_owned();
        all.iter().map(|d| Self { name: name(d), changes: vec![], files: files(d) }).collect()
    }
}
struct Shader {
    file: PathBuf,
    kind: usize,
    code: Vec<u32>,
}
impl Shader {
    fn like(&self, w: &Way) -> Vec<u32> {
        let stem = self.file.file_stem().unwrap_or_default().to_string_lossy();
        let other = stem.rsplit_once('_').and_then(|(name, _)| w.files.get(name));
        w.changes.iter().fold(other.unwrap_or(&self.code).clone(), |old, c| c.of(&old).unwrap_or(old))
    }
}

pub struct Engine {
    program: PathBuf,
    home: PathBuf,
    dir: PathBuf,
    shaders: Vec<Shader>,
    pub ways: Vec<Way>,
}
impl Engine {
    pub fn new(home: &Path) -> Result<Self> {
        let program = home.join(PROGRAM);
        ensure!(program.is_file(), "there is no {PROGRAM} beside this program");
        let dir = std::env::temp_dir().join(format!("skald-try-{}", std::process::id()));
        let engine = dir.join("engine");
        for part in ["shaders", "assets", "spirv"] {
            copy(&home.join(part), &engine.join(part)).with_context(|| format!("the folder {part} of Skald"))?;
        }
        fs::create_dir_all(dir.join("notes"))?;
        fs::write(dir.join("edit.json"), r#"[{"wait":20}]"#)?;
        fs::write(dir.join("test.json"), r#"[{"wait":10},{"key":"F5"},{"wait":90}]"#)?;
        let mut shaders = vec![];
        for f in fs::read_dir(engine.join("spirv"))? {
            let file = f?.path();
            let code = code(&file)?;
            fs::write(&file, bytemuck::cast_slice(&code))?;
            if let Some(kind) = kind_of(&file.file_name().unwrap_or_default().to_string_lossy()) {
                shaders.push(Shader { file, kind, code });
            }
        }
        let me = Self { program, home: home.into(), dir, shaders, ways: Way::more(home) };
        let made = child_for(me.call(&["new", "trial", "--kind", "platformer2d"]), LONGEST)?;
        ensure!(me.dir.join("trial/game.toml").is_file(), "no game could be made: {}", made.lines.join(" "));
        Ok(me)
    }
    pub fn dress(&self, real: &dyn Fn(usize) -> bool, way: &Way) -> Result<()> {
        for s in &self.shaders {
            let new = match real(s.kind) {
                true => s.like(way),
                false => empty::empty(&s.code).context("a shader could not be read")?,
            };
            fs::write(&s.file, bytemuck::cast_slice(&new))?;
        }
        Ok(())
    }
    pub fn keep(&self, way: &Way) -> Result<()> {
        self.dress(&|_| true, way)?;
        copy(&self.dir.join("engine/spirv"), &self.home.join(KEPT))
    }
    fn call(&self, words: &[&str]) -> Command {
        let mut c = Command::new(&self.program);
        c.args(words).current_dir(&self.dir).env("SKALD_HOME", self.dir.join("engine"));
        c.env("APPDATA", self.dir.join("notes")).env("SKALD_STEPS", "1").env_remove("SKALD_AS");
        c
    }
    pub fn start(&self, what: Go) -> Result<Ended> {
        for old in ["trial/cache", "notes"] {
            fs::remove_dir_all(self.dir.join(old)).ok();
        }
        let more: &[&str] = match what {
            Go::Shot => &["shot", "--frames", "8", "--size", "1280x720", "-o", "picture.png"],
            Go::Edit => &["edit", "--script", "edit.json", "--shot", "picture.png"],
            Go::Test => &["edit", "--script", "test.json", "--shot", "picture.png", "--mute"],
            Go::Play => &["play", "--mute"],
            Go::Fixed => &["play", "--mute", "--set", "graphics.preset=low"],
        };
        let longest = if what.window() { WINDOW } else { LONGEST };
        let mut e = child_for(self.call(&[&["--game", "trial", "--validate"], more].concat()), longest)?;
        if what.window() && e.how == How::Slow {
            e.how = How::Fine;
        }
        e.lines.iter_mut().for_each(|l| *l = without_folders(l));
        if let Some(from) = e.lines.iter().position(|l| l.starts_with("Error")) {
            let text = e.lines[from..].join(" ");
            e.lines.push(format!("error {}", text.chars().take(500).collect::<String>()));
        }
        Ok(e)
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).ok();
    }
}

fn code(file: &Path) -> Result<Vec<u32>> {
    Ok(types_first(ash::util::read_spv(&mut std::io::Cursor::new(fs::read(file)?))?))
}
fn copy(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for f in fs::read_dir(from)? {
        let f = f?;
        let goal = to.join(f.file_name());
        if f.file_type()?.is_dir() {
            copy(&f.path(), &goal)?;
        } else {
            fs::copy(f.path(), goal)?;
        }
    }
    Ok(())
}
fn without_folders(line: &str) -> String {
    let is = |w: &str| w.contains(":\\") || w.contains(":/") || w.contains("\\\\");
    match line.split(' ').position(is) {
        Some(at) => line.split(' ').take(at).chain(["(a folder)"]).collect::<Vec<_>>().join(" "),
        None => line.into(),
    }
}

#[test]
fn folders_and_what_follows_them_stay_out_of_the_report() {
    assert_eq!(without_folders("Error: no file C:\\Users\\A B\\x here"), "Error: no file (a folder)");
    assert_eq!(without_folders("light 0.1 | glow 0.2"), "light 0.1 | glow 0.2");
}
