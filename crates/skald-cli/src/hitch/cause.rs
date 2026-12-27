use super::log::{Frame, longer, median, slower, usual};
use skald_gpu::Mark;
use std::{collections::BTreeMap, time::Duration};

const LEAST: f32 = 1.0;

pub fn causes(f: &Frame, before: &[&Frame], marks: &[Mark]) -> Vec<String> {
    let mid = |g: fn(&Frame) -> f32| median(before.iter().map(|f| g(f)));
    let mut out: Vec<(f32, String)> = vec![];
    let mut cpu = |name: &str, part: &str, now: f32, was: f32| {
        if now - was > LEAST {
            let which: Vec<_> = longer(f, before, part, LEAST * 0.5);
            let which: Vec<_> = which.iter().take(3).map(|(n, t)| format!("{n} +{t:.1} ms")).collect();
            let which = if which.is_empty() { String::new() } else { format!(" ({})", which.join(", ")) };
            out.push((now - was, format!("{name}: {now:.1} ms instead of {was:.1} ms{which}")));
        }
    };
    cpu("Script, physics and animation", "step", f.step, mid(|f| f.step));
    cpu("Preparing the picture", "draw", f.draw, mid(|f| f.draw));
    let usual = usual(before.iter().copied());
    let gpu = f.gpu - mid(|f| f.gpu);
    let slow = slower(f, &usual, LEAST * 0.5);
    if gpu > LEAST {
        let which: Vec<_> = slow.iter().take(4).map(|(n, t)| format!("{n} +{t:.1} ms")).collect();
        out.push((gpu, format!("Graphics card: {:.1} ms more than usual ({})", gpu, which.join(", "))));
    }
    let mut held = |now: f32, was: f32, text: &str| {
        if now - was > LEAST {
            out.push((now - was, format!("{text}: {now:.1} ms instead of {was:.1} ms")));
        }
    };
    held(f.hold.fetch, mid(|f| f.hold.fetch), "The screen or the desktop gave back a picture of the window late");
    held(f.hold.overslept, mid(|f| f.hold.overslept), "The operating system woke the game later than planned");
    held(f.hold.queue, mid(|f| f.hold.queue), "Another thread held the queue of the graphics card");
    if f.hold.ran_dry() {
        let margin = f.hold.margin;
        out.push((0.0, format!("The graphics card ran out of work, low latency left a margin of {margin:.1} ms")));
    }
    if let Some(p) = before.last().and_then(|p| hurried(f, p, mid(|f| f.real))) {
        out.push(p);
    }
    let known: f32 = out.iter().map(|o| o.0).sum();
    let late = f.real - mid(|f| f.real);
    if known < late * 0.4 && f.wait - mid(|f| f.wait) > LEAST {
        let more = f.wait - mid(|f| f.wait);
        let text = "Waiting for the graphics card or the screen, although no pass was slower: \
                    the driver, another program, or loading on the same queue";
        out.push((more, format!("{text} (+{more:.1} ms)")));
    }
    if out.is_empty() {
        out.push((0.0, "Nothing in the engine was slower: another program or the operating system".into()));
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut near = beside(f, marks);
    near.sort_by(|a, b| b.0.total_cmp(&a.0));
    out.extend(near);
    out.into_iter().map(|o| o.1).collect()
}

fn hurried(f: &Frame, last: &Frame, usual: f32) -> Option<(f32, String)> {
    let both = f.real + last.real;
    let even = last.real < usual * 0.5 && both < usual * 2.4 && f.wait > usual;
    even.then(|| {
        let (now, was) = (f.real, last.real);
        let text = "Uneven frames, no lost time: the frame before did not wait for the graphics card, this one waited \
                    for two";
        (now - usual, format!("{text} ({was:.1} and {now:.1} ms instead of twice {usual:.1} ms)"))
    })
}

fn beside(f: &Frame, marks: &[Mark]) -> Vec<(f32, String)> {
    let end = f.at + Duration::from_secs_f32(f.real / 1000.0);
    let mut kinds: BTreeMap<&str, (f32, u64, Vec<&str>)> = BTreeMap::new();
    for m in marks {
        let begin = m.end.checked_sub(Duration::from_secs_f32(m.ms / 1000.0)).unwrap_or(m.end);
        let both = end.min(m.end).saturating_duration_since(begin.max(f.at)).as_secs_f32() * 1000.0;
        if both > 0.0 || (m.end >= f.at && m.end <= end) {
            let k = kinds.entry(m.kind).or_default();
            k.0 += both;
            k.1 += m.bytes;
            if !k.2.contains(&m.what.as_str()) {
                k.2.push(&m.what);
            }
        }
    }
    let text = |(kind, (ms, bytes, what)): (&str, (f32, u64, Vec<&str>))| {
        let size = if bytes > 0 { format!(", {:.1} MB", bytes as f32 / 1048576.0) } else { String::new() };
        let more = if what.len() > 4 { format!(" and {} more", what.len() - 4) } else { String::new() };
        let names = what[..what.len().min(4)].join(", ");
        (ms, format!("At the same time, {kind}: {names}{more} ({ms:.1} ms{size})"))
    };
    kinds.into_iter().map(text).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_gpu::Hold;
    use std::time::Instant;
    fn frame(at: Instant, real: f32, step: f32, passes: &[(&str, f32)]) -> Frame {
        let passes: Vec<_> = passes.iter().map(|(n, t)| (n.to_string(), *t)).collect();
        let gpu = passes.iter().map(|p| p.1).sum();
        let (draw, wait, scale, time, scene) = (1.0, 0.0, 0.67, 0.0, String::new());
        Frame {
            at,
            real,
            step,
            draw,
            wait,
            gpu,
            hold: Hold::default(),
            scale,
            time,
            scene,
            passes,
            parts: vec![("step", "physics", step)],
            replay: 0,
        }
    }
    #[test]
    fn names_the_slow_pass() {
        let t = Instant::now();
        let usual: Vec<_> = (0..20).map(|_| frame(t, 16.0, 2.0, &[("fog", 1.0), ("water", 2.0)])).collect();
        let bad = frame(t, 40.0, 2.0, &[("fog", 1.0), ("water", 24.0)]);
        let c = causes(&bad, &usual.iter().collect::<Vec<_>>(), &[]);
        assert!(c[0].contains("water +22.0 ms"), "{c:?}");
        assert!(!c[0].contains("fog"));
    }
    #[test]
    fn slow_script_comes_first_and_loading_is_named() {
        let t = Instant::now();
        let usual: Vec<_> = (0..20).map(|_| frame(t, 16.0, 2.0, &[("fog", 1.0)])).collect();
        let bad = frame(t, 60.0, 45.0, &[("fog", 1.0)]);
        let m =
            Mark { end: t + Duration::from_millis(20), ms: 10.0, kind: "loading", what: "oak".into(), bytes: 1 << 20 };
        let c = causes(&bad, &usual.iter().collect::<Vec<_>>(), &[m]);
        assert!(c[0].starts_with("Script") && c[0].ends_with("(physics +43.0 ms)"), "{c:?}");
        assert!(c[1].contains("loading: oak (10.0 ms, 1.0 MB)"), "{c:?}");
    }
    #[test]
    fn the_wait_for_the_window_and_a_late_awakening_are_named() {
        let t = Instant::now();
        let usual: Vec<_> = (0..20).map(|_| frame(t, 16.0, 2.0, &[])).collect();
        let hold = Hold { nap: 6.0, margin: 1.5, overslept: 3.0, fetch: 9.0, dry: true, ..Hold::default() };
        let bad = Frame { hold, wait: 18.0, ..frame(t, 30.0, 2.0, &[]) };
        let c = causes(&bad, &usual.iter().collect::<Vec<_>>(), &[]);
        assert!(c[0].starts_with("The screen or the desktop") && c[1].starts_with("The operating system"), "{c:?}");
        assert!(c[2].contains("margin of 1.5 ms") && c.len() == 3, "{c:?}");
    }
    #[test]
    fn a_frame_that_waits_for_two_is_told_from_a_slow_one() {
        let t = Instant::now();
        let mut usual: Vec<_> = (0..20).map(|_| frame(t, 48.2, 2.0, &[])).collect();
        let bad = Frame { wait: 78.7, ..frame(t, 81.3, 2.0, &[]) };
        let told = |usual: &[Frame]| causes(&bad, &usual.iter().collect::<Vec<_>>(), &[]);
        assert!(told(&usual)[0].starts_with("Waiting for the graphics card"));
        usual.push(frame(t, 3.1, 2.0, &[]));
        let c = told(&usual);
        assert!(c.len() == 1 && c[0].ends_with("(3.1 and 81.3 ms instead of twice 48.2 ms)"), "{c:?}");
    }
    #[test]
    fn nothing_slower_blames_nobody() {
        let t = Instant::now();
        let usual: Vec<_> = (0..20).map(|_| frame(t, 16.0, 2.0, &[])).collect();
        let c = causes(&frame(t, 50.0, 2.0, &[]), &usual.iter().collect::<Vec<_>>(), &[]);
        assert!(c[0].starts_with("Nothing in the engine"), "{c:?}");
    }
}
