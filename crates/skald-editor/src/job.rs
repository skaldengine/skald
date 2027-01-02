use egui::Context;
use skald_core::files::Workspace;
use std::{
    ffi::OsStr,
    io::{BufRead, BufReader, Read},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    time::Instant,
};

pub struct Later<T>(Arc<Mutex<Option<T>>>);
impl<T: Default + Send + 'static> Later<T> {
    pub fn start(ctx: &Context, work: impl FnOnce() -> T + Send + 'static) -> Self {
        let (ctx, own) = (ctx.clone(), Arc::new(Mutex::new(None)));
        let place = own.clone();
        std::thread::spawn(move || {
            let made = work();
            *place.lock().unwrap() = Some(made);
            drop(place);
            ctx.request_repaint();
        });
        Self(own)
    }
    pub fn take(&self) -> Option<T> {
        let ended = Arc::strong_count(&self.0) == 1;
        self.0.lock().unwrap().take().or_else(|| ended.then(T::default))
    }
}

pub struct Job {
    pub since: Instant,
    pub err: String,
    child: Child,
    out: Later<(String, String)>,
    line: Arc<Mutex<String>>,
    said: Arc<Mutex<String>>,
}
impl Job {
    pub fn start(root: &Workspace, game: &str, args: &[&str], ctx: &Context) -> anyhow::Result<Self> {
        Self::of_game(root, game, args, ctx, true)
    }
    pub fn awaited(root: &Workspace, game: &str, args: &[&str], ctx: &Context) -> anyhow::Result<Self> {
        Self::of_game(root, game, args, ctx, false)
    }
    fn of_game(root: &Workspace, game: &str, args: &[&str], ctx: &Context, behind: bool) -> anyhow::Result<Self> {
        let (named, folder) = (OsStr::new("--game"), root.game(game));
        let args = args.iter().map(OsStr::new);
        let words: Vec<&OsStr> = [named, folder.as_os_str()].into_iter().chain(args).collect();
        Self::run(root, &words, ctx, behind)
    }
    pub fn errand(at: &Path, words: &[String], by: &str, ctx: &Context) -> anyhow::Result<Self> {
        let named = [&["--as".to_string(), by.to_string()], words].concat();
        Self::run(at, &named, ctx, false)
    }
    fn run<S: AsRef<OsStr>>(at: &Path, words: &[S], ctx: &Context, behind: bool) -> anyhow::Result<Self> {
        let mut c = Command::new(std::env::current_exe()?);
        c.current_dir(at).args(words).env(crate::review::ASKED, "1");
        c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        quiet(&mut c, behind);
        let mut child = c.spawn()?;
        let (o, e) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
        let said = Arc::new(Mutex::new(String::new()));
        let spoken = said.clone();
        let err = std::thread::spawn(move || read(e, &spoken, || ()));
        let (each, line) = (ctx.clone(), Arc::new(Mutex::new(String::new())));
        let last = line.clone();
        let out =
            Later::start(ctx, move || (read(o, &last, || each.request_repaint()), err.join().unwrap_or_default()));
        Ok(Self { since: Instant::now(), err: String::new(), child, out, line, said })
    }
    pub fn line(&self) -> String {
        self.line.lock().unwrap().clone()
    }
    pub fn said(&self) -> String {
        self.said.lock().unwrap().clone()
    }
    pub fn done(&mut self) -> Option<(bool, String)> {
        let (out, err) = self.out.take()?;
        self.err = err;
        let out = if out.trim().is_empty() { self.err.clone() } else { out };
        Some((self.child.wait().is_ok_and(|s| s.success()), out))
    }
}
fn read(from: impl Read, last: &Mutex<String>, tell: impl Fn()) -> String {
    let mut all = String::new();
    for line in BufReader::new(from).split(b'\n').map_while(Result::ok) {
        let line = String::from_utf8_lossy(&line).trim_end().to_string();
        all = all + &line + "\n";
        *last.lock().unwrap() = line;
        tell();
    }
    all
}
impl Drop for Job {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
#[cfg(windows)]
fn quiet(c: &mut Command, behind: bool) {
    use std::os::windows::process::CommandExt;
    c.creation_flags(0x0800_0000 | if behind { 0x0000_4000 } else { 0 });
}
#[cfg(not(windows))]
fn quiet(_: &mut Command, _: bool) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc::channel, time::Duration};
    #[test]
    fn the_window_is_woken_when_the_answer_is_there_and_not_before() {
        let (ctx, (tell, told)) = (Context::default(), channel());
        ctx.set_request_repaint_callback(move |_| {
            tell.send(()).ok();
            std::thread::sleep(Duration::from_millis(400));
        });
        let mut job = Job::awaited(&Workspace::flat(std::env::temp_dir()), "none", &["package", "list"], &ctx).unwrap();
        told.recv_timeout(Duration::from_secs(120)).unwrap();
        let (good, out) = job.done().expect("woken before the answer was there");
        assert!(!good && out.contains("game"), "{out}");
    }
    #[test]
    fn work_that_breaks_off_ends_as_well() {
        let later = Later::<u32>::start(&Context::default(), || panic!("on purpose"));
        let end = Instant::now() + Duration::from_secs(120);
        while later.take().is_none() {
            assert!(Instant::now() < end, "nobody hears that the work is over");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
