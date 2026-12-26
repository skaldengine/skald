use crate::{code, console, editor::Cx, files::size_text, job::Job, question::Question, toast::Tone};
use egui::Context;
use std::{env::consts::EXE_SUFFIX, mem::take, path::PathBuf};

pub struct Target {
    pub title: &'static str,
    pub server: &'static str,
    pub about: &'static str,
}
pub static TARGETS: [Target; 4] = [
    Target {
        title: "The game",
        server: "",
        about: "Runs on computers with the same system as this one. Players need nothing else",
    },
    Target {
        title: "A server for Linux",
        server: "linux",
        about: "For a rented computer. It brings along what installs it there as a service",
    },
    Target {
        title: "A server for Linux on ARM",
        server: "linux-arm",
        about: "For a rented computer with an ARM processor, or a Raspberry Pi",
    },
    Target { title: "A server for Windows", server: "windows", about: "For a computer of your own that stays on" },
];
const STAGES: [(&str, usize, &str); 4] = [
    ("", 0, "Checking every file and every scene"),
    ("Checked (", 1, "Preparing everything the game uses"),
    ("Compiling", 1, "Compiling the program from the sources of the engine"),
    (" files ready (", 2, "Writing the finished game"),
];
pub const PARTS: usize = 3;
const FINE: &str = "Everything is fine";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Work {
    Check,
    Build(usize),
}
pub struct Running {
    pub job: Job,
    pub work: Work,
    stage: usize,
}
impl Running {
    pub fn doing(&self) -> (usize, &'static str) {
        let (_, part, text) = STAGES[self.stage];
        (part, text)
    }
}
#[derive(PartialEq, Debug)]
pub struct Said {
    pub text: String,
    pub place: Option<String>,
}
impl Said {
    pub fn all(text: &str) -> Vec<Self> {
        let lines = text.lines().map(str::trim_end).filter(|l| !l.trim().is_empty() && *l != FINE);
        lines.map(|l| Self { text: l.into(), place: console::place(l) }).collect()
    }
}
pub struct Built {
    pub dir: PathBuf,
    pub about: String,
    pub inside: String,
    pub program: Option<PathBuf>,
}
pub enum Ended {
    Built(Built),
    Fine(Vec<Said>),
    Wrong(String, Vec<Said>),
}
#[derive(Default)]
pub struct Builds {
    pub target: usize,
    pub program: String,
    pub now: Option<Running>,
    pub last: Option<Ended>,
    asked: Option<Work>,
    want: Option<Work>,
}

pub fn begin(cx: &mut Cx, work: Work) {
    cx.ed.show.push("build".into());
    cx.ed.projects.build.asked = Some(work);
    if !cx.ed.docs.p.is_dirty() {
        return go(cx);
    }
    let (title, reads) = match work {
        Work::Check => ("Save before checking?", "The check reads the files."),
        Work::Build(_) => ("Save before building?", "The build reads the files."),
    };
    cx.ed.question = Some(Question {
        title: title.into(),
        text: format!("{reads} {}", cx.ed.unsaved_text()),
        answers: vec![
            ("Save", |cx| {
                cx.ed.save();
                if !cx.ed.docs.p.is_dirty() {
                    go(cx);
                }
            }),
            ("Go on without", go),
            ("Cancel", |_| {}),
        ],
    });
}
fn go(cx: &mut Cx) {
    let builds = &mut cx.ed.projects.build;
    builds.want = builds.asked.take();
}
fn start(ctx: &Context, cx: &mut Cx, work: Work) {
    let builds = &cx.ed.projects.build;
    let own = cx.ed.docs.p.game().join(builds.program.trim()).to_string_lossy().into_owned();
    let mut args = vec![];
    match work {
        Work::Check => args.extend(["check", "--all"]),
        Work::Build(target) => {
            args.push("build");
            let server = TARGETS[target].server;
            if !server.is_empty() {
                args.extend(["--server", server]);
            }
            if !server.is_empty() && !builds.program.trim().is_empty() {
                args.extend(["--program", own.as_str()]);
            }
        }
    }
    let job = Job::start(&cx.ed.root, &cx.ed.game, &args, ctx);
    let builds = &mut cx.ed.projects.build;
    match job {
        Ok(job) => (builds.now, builds.last) = (Some(Running { job, work, stage: 0 }), None),
        Err(e) => builds.last = Some(Ended::Wrong(format!("It could not start: {e:#}"), vec![])),
    }
}
pub fn step(ctx: &Context, cx: &mut Cx) {
    let builds = &mut cx.ed.projects.build;
    if let Some(work) = take(&mut builds.want).filter(|_| builds.now.is_none()) {
        start(ctx, cx, work);
    }
    let Some(run) = &mut cx.ed.projects.build.now else { return };
    run.stage = reached(&run.job.line(), run.stage);
    let Some((good, out)) = run.job.done() else { return };
    let ended = match run.work {
        Work::Check => checked(good, &out, &run.job.err),
        Work::Build(target) => built(target, good, &out, &run.job.err),
    };
    tell(cx, &ended);
    (cx.ed.projects.build.now, cx.ed.projects.build.last) = (None, Some(ended));
}
fn tell(cx: &mut Cx, ended: &Ended) {
    let (tone, text) = match ended {
        Ended::Built(b) => (Tone::Good, format!("It is in {}", b.dir.display())),
        Ended::Fine(_) => (Tone::Good, FINE.into()),
        Ended::Wrong(why, said) => {
            said.iter().for_each(|s| log::error!("{}", s.text));
            log::error!("{why}");
            return cx.ed.toasts.add(Tone::Bad, why.clone());
        }
    };
    log::info!("{text}");
    cx.ed.toasts.add(tone, text);
}
pub fn show(cx: &mut Cx, said: &Said) {
    if let Some(at) = &said.place {
        code::go(cx, at);
    }
}

fn reached(line: &str, now: usize) -> usize {
    STAGES.iter().rposition(|(word, ..)| !word.is_empty() && line.contains(word)).unwrap_or(now)
}
fn checked(good: bool, out: &str, err: &str) -> Ended {
    if good {
        return Ended::Fine(Said::all(out));
    }
    wrong(err, out, if out == err { "" } else { out })
}
fn built(target: usize, good: bool, out: &str, err: &str) -> Ended {
    let Some((dir, took)) = finished(out).filter(|_| good) else { return wrong(err, out, "") };
    let files = skald_files::walk(&dir);
    let size = files.iter().filter_map(|f| f.metadata().ok()).map(|m| m.len()).sum();
    let program = dir.file_name().map(|n| dir.join(format!("{}{EXE_SUFFIX}", n.to_string_lossy())));
    Ended::Built(Built {
        about: format!("{} files, {}, made in {took}", files.len(), size_text(size)),
        inside: out.lines().rfind(|l| l.starts_with("Inside: ")).unwrap_or_default().into(),
        program: program.filter(|p| TARGETS[target].server.is_empty() && p.is_file()),
        dir,
    })
}
fn finished(out: &str) -> Option<(PathBuf, &str)> {
    let line = out.lines().rfind(|l| l.starts_with("Done in "))?;
    let (took, rest) = line.strip_prefix("Done in ")?.split_once(": ")?;
    let (dir, _) = rest.trim_end().rsplit_once(" (")?;
    Some((dir.into(), took))
}
fn wrong(err: &str, out: &str, more: &str) -> Ended {
    let all = err.rfind("Error: ").map_or(if err.trim().is_empty() { out } else { err }, |at| &err[at + 7..]).trim();
    let (first, rest) = all.split_once('\n').unwrap_or((all, ""));
    let why = if first.is_empty() { "It ended without a reason" } else { first.trim_end().trim_end_matches(':') };
    Ended::Wrong(why.into(), Said::all(more).into_iter().chain(Said::all(rest)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_output_of_skald_build_is_understood() {
        let t = "Checked (3 s).\n12 files ready (9 s). Writing …\n\
                 Done in 63 s: C:\\a\\dist\\Mill (old) (1.23 GB, 12 files)\n";
        assert_eq!(finished(&format!("{t}     900 MB  base.skp\n")), Some(("C:\\a\\dist\\Mill (old)".into(), "63 s")));
        assert_eq!(finished("Checked (3 s)."), None);
        let mut at = 0;
        let all: Vec<usize> = t.lines().map(|l| (at = reached(l, at), at).1).collect();
        assert_eq!(all, [1, 3, 3]);
    }
    #[test]
    fn every_error_leads_to_its_file() {
        let of = |ended: Ended| match ended {
            Ended::Wrong(why, said) => (why, said.into_iter().map(|s| (s.text, s.place)).collect::<Vec<_>>()),
            _ => panic!("it went well"),
        };
        let line = ("scenes/a.toml: no".to_string(), Some("scenes/a.toml".to_string()));
        let err = "[WARN] x\nError: Fix these errors first:\nscenes/a.toml: no\n";
        assert_eq!(of(built(0, false, "Checked", err)), ("Fix these errors first".into(), vec![line.clone()]));
        let found = "Error: 1 error found\n";
        assert_eq!(of(checked(false, "scenes/a.toml: no\n", found)), ("1 error found".into(), vec![line]));
        assert_eq!(of(checked(false, found, found)), ("1 error found".into(), vec![]));
        assert_eq!(of(built(0, false, "", " ")).0, "It ended without a reason");
        let Ended::Fine(hints) = checked(true, "Hint: long\nEverything is fine\n", "") else { panic!("it is fine") };
        assert_eq!(hints, [Said { text: "Hint: long".into(), place: None }]);
    }
}
