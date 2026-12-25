use anyhow::{Context, Result};
use serde::{Serialize, de::DeserializeOwned};
use std::{path::Path, process::Command};

pub fn write(p: &Path, b: &[u8]) -> Result<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("tmp");
    let done = std::fs::write(&tmp, b).and_then(|_| skald_files::replace(&tmp, p));
    done.inspect_err(|_| drop(std::fs::remove_file(&tmp))).with_context(|| format!("{} cannot be written", p.display()))
}
pub fn read_toml<T: DeserializeOwned + Default>(p: &Path) -> (T, String) {
    let text = std::fs::read_to_string(p).unwrap_or_default();
    let own = toml::from_str(&text).unwrap_or_else(|e| {
        let kept = p.with_extension("broken.toml");
        log::warn!("{} has an error and does not count, a copy is in {}: {e}", p.display(), kept.display());
        let _ = std::fs::copy(p, kept);
        T::default()
    });
    (own, text)
}
pub fn write_json(p: &Path, v: &impl Serialize) -> Result<()> {
    write(p, &serde_json::to_vec_pretty(v)?)
}
pub fn read_json<T: DeserializeOwned + Default>(p: &Path) -> T {
    std::fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
pub fn size_text(b: u64) -> String {
    match b {
        0..1024 => format!("{b} bytes"),
        1024..1_048_576 => format!("{:.0} KB", b as f64 / 1024.0),
        _ => format!("{:.1} MB", b as f64 / 1_048_576.0),
    }
}
impl crate::Editor {
    pub fn show_file(&mut self, file: &str) -> bool {
        if file.starts_with("cutscenes/") {
            self.open_cut(file);
            return true;
        }
        if let Some(n) = file.strip_prefix("effects/").and_then(|f| f.strip_suffix(".toml")) {
            self.open_effect(n);
            return true;
        }
        self.open_story(file)
            || self.open_moves(file)
            || self.open_clips(file)
            || self.open_script(file, None)
            || self.open_shader(file, None)
            || self.open_data(file)
    }
    pub fn open_file(&mut self, at: &str) {
        let (file, line) = match at.rsplit_once(':').filter(|(_, n)| n.parse::<u32>().is_ok()) {
            Some((f, n)) => (f, n),
            None => (at, "1"),
        };
        let p = self.root.game(&self.game).join(file);
        let p = if p.is_file() { p } else { self.root.join(file) };
        if !p.is_file() {
            return self.toasts.add(crate::toast::Tone::Bad, format!("{file} does not exist"));
        }
        let path = p.to_string_lossy();
        let mut words =
            self.prefs.opener.split_whitespace().map(|w| w.replace("{file}", &path).replace("{line}", line));
        let own = words.next().and_then(|p| start(&p, words.collect()));
        if own.is_none() {
            self.show_path(&p);
        }
    }
    pub fn show_path(&mut self, p: &Path) {
        let sys = match std::env::consts::OS {
            "windows" => "explorer",
            "macos" => "open",
            _ => "xdg-open",
        };
        let path = native(&p.to_string_lossy());
        if start(sys, vec![path.clone()]).is_none() {
            self.toasts.add(crate::toast::Tone::Bad, format!("No program opens {path}"));
        }
    }
}
fn native(path: &str) -> String {
    if cfg!(windows) { path.replace('/', "\\") } else { path.into() }
}
fn start(program: &str, args: Vec<String>) -> Option<()> {
    let names = if cfg!(windows) { vec![format!("{program}.cmd"), program.into()] } else { vec![program.to_string()] };
    let mut child = names.iter().find_map(|n| Command::new(n).args(&args).spawn().ok())?;
    std::thread::spawn(move || drop(child.wait()));
    Some(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_explorer_gets_a_path_it_understands() {
        let p = super::native("C:\\Müller\\my game\\scripts/start.luau");
        assert_eq!(p.contains('/'), !cfg!(windows), "{p}");
    }
}
