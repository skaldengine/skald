use super::{
    super::{args::Args, view::view},
    take::{Take, settled},
};
use crate::{
    dev::Dev,
    engine::{
        Engine, Eye,
        measure::{Times, idle, measure, r2},
        steady::{Warm, alike, middle, range, steady, typical, warm_up},
    },
    session::Session,
};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use skald_render::{SAVINGS, Saving, all_savings};

const SETTLE: u32 = 40;
const NO_PASS: &str = "none of its passes runs in this picture";

pub fn bits(names: &[String]) -> Result<u64> {
    let known = || SAVINGS.iter().map(|s| s.name).collect::<Vec<_>>().join(", ");
    let mut all = 0;
    for n in names {
        let one = SAVINGS.iter().find(|s| s.name == *n).map(|s| s.bit);
        let some = if n == "all" { Some(all_savings()) } else { one };
        ensure!(some.is_some(), "Saving '{n}' does not exist. Available: all, {}", known());
        all |= some.unwrap_or(0);
    }
    Ok(all)
}
pub fn without<T>(s: &mut Session, off: u64, work: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
    let was = s.e.r.tests;
    s.e.r.tests |= off;
    let done = work(s);
    s.e.r.tests = was;
    done
}

fn once(e: &mut Engine, eye: &Eye, frames: u32, off: u64) -> Result<Times> {
    let was = e.r.tests;
    e.r.tests |= off;
    let t = measure(e, eye, SETTLE).and_then(|_| steady(e, eye, frames));
    e.r.tests = was;
    t
}
fn group(s: &Saving) -> &str {
    s.name.split('_').next().unwrap_or(s.name)
}
fn share(t: &Times, group: &str) -> Option<f32> {
    let ours = |n: &str| n.starts_with(group) || group == "water" && n == "waves";
    let mut own = t.passes.iter().filter(|p| ours(&p.0)).map(|p| p.1).peekable();
    own.peek().is_some().then(|| own.sum())
}

pub fn savings(d: &mut Dev, s: &mut Session, a: &Args, frames: u32) -> Result<Value> {
    let eye = view(&s.e, a)?.unwrap_or(d.eye);
    let q = &s.e.r.quality;
    ensure!(q.samples <= 1 && !q.reference, "This quality saves nothing. Use skald settings graphics.preset high");
    let of = a.text("of").unwrap_or("");
    let every: &'static [Saving] = &SAVINGS;
    let asked: Vec<&Saving> = every.iter().filter(|x| x.name.starts_with(of)).collect();
    let mut groups: Vec<&str> = every.iter().map(group).collect();
    groups.dedup();
    ensure!(!asked.is_empty(), "No saving starts with '{of}'. Available: {}", groups.join(", "));
    let e = &mut s.e;
    let warm = warm_up(e, &eye)?;
    let mut bases = vec![once(e, &eye, frames, 0)?];
    let (mut here, out): (Vec<_>, Vec<_>) = asked.into_iter().partition(|x| share(&bases[0], group(x)).is_some());
    let quiet = idle(e, &eye, &here.iter().map(|x| x.name).collect::<Vec<_>>())?;
    here.retain(|x| quiet.iter().all(|q| q.0 != x.name));
    let quiet: Vec<_> = out.iter().map(|x| (x.name, NO_PASS.to_string())).chain(quiet).collect();
    let (mut rows, mut unsure) = (vec![], vec![]);
    for two in here.chunks(2) {
        let without = two.iter().map(|x| once(e, &eye, frames, x.bit)).collect::<Result<Vec<_>>>()?;
        bases.push(once(e, &eye, frames / 2, 0)?);
        let takes: Vec<_> = two.iter().zip(&without).map(|(x, t)| take(x, t, &bases[bases.len() - 2..])).collect();
        for (x, first) in two.iter().zip(takes) {
            let base = bases[bases.len() - 1].total;
            let s = settled(first, base, || {
                let t = once(e, &eye, frames, x.bit)?;
                bases.push(once(e, &eye, frames / 2, 0)?);
                Ok(take(x, &t, &bases[bases.len() - 2..]))
            })?;
            rows.push(row(x, &s.take));
            unsure.extend(s.unsure.map(|all| json!([x.name, all.into_iter().map(r2).collect::<Vec<_>>()])));
        }
    }
    let none = once(e, &eye, frames, here.iter().fold(0, |all, x| all | x.bit))?;
    bases.push(once(e, &eye, frames / 2, 0)?);
    let base = typical(&bases);
    let of = |t: &Times, g: &str| share(t, g).unwrap_or(0.0);
    groups.retain(|g| here.iter().any(|x| group(x) == *g));
    let chance = |g: &str| r2(apart(bases.iter().map(|b| of(b, g))));
    let groups: Vec<_> = groups.iter().map(|g| json!([g, r2(of(&base, g)), chance(g), r2(of(&none, g))])).collect();
    let totals: Vec<f32> = bases.iter().map(|b| b.total).collect();
    let mut v = json!({
        "scene": e.game.world.borrow().scene_name, "render": e.r.render_size(), "output": e.size,
        "frame_ms": r2(base.total), "frame_ms_range": range(&totals).map(r2), "frame_ms_without_all": r2(none.total),
        "warm_up": { "frames": warm.frames, "first_ms": r2(warm.first), "last_ms": warm.last.map(r2) },
        "group_columns": ["passes", "ms", "chance_ms", "ms_without_all"], "groups": groups,
        "columns": ["without", "ms", "saves_ms", "chance_ms", "saves_frame_ms", "chance_frame_ms", "what it does"],
        "savings": rows,
        "unsure_columns": ["name", "saves_frame_ms of each measurement"], "unsure": unsure,
        "not_running_columns": ["name", "why"], "not_running": quiet,
        "hint": "What is not clearly more than the chance_ms beside it is chance. What stands in 'unsure' came out \
                 differently each time: measure it again with --of NAME. The picture without one of them: \
                 skald look --without NAME",
    });
    if let Some(why) = restless(&warm, &totals) {
        v["warning"] = why.into();
    }
    Ok(v)
}
fn apart(all: impl Iterator<Item = f32>) -> f32 {
    let [least, most] = range(&all.collect::<Vec<_>>());
    most - least
}
fn take(x: &Saving, t: &Times, around: &[Times]) -> Take {
    let of = |t: &Times| share(t, group(x)).unwrap_or(0.0);
    let (own, all) = (around.iter().map(of), around.iter().map(|b| b.total));
    let [saves, frame] = [of(t) - middle(own.clone().collect()), t.total - middle(all.clone().collect())];
    Take { ms: of(t), own: saves, frame, chance: [apart(own), apart(all)] }
}
fn row(x: &Saving, t: &Take) -> Value {
    json!([x.name, r2(t.ms), r2(t.own), r2(t.chance[0]), r2(t.frame), r2(t.chance[1]), x.text])
}
fn restless(w: &Warm, bases: &[f32]) -> Option<String> {
    let between = |[a, b]: [f32; 2]| format!("between {:.2} and {:.2} ms", a, b);
    if w.making {
        return Some("Programs for the card are still being made, so these times will change. Measure again".into());
    }
    if !w.calm {
        let last = between(w.last);
        return Some(format!(
            "The card did not come to rest: after {} frames the same picture still took {last}. Close what else uses \
             the card and measure again",
            w.frames
        ));
    }
    (!alike(bases)).then(|| {
        let all = between(range(bases));
        format!("While this was measured, the same picture took {all}. Only what is far above its chance_ms counts")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_become_bits() {
        assert_eq!(bits(&[]).unwrap(), 0);
        assert_eq!(bits(&["all".into()]).unwrap(), all_savings());
        assert_eq!(bits(&[SAVINGS[0].name.into(), SAVINGS[1].name.into()]).unwrap(), SAVINGS[0].bit | SAVINGS[1].bit);
        assert!(bits(&["glass".into()]).unwrap_err().to_string().contains("glass_half"));
    }
    fn shown(total: f32, glass: f32) -> Times {
        Times { passes: vec![("glass".into(), glass)], total, parts: vec![] }
    }
    #[test]
    fn a_saving_is_compared_with_what_was_measured_around_it() {
        let x = SAVINGS.iter().find(|s| s.name.starts_with("glass")).unwrap();
        let v = row(x, &take(x, &shown(16.5, 3.0), &[shown(16.0, 2.0), shown(15.0, 1.5)]));
        assert_eq!(v, json!([x.name, 3.0, 1.25, 0.5, 1.0, 1.0, x.text]));
    }
    #[test]
    fn a_card_without_rest_is_named() {
        let w = |calm, making| Warm { frames: 840, first: 20.0, last: [14.0, 17.46], calm, making };
        assert_eq!(restless(&w(true, false), &[14.24, 14.3, 14.2]), None);
        let say = |w, all: &[f32]| restless(&w, all).unwrap();
        assert!(say(w(false, false), &[14.0]).contains("after 840 frames the same picture still took between 14.00"));
        assert!(say(w(false, true), &[14.0]).contains("still being made"));
        assert!(say(w(true, false), &[17.46, 14.24]).contains("between 14.24 and 17.46 ms"));
    }
    #[test]
    fn a_group_knows_its_passes() {
        let passes = [("waves", 1.0), ("water", 2.0), ("glass find", 3.0), ("glass", 4.0)];
        let t = Times { passes: passes.map(|p| (p.0.to_string(), p.1)).to_vec(), total: 10.0, parts: vec![] };
        assert_eq!(share(&t, "water"), Some(3.0));
        assert_eq!(share(&t, "glass"), Some(7.0));
        assert_eq!(share(&t, "fog"), None);
        let every: &'static [Saving] = &SAVINGS;
        let mut all: Vec<&str> = every.iter().map(group).collect();
        all.dedup();
        let known: std::collections::BTreeSet<&str> = all.iter().copied().collect();
        assert_eq!(known.len(), all.len());
    }
}
