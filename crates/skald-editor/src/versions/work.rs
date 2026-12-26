use crate::{editor::Cx, toast::Tone};
use egui::Context;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use skald_edit::{
    actions::Answer,
    git::{Version, act},
};
use std::{
    mem::take,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const FIRST: usize = 30;

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct State {
    pub installed: bool,
    pub started: bool,
    pub by: Option<String>,
    pub hindered: Option<String>,
}
#[derive(Deserialize)]
pub struct File {
    pub file: String,
    pub how: String,
    #[serde(default)]
    pub what: String,
}
#[derive(Deserialize)]
pub struct Files {
    pub files: Vec<File>,
}
#[derive(Deserialize)]
pub struct Key {
    pub key: String,
    pub old: Value,
    pub new: Value,
}
#[derive(Deserialize)]
pub struct Object {
    pub object: String,
    pub how: String,
    pub keys: Vec<Key>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Detail {
    pub objects: Vec<Object>,
    pub lines: Vec<String>,
}
#[derive(Default)]
pub struct Seen {
    pub state: State,
    pub files: Vec<File>,
    pub versions: Vec<Version>,
}
#[derive(Clone, PartialEq, Default)]
pub struct At {
    pub version: Option<String>,
    pub file: Option<String>,
}
type Told<T> = Result<T, String>;
enum Got {
    Seen(Told<Seen>),
    Files(String, Told<Vec<File>>),
    Detail(At, Told<Detail>),
    Done(&'static str, Told<Answer>),
}
#[derive(Default)]
pub struct Versions {
    pub seen: Option<Told<Seen>>,
    pub text: String,
    pub name: String,
    pub open: At,
    pub within: Option<Told<Vec<File>>>,
    pub detail: Option<Told<Detail>>,
    pub asked: Option<Value>,
    pub most: usize,
    pub shown: bool,
    want: Option<(&'static str, Value)>,
    outdated: bool,
    behind: bool,
    looking: bool,
    doing: Option<&'static str>,
    done: Arc<Mutex<Vec<Got>>>,
}
fn call(game: &Path, name: &str, args: Value) -> Told<Answer> {
    act(game, name, &args.into()).map_err(|e| format!("{e:#}"))
}
fn told<T: DeserializeOwned>(game: &Path, name: &str, args: Value) -> Told<T> {
    let more = call(game, name, args)?.more;
    serde_json::from_value(Value::Object(more)).map_err(|e| format!("{name}: {e}"))
}
fn look(game: &Path, most: usize) -> Told<Seen> {
    #[derive(Deserialize)]
    struct All {
        versions: Vec<Version>,
    }
    let state: State = told(game, "git.state", json!({}))?;
    if !state.started {
        return Ok(Seen { state, ..Seen::default() });
    }
    let files = told::<Files>(game, "git.changes", json!({}))?.files;
    let versions = told::<All>(game, "git.history", json!({"limit": most}))?.versions;
    Ok(Seen { state, files, versions })
}

impl Versions {
    pub fn again(&mut self) {
        self.outdated = true;
    }
    pub fn holds(&self) -> bool {
        self.doing == Some("git.back")
    }
    pub fn is_busy(&self) -> bool {
        self.doing.is_some() || self.want.is_some()
    }
    pub fn take_seen(&mut self) -> Option<Told<Seen>> {
        let behind = self.behind;
        self.seen.take_if(|s| !behind || s.as_ref().is_ok_and(|s| s.state.started))
    }
    pub fn waits(&self) -> bool {
        self.is_busy() || self.behind
    }
    pub fn wish(&mut self, name: &'static str, args: Value) {
        if !self.is_busy() {
            self.want = Some((name, args));
        }
    }
    pub fn toggle_version(&mut self, version: &str) {
        let open = self.open.version.as_deref() == Some(version);
        self.open = At { version: (!open).then(|| version.into()), file: None };
        (self.within, self.detail) = (None, None);
    }
    pub fn toggle_file(&mut self, at: At) {
        let version = at.version.clone();
        self.open = if self.open == at { At { version, file: None } } else { at };
        self.detail = None;
    }
    fn begin(&mut self, ctx: &Context, work: impl FnOnce() -> Got + Send + 'static) {
        let (done, ctx) = (self.done.clone(), ctx.clone());
        std::thread::spawn(move || {
            let got = work();
            done.lock().unwrap_or_else(|e| e.into_inner()).push(got);
            ctx.request_repaint();
        });
    }
    fn look(&mut self, ctx: &Context, game: PathBuf) {
        (self.outdated, self.looking) = (false, true);
        let most = self.most + FIRST;
        self.begin(ctx, move || Got::Seen(look(&game, most)));
    }
    pub fn load(&mut self, ctx: &Context, game: PathBuf) {
        let At { version, file } = self.open.clone();
        match (version, file) {
            (version, Some(file)) if self.detail.is_none() => {
                self.detail = Some(Ok(Detail::default()));
                let at = At { version, file: Some(file) };
                self.begin(ctx, move || {
                    let mut args = json!({"file": at.file});
                    at.version.iter().for_each(|v| args["version"] = json!(v));
                    let detail = told(&game, "git.changes", args);
                    Got::Detail(at, detail)
                });
            }
            (Some(version), None) if self.within.is_none() => {
                self.within = Some(Ok(vec![]));
                self.begin(ctx, move || {
                    let files = told::<Files>(&game, "git.changes", json!({"version": version}));
                    Got::Files(version, files.map(|f| f.files))
                });
            }
            _ => {}
        }
    }
    fn receive(&mut self, got: Got) -> Option<(&'static str, Told<Answer>)> {
        match got {
            Got::Seen(seen) => {
                self.looking = false;
                self.behind &= self.outdated;
                if self.open.version.is_none() {
                    self.detail = None;
                }
                self.seen = Some(seen);
            }
            Got::Files(version, files) if self.open.version == Some(version.clone()) => self.within = Some(files),
            Got::Detail(at, detail) if self.open == at => self.detail = Some(detail),
            Got::Done(name, answer) => {
                (self.doing, self.outdated, self.behind) = (None, true, true);
                return Some((name, answer));
            }
            _ => {}
        }
        None
    }
}

pub fn step(ctx: &Context, cx: &mut Cx) {
    let game = cx.ed.docs.p.game().to_path_buf();
    let got = take(&mut *cx.ed.projects.versions.done.lock().unwrap_or_else(|e| e.into_inner()));
    for got in got {
        if let Some((name, answer)) = cx.ed.projects.versions.receive(got) {
            finish(cx, name, answer);
        }
    }
    if let Some((name, args)) = cx.ed.projects.versions.want.take() {
        if cx.ed.docs.p.is_dirty() {
            cx.ed.save();
        }
        if cx.ed.docs.p.is_dirty() || cx.ed.docs.p.is_open() {
            cx.ed.toasts.add(Tone::Bad, "Not everything could be saved, so no version was touched");
            return;
        }
        let versions = &mut cx.ed.projects.versions;
        versions.doing = Some(name);
        let game = game.clone();
        versions.begin(ctx, move || Got::Done(name, call(&game, name, args)));
    }
    let versions = &mut cx.ed.projects.versions;
    if take(&mut versions.shown) && versions.outdated && !versions.looking && !versions.is_busy() {
        versions.look(ctx, game);
    }
}
fn finish(cx: &mut Cx, name: &str, answer: Told<Answer>) {
    if name == "git.back" {
        let review = take(&mut cx.ed.review);
        cx.ed.disk_changed();
        cx.ed.review = review;
    }
    let answer = match answer {
        Ok(answer) => answer,
        Err(e) => {
            log::error!("{e}");
            return cx.ed.toasts.add(Tone::Bad, e);
        }
    };
    let text = |of: &str| answer.more.get(of).and_then(|v| v["text"].as_str()).map(String::from);
    let version = text("version").unwrap_or_default();
    let says = match (name, text("before")) {
        ("git.name", _) => "Your versions have a name now".into(),
        ("git.back", Some(before)) => format!("{version}. What you had is the version \"{before}\""),
        ("git.back", None) => version,
        _ => format!("Kept: {version}"),
    };
    log::info!("{says}");
    cx.ed.toasts.add(Tone::Good, says);
    for w in &answer.warnings {
        log::warn!("{w}");
        cx.ed.toasts.add(Tone::Info, w.clone());
    }
    let versions = &mut cx.ed.projects.versions;
    versions.open = At::default();
    if matches!(name, "git.keep" | "git.start") {
        versions.text.clear();
    }
}

#[test]
fn after_a_deed_the_window_waits_for_a_look_that_began_later() {
    let mut v = Versions { looking: true, ..Versions::default() };
    assert!(v.receive(Got::Done("git.start", Ok(Answer::default()))).is_some());
    assert!(v.waits() && !v.is_busy());
    v.receive(Got::Seen(Ok(Seen::default())));
    assert!(v.waits(), "this look began before the first version was kept");
    assert!(v.take_seen().is_none(), "the window must not say that there are no versions");
    (v.outdated, v.looking) = (false, true);
    v.receive(Got::Seen(Ok(Seen::default())));
    assert!(!v.waits() && v.take_seen().is_some());
}
