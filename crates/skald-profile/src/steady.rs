use crate::{
    Cause, Frame, Group,
    find::file,
    help, shares,
    table::{self, Lane},
};
use std::collections::HashMap;

const SEARCHED: f32 = 0.8;
const MADE: f32 = 256.0 * 1024.0;
const SHOWN: usize = 4;

pub fn steady<'f>(frames: impl Iterator<Item = &'f Frame> + Clone, target_ms: f32) -> Vec<Cause> {
    let n = frames.clone().count();
    if n < 10 {
        return vec![];
    }
    let mean = |v: f32| v / n as f32;
    let mut out = vec![];
    let mut searches: HashMap<(&'static str, &'static str), [f32; 4]> = HashMap::new();
    for s in frames.clone().flat_map(|f| &f.searches) {
        let e = searches.entry((s.at, s.call)).or_default();
        let more = [1.0, s.things as f32, s.calls as f32, s.ms];
        e.iter_mut().zip(more).for_each(|(e, m)| *e += m);
    }
    let often = |v: &[f32; 4]| mean(v[0]) > 0.5 && mean(v[3]) > SEARCHED;
    let worst = searches.into_iter().filter(|(_, v)| often(v)).max_by(|a, b| a.1[3].total_cmp(&b.1[3]));
    let script = |f: &Frame| shares(&f.sections)[Group::Scripts as usize].1;
    let scripts = mean(frames.clone().map(script).sum());
    if let Some(((at, call), [_, things, calls, ms])) = worst {
        let text = format!(
            "{at} looks through {:.0} things with world:{call} in every frame ({:.0} calls). That takes {:.1} ms of \
             the {scripts:.1} ms of all scripts",
            mean(things),
            mean(calls).max(1.0),
            mean(ms)
        );
        out.push(Cause { at: Some(at), ..Cause::new("search-every-frame", mean(ms), text, help::searching()) });
    }
    let made = mean(frames.clone().map(|f| f.garbage.made as f32).sum());
    if made > MADE {
        let text = format!("The scripts make {:.0} KB of new tables and texts in every frame", made / 1024.0);
        out.push(Cause::new("garbage-every-frame", 0.0, text, help::garbage()));
    }
    let work = mean(frames.clone().map(Frame::work).sum());
    if work > target_ms {
        let mut all = crate::GROUPS.map(|g| (g, 0.0f32));
        for f in frames.clone() {
            shares(&f.sections).iter().zip(&mut all).for_each(|(s, a)| a.1 += s.1);
        }
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        let most = all.iter().find(|a| a.0 != Group::Waiting).map_or((Group::Rest, 0.0), |a| *a);
        let text = format!(
            "The processor needs {work:.1} ms for a frame, {target_ms:.1} ms are allowed. {} take most: {:.1} ms",
            most.0.title(),
            mean(most.1)
        );
        let at = if most.0 == Group::Scripts { hottest(frames.clone()) } else { None };
        out.push(Cause { at, ..Cause::new("processor-always", work - target_ms, text, help::group(most.0)) });
    }
    let card = mean(frames.clone().map(|f| f.card_ms).sum());
    if card > target_ms {
        let rows = table::rows(frames);
        let top = rows.iter().filter(|r| r.lane == Lane::Card).max_by(|a, b| a.mean.total_cmp(&b.mean));
        if let Some(r) = top {
            let text = format!(
                "The graphics card needs {card:.1} ms for a frame, {target_ms:.1} ms are allowed. {} takes most: \
                 {:.1} ms",
                r.name, r.mean
            );
            out.push(Cause::new("card-always", card - target_ms, text, help::pass(r.name)));
        }
    }
    out.truncate(SHOWN);
    out
}
fn hottest<'f>(frames: impl Iterator<Item = &'f Frame>) -> Option<&'static str> {
    let mut all: HashMap<&'static str, f32> = HashMap::new();
    frames.flat_map(|f| &f.lines).for_each(|l| *all.entry(l.at).or_default() += l.ms);
    let mut files: HashMap<&str, f32> = HashMap::new();
    all.iter().for_each(|(at, ms)| *files.entry(file(at)).or_default() += ms);
    let top = files.into_iter().max_by(|a, b| a.1.total_cmp(&b.1))?.0;
    let own = all.iter().filter(|(at, _)| file(at) == top);
    own.max_by(|a, b| a.1.total_cmp(b.1)).map(|a| *a.0)
}
