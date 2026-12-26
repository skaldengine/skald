mod bare;
mod change;
mod empty;
mod engine;
mod found;
mod frame;
mod kinds;
mod make;
mod numbers;
mod report;
mod step;
mod ways;

use crate::pipeline::order::types_first;
use anyhow::{Context, Result};
use change::Change;
use report::Report;
use std::{
    io::Read,
    path::Path,
    process::{Command, ExitStatus, Stdio},
    thread::JoinHandle,
    time::{Duration, Instant},
};
use ways::{ALONE, EACH, FIRST, NEW, OLD, RESCUES};

const LONGEST: Duration = Duration::from_secs(20);
const LIST: Duration = Duration::from_secs(60);
const ENOUGH: Duration = Duration::from_secs(75);
const MOST_RESCUES: usize = 12;

pub fn step(words: &str, shaders: &Path, validate: bool) -> i32 {
    #[cfg(windows)]
    catch::watch();
    match step::run(words, shaders, validate) {
        Ok(()) => 0,
        Err(e) => {
            println!("error {}", format!("{e:#}").replace('\n', " "));
            1
        }
    }
}
pub fn write(change: usize, from: &Path, to: &Path) -> Result<()> {
    for f in std::fs::read_dir(from)? {
        let f = f?;
        let code = types_first(ash::util::read_spv(&mut std::io::Cursor::new(std::fs::read(f.path())?))?);
        let new = Change::ALL.get(change).map_or_else(|| empty::empty(&code), |c| c.of(&code));
        std::fs::write(to.join(f.file_name()), bytemuck::cast_slice(&new.unwrap_or(code)))?;
    }
    Ok(())
}
#[cfg(windows)]
mod catch {
    use crate::fault::{Pointers, describe, quiet};
    use std::{ffi::c_void, io::Write};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetUnhandledExceptionFilter(f: unsafe extern "system" fn(*const Pointers) -> i32) -> *const c_void;
    }
    const END: i32 = 1;

    pub fn watch() {
        quiet();
        unsafe { SetUnhandledExceptionFilter(died) };
    }
    unsafe extern "system" fn died(p: *const Pointers) -> i32 {
        let text: String = describe(unsafe { &*p }).lines().map(|l| format!("died {l}\n")).collect();
        let mut out = std::io::stdout();
        out.write_all(text.as_bytes()).and_then(|()| out.flush()).ok();
        END
    }
}

pub(crate) struct Ended {
    pub lines: Vec<String>,
    pub how: How,
    pub time: Duration,
}
#[derive(PartialEq)]
pub(crate) enum How {
    Fine,
    Error,
    Died(String),
    Lost(String),
    Slow,
}
impl Ended {
    fn tagged(&self, tag: &str) -> Vec<&str> {
        self.lines.iter().filter_map(|l| l.strip_prefix(tag)?.strip_prefix(' ')).collect()
    }
}
fn child(c: Command) -> Result<Ended> {
    child_for(c, LONGEST)
}
fn child_for(mut c: Command, longest: Duration) -> Result<Ended> {
    let begin = Instant::now();
    let mut p = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let out = listen(p.stdout.take().context("a step has no output")?);
    let more = listen(p.stderr.take().context("a step has no output")?);
    let how = loop {
        if let Some(s) = p.try_wait()? {
            break ended(s);
        }
        if begin.elapsed() > longest {
            p.kill().ok();
            p.wait().ok();
            break How::Slow;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let time = begin.elapsed();
    let lines = [out, more].into_iter().flat_map(|l| l.join().unwrap_or_default()).collect();
    Ok(Ended { lines, how, time })
}
fn listen(mut from: impl Read + Send + 'static) -> JoinHandle<Vec<String>> {
    std::thread::spawn(move || {
        let mut all = vec![];
        from.read_to_end(&mut all).ok();
        String::from_utf8_lossy(&all).lines().map(String::from).collect()
    })
}
fn ended(s: ExitStatus) -> How {
    match s.code() {
        Some(0) => How::Fine,
        Some(1) => How::Error,
        Some(c) => How::Died(format!("{:#010x}", c as u32)),
        None => How::Died(s.to_string()),
    }
}

pub fn all(call: &dyn Fn(&str) -> Command, out: &Path, engine: Option<(&Path, bool)>) -> Result<()> {
    let mut r = Report::new(out)?;
    r.line(match engine {
        None => "Skald tries the graphics driver. This takes about a minute.",
        Some(_) => {
            "Skald tries the graphics driver. This takes 2 to 15 minutes. The screen may go black for a moment, and a \
             window may open and close. Please save your work first and do not play or draw meanwhile."
        }
    });
    r.line(
        "Every step runs in a program of its own and may die. Nothing is sent, and no names or folders are in here.",
    );
    let card = child(call("card"))?;
    r.line(&format!("Skald {} on {}", env!("CARGO_PKG_VERSION"), card.tagged("card").first().unwrap_or(&"no card")));
    let layers = card.tagged("layer");
    r.line(&format!("Layers of Vulkan: {}", if layers.is_empty() { "none".into() } else { layers.join(", ") }));
    r.step("the device of Skald", &card);
    if card.how != How::Fine {
        return r.finish();
    }
    if let Some((home, window)) = engine {
        match frame::frames(home, window, &mut r) {
            Ok(()) => return r.finish(),
            Err(e) => r.line(&format!("  This part had to stop: {e:#}")),
        }
    }
    let begin = Instant::now();
    r.title("The same small pipeline in several ways");
    let mut fine = vec![];
    for (i, w) in FIRST.iter().enumerate() {
        r.begin(w.name);
        let e = child(call(&format!("first {i}")))?;
        fine.push(r.step(w.name, &e));
    }
    for (i, name) in
        [(ALONE, "bare triangle, without layers of other programs"), (OLD, "nightly, without layers of others")]
    {
        r.begin(name);
        let mut c = call(&format!("first {i}"));
        c.env("VK_LOADER_LAYERS_DISABLE", "~implicit~");
        r.step(name, &child(c)?);
    }
    r.title("The picture and all shaders of 2D and of the editor, like Skald now");
    r.begin("a picture");
    let shown = child(call("picture"))?;
    r.step("a picture", &shown);
    every("new", call, &mut r, true)?;
    r.begin("all of them at once in 8 threads");
    let threads = child_for(call("threads"), LIST)?;
    r.step("all of them at once in 8 threads", &threads);
    for (tag, nr, title) in [
        ("new", NEW, "Like Skald now, with one thing changed each time"),
        ("old", OLD, "Like the nightly of 25 December, with one thing changed each time"),
    ] {
        if tag == "new" && fine[nr] {
            continue;
        }
        r.title(title);
        for (i, w) in EACH.iter().enumerate() {
            if begin.elapsed() > ENOUGH {
                r.line("Left out, a minute is enough.");
                break;
            }
            r.begin(w.name);
            let e = child(call(&format!("{tag} {i}")))?;
            r.step(w.name, &e);
        }
    }
    if fine[NEW] && !fine[OLD] {
        r.line("\nThe order of the types in the shaders makes the difference: Skald now works, the nightly could not.");
    }
    if begin.elapsed() < ENOUGH {
        r.title("All shaders like the nightly of 25 December");
        every("old", call, &mut r, false)?;
    }
    r.finish()
}
fn every(tag: &str, call: &dyn Fn(&str) -> Command, r: &mut Report, rescue: bool) -> Result<()> {
    let (mut from, mut good, mut rescued) = (0, 0, 0);
    let begin = Instant::now();
    loop {
        let e = child_for(call(&format!("all {tag} {from}")), LIST)?;
        good += e.tagged("end").len();
        e.tagged("bad").into_iter().for_each(|b| r.line(&format!("  error  {b}")));
        let last =
            e.tagged("begin").last().and_then(|l| l.split_once(' ')).map(|(i, n)| (i.to_string(), n.to_string()));
        let (true, Some((at, name))) = (matches!(e.how, How::Died(_) | How::Slow), last) else {
            if e.how != How::Fine {
                r.step("the list of shaders", &e);
            }
            break;
        };
        r.step(&name, &e);
        if rescue && rescued < MOST_RESCUES {
            rescued += 1;
            for (i, w) in RESCUES.iter().enumerate() {
                r.step(&format!("{name}, {}", w.name), &child(call(&format!("rescue {i} {at}")))?);
            }
        }
        from = at.parse::<usize>()? + 1;
        if begin.elapsed() > ENOUGH / 2 {
            r.line("The rest is left out, it takes too long.");
            break;
        }
    }
    r.line(&format!("  {good} pipelines were built"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_known_ways_stand_where_they_are_looked_for() {
        assert!(!FIRST[OLD].sorted && FIRST[NEW].sorted && FIRST[NEW].store == ways::Store::Empty);
        assert!(FIRST[OLD].name.contains("nightly") && FIRST[NEW].name.contains("now"));
    }
    #[test]
    fn lines_are_found_by_their_first_word() {
        let lines = ["begin 1 ui_fs", "end 1 0.2", "ending"].map(String::from).to_vec();
        let e = Ended { lines, how: How::Fine, time: Duration::ZERO };
        assert_eq!((e.tagged("end"), e.tagged("begin")), (vec!["1 0.2"], vec!["1 ui_fs"]));
    }
}
