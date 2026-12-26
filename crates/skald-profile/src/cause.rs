use crate::{
    Event, Frame, Group,
    find::{self, More},
    help,
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Cause {
    pub id: &'static str,
    pub ms: f32,
    pub text: String,
    pub help: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<&'static str>,
}
impl Cause {
    pub fn new(id: &'static str, ms: f32, text: String, help: &str) -> Self {
        Self { id, ms, text, help: help.into(), at: None }
    }
}

const LEAST: f32 = 1.0;
const HEAP: u64 = 1 << 20;
const SHADERS: &[&str] = &["building pipelines"];
const LOADS: &[&str] = &["loading", "copying to the graphics card", "waiting for one-time commands"];

pub fn causes(f: &Frame, usual_ms: f32, before: &[&Frame]) -> Vec<Cause> {
    let late = f.ms - usual_ms;
    if let [e, ..] = find::events(f, &["changing the scene to"])[..] {
        return vec![Cause::new("scene-change", late, format!("The scene changed to '{}'", e.what), help::scene())];
    }
    let mut left = find::sections(f, before, LEAST * 0.5);
    let mut out = vec![];
    let built = find::events(f, SHADERS);
    let build = overlap(&built, f.ms).min(late);
    if build > LEAST {
        let text = format!("Shaders were compiled while the game ran: {}", find::names(&built));
        out.push(Cause::new("shaders", build, text, help::shaders()));
        less(&mut left, build);
    }
    let zones = find::events(f, &["entering or leaving"]);
    let zone = |m: &More| !zones.is_empty() && (m.group == Group::Loading || ["zones", "step"].contains(&m.name));
    let ms = draw_off(&mut left, zone);
    if ms > LEAST {
        out.push(Cause::new("zone", ms, "A part of the large world came or left".into(), help::zone()));
    }
    let loads = find::events(f, LOADS);
    let ms = draw_off(&mut left, |m| m.group == Group::Loading || !loads.is_empty() && m.name == "submit");
    if ms > LEAST {
        out.push(loading(ms, &loads));
    }
    for g in crate::GROUPS {
        let own: Vec<&More> = left.iter().filter(|m| m.group == g).collect();
        let (now, more) = own.iter().fold((0.0f32, 0.0f32), |a, m| (a.0 + m.now, a.1 + m.by()));
        if more <= LEAST || g == Group::Waiting {
            continue;
        }
        out.push(match g {
            Group::Scripts => script(f, before, now, more),
            Group::Picture => picture(f, before, now, more, own[0].name),
            _ => {
                let (title, name, usual) = (g.title(), own[0].name, now - more);
                let text = format!("{title} took {now:.1} ms, usually {usual:.1} ms, most of it {name}");
                Cause::new(id(g), more, text, help::group(g))
            }
        });
    }
    let slow = find::passes(f, before, LEAST * 0.5);
    let card = f.card_ms - find::usual_of(before, |b| b.card_ms);
    if let Some(m) = slow.first().filter(|_| card > LEAST) {
        out.push(pass(f, before, m, card));
    }
    let known: f32 = out.iter().map(|c| c.ms).sum();
    let waited = f.waited() - find::usual_of(before, Frame::waited);
    if known < late * 0.4 && waited > LEAST {
        let text = "The game waited for the graphics card or the screen, although nothing it draws was slower";
        out.push(Cause::new("waiting", waited, text.into(), help::driver()));
    }
    if out.is_empty() {
        let text = "Nothing in the game was slower: another program or the operating system took the time";
        out.push(Cause::new("outside", late, text.into(), help::outside()));
    }
    out.sort_by(|a, b| b.ms.total_cmp(&a.ms));
    out
}
fn id(g: Group) -> &'static str {
    match g {
        Group::Scripts => "script",
        Group::Physics => "physics",
        Group::Animation => "animation",
        Group::Thinking => "ai",
        Group::Sound => "sound",
        Group::World => "world",
        Group::Loading => "loading",
        Group::Picture => "picture",
        Group::Waiting => "waiting",
        Group::Rest => "rest",
    }
}
fn overlap(all: &[&Event], frame_ms: f32) -> f32 {
    all.iter().map(|e| e.overlap(frame_ms)).sum()
}
fn less(left: &mut Vec<More>, mut ms: f32) {
    for m in left.iter_mut().filter(|m| m.group != Group::Scripts) {
        let part = m.by().min(ms).max(0.0);
        (m.now, ms) = (m.now - part, ms - part);
    }
    left.retain(|m| m.by() > 0.0);
}
fn draw_off(left: &mut Vec<More>, is: impl Fn(&More) -> bool) -> f32 {
    let ms: f32 = left.iter().filter(|m| is(m)).map(More::by).sum();
    if ms > LEAST {
        left.retain(|m| !is(m));
    }
    ms
}
fn loading(ms: f32, all: &[&Event]) -> Cause {
    let bytes: u64 = all.iter().map(|e| e.bytes).sum();
    let size = if bytes > 0 { format!(" ({:.1} MB)", bytes as f32 / 1048576.0) } else { String::new() };
    let what = find::names(all);
    let what = if what.is_empty() { "models or textures".into() } else { what };
    let text = format!("Something was loaded in the middle of the game: {what}{size}");
    Cause::new("loading", ms, text, help::loading())
}
fn script(f: &Frame, before: &[&Frame], now: f32, more: f32) -> Cause {
    let usual = now - more;
    let line = find::line(f);
    let share = line.map_or(0.0, |l| l.ms / now.max(0.01));
    let freed = f.garbage.freed.saturating_sub(find::usual_of(before, |b| b.garbage.freed as f32) as u64);
    if let Some(s) = find::search(f).filter(|s| s.ms > more * 0.4) {
        let text = format!(
            "{} looked through {} things with world:{} in one frame ({} calls, {:.1} ms). Scripts took {now:.1} ms, \
             usually {usual:.1} ms",
            s.at, s.things, s.call, s.calls, s.ms
        );
        return Cause { at: Some(s.at), ..Cause::new("script-search", more, text, help::searching()) };
    }
    if share < 0.5 && freed > HEAP {
        let text = format!(
            "The scripts threw away {:.1} MB, and cleaning up fell into this frame. Scripts took {now:.1} ms, usually \
             {usual:.1} ms",
            freed as f32 / 1048576.0
        );
        return Cause::new("garbage", more, text, help::garbage());
    }
    let text = match line {
        Some(l) => format!(
            "Scripts took {now:.1} ms, usually {usual:.1} ms. {:.1} ms of it at {} in {}",
            l.ms, l.at, l.function
        ),
        None => format!("Scripts took {now:.1} ms, usually {usual:.1} ms"),
    };
    Cause { at: line.map(|l| l.at), ..Cause::new("script", more, text, help::scripts()) }
}
fn picture(f: &Frame, before: &[&Frame], now: f32, more: f32, name: &str) -> Cause {
    let things = find::usual_of(before, |b| b.drawn.things as f32) as u32;
    let new = f.drawn.things.saturating_sub(things);
    let why = if new > things / 5 + 50 { format!(", and {new} things were new") } else { String::new() };
    let text = format!("Preparing the picture took {now:.1} ms, usually {:.1} ms, most of it {name}{why}", now - more);
    Cause::new("picture", more, text, help::group(Group::Picture))
}
fn pass(f: &Frame, before: &[&Frame], m: &More, more: f32) -> Cause {
    let lamps = find::usual_of(before, |b| b.drawn.lamps as f32) as u32;
    if f.drawn.lamps > lamps + lamps / 2 + 4 && (m.name.starts_with("light") || m.name.starts_with("lamps")) {
        let text = format!(
            "{} lamps throw light and shadow instead of {lamps}. The graphics card needed {more:.1} ms more, most of \
             it for {}",
            f.drawn.lamps, m.name
        );
        return Cause::new("lamps", more, text, help::lamps());
    }
    let text = format!(
        "The graphics card needed {more:.1} ms more, most of it for {}: {:.1} ms, usually {:.1} ms",
        m.name, m.now, m.usual
    );
    Cause::new("card", more, text, help::pass(m.name))
}
