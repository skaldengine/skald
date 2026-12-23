//! Die Eingaben dieses Laufs, alle paar Sekunden an eine Datei angehängt. Nach einem Absturz liegt dort alles bis
//! kurz davor, egal wie das Programm endete.
use skald_core::script::Game;
use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::{Sender, channel},
    },
    time::{Duration, Instant},
};

/// So viel Spielzeit fehlt nach einem Absturz höchstens
const EVERY: Duration = Duration::from_secs(1);

/// Schreibt dieser Lauf mit? Sonst stammt die Datei von einem anderen
static RUNS: AtomicBool = AtomicBool::new(false);

/// Die Aufzeichnung dieses Laufs, falls es eine gibt
pub fn now(dir: &Path) -> Option<PathBuf> {
    RUNS.load(Relaxed).then(|| file(dir))
}
fn file(dir: &Path) -> PathBuf {
    dir.join("running.replay")
}

/// Was der Schreiber tun soll
enum Page {
    Fresh(String),
    More(String),
}
pub struct Trail {
    to: Sender<Page>,
    /// Bis zu diesem Bild steht alles in der Datei
    written: usize,
    /// Kennzeichen der Aufzeichnung: Kopf und Zahl der Texte
    head: String,
    last: Instant,
}
impl Trail {
    pub fn new(dir: &Path) -> Self {
        let (to, rx) = channel::<Page>();
        let p = file(dir);
        let write = move || {
            let mut f: Option<File> = None;
            for page in rx {
                let text = match page {
                    Page::Fresh(t) => {
                        p.parent().map(std::fs::create_dir_all);
                        f = File::create(&p).ok();
                        t
                    }
                    Page::More(t) => t,
                };
                if let Some(f) = &mut f {
                    f.write_all(text.as_bytes()).ok();
                }
            }
        };
        std::thread::Builder::new().name("trail".into()).spawn(write).ok();
        RUNS.store(true, Relaxed);
        Self { to, written: 0, head: String::new(), last: Instant::now() }
    }
    /// Einmal je Bild
    pub fn follow(&mut self, g: &Game) {
        if self.last.elapsed() < EVERY {
            return;
        }
        self.last = Instant::now();
        let r = &g.replay;
        let (now, head) = (r.frames.len(), r.head());
        // Zurückgespult oder neu begonnen: Das Alte gilt nicht mehr
        let page = if head != self.head || now < self.written {
            self.head = head;
            Page::Fresh(self.head.clone() + &r.lines(0, now))
        } else {
            Page::More(r.lines(self.written, now))
        };
        self.written = now;
        self.to.send(page).ok();
    }
}

/// Nur für die Prüfung: Stückweise geschrieben ist dasselbe wie am Stück
#[cfg(test)]
mod tests {
    use skald_core::input::{Input, Replay};
    #[test]
    fn pieces_make_the_whole() {
        let i = |dt| Input { dt, ..Default::default() };
        let r = Replay {
            seed: 7,
            scene: "x".into(),
            evals: vec![(0, "a()".into()), (2, "b()".into())],
            frames: vec![i(0.1), i(0.1), i(0.1), i(0.2)],
            ..Default::default()
        };
        let p = std::env::temp_dir().join(format!("skald_trail_{}.replay", std::process::id()));
        std::fs::write(&p, r.head() + &r.lines(0, 1) + &r.lines(1, 3) + &r.lines(3, 4)).unwrap();
        let b = Replay::load(&p, &r.actions).unwrap();
        std::fs::remove_file(&p).ok();
        assert_eq!((b.evals, b.frames), (r.evals, r.frames));
    }
}
