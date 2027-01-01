use skald_gpu::{Work, at_work};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const PULSE: &str = "at_work.txt";
const PATIENCE: Duration = Duration::from_secs(300);
const STOOD: &str = "This is where it stood. A shader that is only being added or stored was made without trouble and need \
                     not be to blame, its turn came by chance";

fn written(w: &Work) -> String {
    let now = w.now.iter().map(|(what, s)| format!("{s:.0}\t{what}\n"));
    std::iter::once(format!("{}\n", w.done)).chain(now).collect()
}
pub fn beat(dir: &Path) {
    let (file, new) = (dir.join(PULSE), dir.join("at_work.new"));
    let work = move || {
        loop {
            if std::fs::write(&new, written(&at_work())).is_ok() {
                std::fs::rename(&new, &file).ok();
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    };
    std::thread::Builder::new().name("pulse".into()).spawn(work).map(drop).ok();
}

pub struct Pulse {
    files: [PathBuf; 2],
    beat: PathBuf,
    last: (u64, [u64; 2]),
    since: Instant,
}
impl Pulse {
    pub fn of(dir: &Path, grows: [&str; 2]) -> Self {
        let beat = dir.join(PULSE);
        std::fs::remove_file(&beat).ok();
        Self { files: grows.map(|f| dir.join(f)), beat, last: Default::default(), since: Instant::now() }
    }
    fn text(&self) -> String {
        std::fs::read_to_string(&self.beat).unwrap_or_default()
    }
    pub fn is_still(&mut self) -> bool {
        let size = |p: &PathBuf| std::fs::metadata(p).map_or(0, |m| m.len());
        let done = self.text().lines().next().and_then(|l| l.parse().ok()).unwrap_or(self.last.0);
        let now = (done, self.files.each_ref().map(size));
        if now != self.last {
            (self.last, self.since) = (now, Instant::now());
        }
        self.since.elapsed() > PATIENCE
    }
    pub fn stuck(&self) -> String {
        stuck(&self.text(), PATIENCE)
    }
    pub fn busy(&self) -> String {
        doing(&self.text()).map_or_else(String::new, |w| format!(". The graphics driver was still {w}"))
    }
}
fn doing(text: &str) -> Option<String> {
    let all = text.lines().skip(1).filter_map(|l| l.split_once('\t'));
    let all: Vec<_> = all.map(|(s, what)| format!("{what} ({s} s)")).collect();
    (!all.is_empty()).then(|| all.join(", "))
}
fn stuck(text: &str, after: Duration) -> String {
    let why = match doing(text) {
        Some(w) => format!("The graphics driver was still {w}. {STOOD}"),
        None => "No shader was being made, so the graphics card or the game itself did not go on".into(),
    };
    format!("stopped, because nothing new happened for {} minutes. {why}", after.as_secs() / 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_that_hangs_names_what_the_driver_was_doing() {
        let w = Work { done: 199, now: vec![("making a.slang [light]".into(), 301.4), ("storing b".into(), 3.0)] };
        let text = written(&w);
        assert_eq!(text, "199\n301\tmaking a.slang [light]\n3\tstoring b\n");
        let say = stuck(&text, PATIENCE);
        assert!(say.contains("for 5 minutes. The graphics driver was still making a.slang [light] (301 s), storing b"));
        assert!(say.ends_with("its turn came by chance"), "{say}");
        for empty in ["", "200\n"] {
            assert!(
                stuck(empty, PATIENCE).contains("No shader was being made") && !stuck(empty, PATIENCE).contains(STOOD)
            );
        }
    }
    #[test]
    fn whatever_grows_is_a_sign_of_life() {
        let dir = std::env::temp_dir().join(format!("skald_pulse_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = Pulse::of(&dir, ["pictures", "said"]);
        let old = Instant::now().checked_sub(PATIENCE * 2).unwrap_or_else(Instant::now);
        let lives = |p: &mut Pulse| {
            p.since = old;
            p.is_still();
            p.since != old
        };
        assert!(!lives(&mut p), "nothing is there yet");
        for (file, text) in [(PULSE, "1\n"), ("said", "x"), ("pictures", "x"), (PULSE, "2\n0\tmaking a\n")] {
            std::fs::write(dir.join(file), text).unwrap();
            assert!(lives(&mut p), "{file}");
            assert!(!lives(&mut p), "{file}: the same once more is nothing new");
        }
        std::fs::write(dir.join(PULSE), "2\n9\tmaking a\n").unwrap();
        assert!(!lives(&mut p), "it only takes longer");
        std::fs::remove_dir_all(&dir).ok();
    }
}
