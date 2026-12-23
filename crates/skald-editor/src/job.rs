//! Dasselbe Programm noch einmal als eigener Prozess: Testspieler, Prüfungen, Filme. Der Editor läuft weiter.
use egui::Context;
use std::{
    io::{BufRead, BufReader, Read},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread::JoinHandle,
    time::Instant,
};

pub struct Job {
    pub since: Instant,
    /// Was am Ende auf der Fehlerausgabe stand
    pub err: String,
    child: Child,
    out: Option<JoinHandle<(String, String)>>,
    line: Arc<Mutex<String>>,
}
impl Job {
    /// `skald --game <game> <args>`. `ctx` wird bei jeder Zeile der Ausgabe geweckt und am Ende
    pub fn start(root: &Path, game: &str, args: &[&str], ctx: &Context) -> anyhow::Result<Self> {
        let mut c = Command::new(std::env::current_exe()?);
        c.current_dir(root).args(["--game", game]).args(args);
        c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        quiet(&mut c);
        let mut child = c.spawn()?;
        let (o, mut e) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
        // Beide Ausgaben zugleich lesen, sonst bleibt der Prozess an der vollen stehen
        let err = std::thread::spawn(move || {
            let mut b = vec![];
            let _ = e.read_to_end(&mut b);
            String::from_utf8_lossy(&b).into_owned()
        });
        let (ctx, line) = (ctx.clone(), Arc::new(Mutex::new(String::new())));
        let last = line.clone();
        let out = std::thread::spawn(move || {
            let mut all = String::new();
            for l in BufReader::new(o).split(b'\n').map_while(Result::ok) {
                let l = String::from_utf8_lossy(&l).trim_end().to_string();
                all = all + &l + "\n";
                *last.lock().unwrap() = l;
                ctx.request_repaint();
            }
            let e = err.join().unwrap_or_default();
            ctx.request_repaint();
            (all, e)
        });
        Ok(Self { since: Instant::now(), err: String::new(), child, out: Some(out), line })
    }
    /// Letzte Zeile der Ausgabe
    pub fn line(&self) -> String {
        self.line.lock().unwrap().clone()
    }
    /// Einmal am Ende: ob es gut ging, und die ganze Ausgabe. Gab es keine, dann die Fehler
    pub fn done(&mut self) -> Option<(bool, String)> {
        let (out, err) = self.out.take_if(|o| o.is_finished())?.join().unwrap_or_default();
        self.err = err;
        let out = if out.trim().is_empty() { self.err.clone() } else { out };
        Some((self.child.wait().is_ok_and(|s| s.success()), out))
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
#[cfg(windows)]
fn quiet(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    // Kein eigenes Fenster, und der Editor geht vor
    c.creation_flags(0x0800_0000 | 0x0000_4000);
}
#[cfg(not(windows))]
fn quiet(_: &mut Command) {}
