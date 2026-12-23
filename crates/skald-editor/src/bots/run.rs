//! Einen Testspieler in einem eigenen Prozess spielen lassen: `skald test <name>`. Einer nach dem anderen, denn jeder
//! hält seine Szene im Speicher.
use egui::Context;
use serde::{Deserialize, Serialize};
use std::{
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread::JoinHandle,
    time::Instant,
};

/// Alle Dateien und Szenen prüfen statt eines Testspielers
pub const CHECK: &str = "";

/// Was zuletzt herauskam
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Verdict {
    pub ok: bool,
    pub text: String,
    /// Spielzeit und echte Zeit in Sekunden
    pub game: f32,
    pub took: f32,
    /// Sekunden seit 1970
    pub at: u64,
}
pub struct Running {
    pub name: String,
    pub since: Instant,
    child: Child,
    out: Option<JoinHandle<String>>,
}
impl Running {
    /// `ctx` wird geweckt, sobald der Prozess fertig ist
    pub fn start(root: &Path, game: &str, name: &str, ctx: &Context) -> anyhow::Result<Self> {
        let mut c = Command::new(program()?);
        c.current_dir(root).args(["--game", game]);
        if name == CHECK {
            c.arg("check")
        } else {
            c.args(["test", name, "--jobs", "1"])
        };
        c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        quiet(&mut c);
        let mut child = c.spawn()?;
        let (mut o, mut e) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
        let ctx = ctx.clone();
        // Beide Ausgaben zugleich lesen, sonst bleibt der Prozess an der vollen stehen
        let err = std::thread::spawn(move || text(&mut e));
        let out = std::thread::spawn(move || {
            let t = text(&mut o);
            let e = err.join().unwrap_or_default();
            ctx.request_repaint();
            if t.trim().is_empty() { e } else { t }
        });
        Ok(Self { name: name.into(), since: Instant::now(), child, out: Some(out) })
    }
    /// Urteil, sobald es eines gibt
    pub fn done(&mut self) -> Option<Verdict> {
        let out = self.out.take_if(|o| o.is_finished())?.join().unwrap_or_default();
        let good = self.child.wait().is_ok_and(|s| s.success());
        let took = self.since.elapsed().as_secs_f32();
        Some(if self.name == CHECK { checked(&out, good, took) } else { judged(&out, good, took) })
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
fn text(r: &mut impl Read) -> String {
    let mut b = vec![];
    let _ = r.read_to_end(&mut b);
    String::from_utf8_lossy(&b).into_owned()
}
fn program() -> std::io::Result<PathBuf> {
    std::env::current_exe()
}
#[cfg(windows)]
fn quiet(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    // Kein eigenes Fenster, und der Editor geht vor
    c.creation_flags(0x0800_0000 | 0x0000_4000);
}
#[cfg(not(windows))]
fn quiet(_: &mut Command) {}
fn now() -> u64 {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    t.map_or(0, |t| t.as_secs())
}
/// `OK      walk     12.0 s game time in   3.1 s   at the crystal`
fn judged(out: &str, good: bool, took: f32) -> Verdict {
    let at = out.find(" s game time in ");
    let line = at.map_or(out, |k| &out[out[..k].rfind('\n').map_or(0, |n| n + 1)..]);
    let mut v = Verdict { ok: good, text: line.trim().into(), game: 0.0, took, at: now() };
    if let Some((a, b)) = line.split_once(" s game time in ") {
        v.game = a.split_whitespace().last().and_then(|n| n.parse().ok()).unwrap_or(0.0);
        let (secs, rest) = b.split_once(" s ").unwrap_or((b, ""));
        v.took = secs.trim().parse().unwrap_or(took);
        v.text = rest.trim().into();
    }
    v
}
fn checked(out: &str, good: bool, took: f32) -> Verdict {
    Verdict { ok: good, text: out.trim().into(), game: 0.0, took, at: now() }
}
pub fn seen(ok: bool, text: &str, game: f32) -> Verdict {
    Verdict { ok, text: text.into(), game, took: game, at: now() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_line_of_skald_test_is_understood() {
        let t = "[INFO] x\nOK      walk                12.5 s game time in   3.1 s   at the crystal after 12 s\n";
        let v = judged(t, true, 9.0);
        assert_eq!((v.ok, v.game, v.took, &v.text[..]), (true, 12.5, 3.1, "at the crystal after 12 s"));
        let t =
            "FAILED  walk                 0.1 s game time in   0.2 s   no\n        Recording: skald replay load a\n";
        let v = judged(t, false, 9.0);
        assert!(!v.ok && v.text.starts_with("no") && v.text.contains("Recording"));
        // Es kam gar nicht so weit
        let v = judged("error: scenes/a.toml: unknown key", false, 2.0);
        assert_eq!((v.took, &v.text[..]), (2.0, "error: scenes/a.toml: unknown key"));
    }
}
