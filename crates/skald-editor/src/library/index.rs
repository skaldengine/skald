use egui::Context;
use notify::{EventKind, RecursiveMode, Watcher};
use skald_core::files::Workspace;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::{Duration, Instant, UNIX_EPOCH},
};

const CALM: Duration = Duration::from_millis(150);
const BLIND: Duration = Duration::from_secs(5);

#[derive(Clone, PartialEq, Debug)]
pub struct Row {
    pub path: String,
    pub bytes: u64,
    pub stamp: u64,
}
#[derive(Default, PartialEq, Debug)]
pub struct Folder {
    pub folders: Vec<String>,
    pub files: Vec<Row>,
}
pub type Listing = BTreeMap<String, Folder>;

#[derive(Default)]
pub struct Index {
    pub all: Arc<Listing>,
    pub round: u64,
    job: Option<JoinHandle<Listing>>,
    watch: Option<Watch>,
    begun: bool,
    stale: bool,
    noticed: Option<Instant>,
    read: Option<Instant>,
}
struct Watch {
    changed: Arc<AtomicBool>,
    _own: notify::RecommendedWatcher,
}
impl Index {
    pub fn again(&mut self) {
        self.stale = true;
    }
    pub fn busy(&self) -> bool {
        !self.begun || self.stale || self.job.is_some()
    }
    pub fn pump(&mut self, game: &Path, ctx: &Context) {
        if !std::mem::replace(&mut self.begun, true) {
            self.watch = watch(game, ctx.clone());
            self.stale = true;
        }
        let seen = match &self.watch {
            Some(w) => w.changed.swap(false, Ordering::Relaxed),
            None => {
                ctx.request_repaint_after(BLIND);
                self.read.is_some_and(|t| t.elapsed() > BLIND)
            }
        };
        if seen {
            (self.stale, self.noticed) = (true, Some(Instant::now()));
        }
        if let Some(j) = self.job.take_if(|j| j.is_finished()) {
            let new = j.join().unwrap_or_default();
            if *self.all != new {
                self.all = Arc::new(new);
                self.round += 1;
            }
            self.read = Some(Instant::now());
        }
        if !self.stale || self.job.is_some() {
            return;
        }
        if self.noticed.is_some_and(|t| t.elapsed() < CALM) {
            return ctx.request_repaint_after(CALM);
        }
        (self.stale, self.noticed) = (false, None);
        let (game, ctx) = (game.to_path_buf(), ctx.clone());
        let work = move || {
            let all = scan(&game);
            ctx.request_repaint();
            all
        };
        self.job = std::thread::Builder::new().name("files".into()).spawn(work).ok();
    }
    pub fn folder(&self, dir: &str) -> Option<&Folder> {
        self.all.get(dir)
    }
    pub fn has(&self, file: &str) -> bool {
        let dir = file.rsplit_once('/').map_or("", |f| f.0);
        let small = file.to_lowercase();
        self.folder(dir).is_some_and(|f| {
            let at = f.files.partition_point(|r| r.path.to_lowercase() < small);
            f.files[at..].iter().take_while(|r| r.path.to_lowercase() == small).any(|r| r.path == file)
        })
    }
}
fn watch(game: &Path, ctx: Context) -> Option<Watch> {
    let changed = Arc::new(AtomicBool::new(false));
    let real = game.canonicalize().unwrap_or_else(|_| game.into());
    let (flag, own) = (changed.clone(), [game.to_path_buf(), real]);
    let react = move |e: notify::Result<notify::Event>| {
        let Ok(e) = e else { return };
        let ours = |p: &PathBuf| own.iter().any(|g| Workspace::is_source(g, p));
        if !matches!(e.kind, EventKind::Access(_)) && (e.paths.is_empty() || e.paths.iter().any(ours)) {
            flag.store(true, Ordering::Relaxed);
            ctx.request_repaint();
        }
    };
    let watched = notify::recommended_watcher(react).and_then(|mut w| {
        w.watch(game, RecursiveMode::Recursive)?;
        Ok(w)
    });
    match watched {
        Ok(w) => Some(Watch { changed, _own: w }),
        Err(e) => {
            log::warn!("The files are looked through every few seconds, watching them does not work: {e}");
            None
        }
    }
}
fn scan(game: &Path) -> Listing {
    let mut all = Listing::new();
    let mut open = vec![String::new()];
    while let Some(dir) = open.pop() {
        let mut own = Folder::default();
        for e in std::fs::read_dir(game.join(&dir)).into_iter().flatten().flatten() {
            let Ok(name) = e.file_name().into_string() else { continue };
            if name.starts_with('.') || dir.is_empty() && !Workspace::is_source(game, &e.path()) {
                continue;
            }
            let path = if dir.is_empty() { name } else { format!("{dir}/{name}") };
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                own.folders.push(path);
            } else {
                let time = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
                own.files.push(Row { path, bytes: m.len(), stamp: time.map_or(0, |t| t.as_micros() as u64) });
            }
        }
        own.folders.sort_by_cached_key(|f| f.to_lowercase());
        own.files.sort_by_cached_key(|f| f.path.to_lowercase());
        open.extend(own.folders.iter().cloned());
        all.insert(dir, own);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ten_thousand_files_are_read_and_a_new_one_appears_by_itself() {
        let game = std::env::temp_dir().join(format!("skald-files-{}", std::process::id()));
        std::fs::remove_dir_all(&game).ok();
        for d in 0..20 {
            let dir = game.join(format!("models/set{d}"));
            std::fs::create_dir_all(&dir).unwrap();
            (0..500).for_each(|n| std::fs::write(dir.join(format!("Rock{n}.txt")), "").unwrap());
        }
        std::fs::create_dir_all(game.join("cache/x")).unwrap();
        let (ctx, mut index) = (Context::default(), Index::default());
        let mut until = |what: &dyn Fn(&Index) -> bool| {
            let begin = Instant::now();
            while !what(&index) {
                assert!(begin.elapsed() < Duration::from_secs(60), "Nothing appeared");
                index.pump(&game, &ctx);
                std::thread::sleep(Duration::from_millis(10));
            }
            index.round
        };
        let count = |i: &Index| i.all.values().map(|f| f.files.len()).sum::<usize>();
        let first = until(&|i| count(i) == 10_000);
        std::fs::create_dir_all(game.join("notes/deep")).unwrap();
        std::fs::write(game.join("notes/deep/todo.md"), "words").unwrap();
        let second = until(&|i| i.has("notes/deep/todo.md"));
        assert!(second > first);
        std::fs::rename(game.join("notes"), game.join("words")).unwrap();
        until(&|i| i.has("words/deep/todo.md") && i.folder("notes").is_none());
        assert!(index.folder("cache").is_none());
        assert_eq!(index.folder("").unwrap().folders, ["models", "words"]);
        std::fs::remove_dir_all(&game).ok();
    }
}
