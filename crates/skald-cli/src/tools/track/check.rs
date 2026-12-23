//! `skald track check`: was an einer Strecke nicht stimmt, wo es ist und was hilft.
use crate::tools::car::usual;
use anyhow::Result;
use serde_json::{Value, json};
use skald_core::{
    assets::Assets,
    cars::{Make, Track},
    scene::SceneDesc,
};
use skald_drive::{
    CarDesc,
    track::{
        Road,
        desc::{From, Side},
        walls::walls,
    },
};

/// Befunde. Benachbarte derselben Art zählen als einer
struct Found<'a> {
    r: &'a Road,
    /// Punkte der Datei, auf einem Land gibt es keine
    knots: Vec<[f32; 2]>,
    all: Vec<Value>,
}
fn edge(v: &Value, k: &str) -> f32 {
    v[k].as_f64().unwrap_or(-1e9) as f32
}
impl Found<'_> {
    fn say(&mut self, what: &str, s: f32, fix: String) {
        let near = |v: &Value| v["what"] == what && s > edge(v, "from") - 25.0 && s < edge(v, "to") + 25.0;
        if let Some(i) = self.all.iter().position(near) {
            let v = &mut self.all[i];
            let (from, to) = (edge(v, "from").min(s.round()), edge(v, "to").max(s.round()));
            v["from"] = json!(from);
            v["to"] = json!(to);
            return;
        }
        let p = self.r.at(self.r.wrap(s)).p;
        let far = |k: &[f32; 2]| (k[0] - p.x).hypot(k[1] - p.z);
        let nearest = self.knots.iter().enumerate().min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
        let mut v = json!({
            "what": what, "from": s.round(), "to": s.round(), "x": p.x.round(), "z": p.z.round(), "fix": fix,
        });
        if let Some((i, _)) = nearest {
            v["nearest_point"] = json!(i + 1);
        }
        self.all.push(v);
    }
}
pub fn check(a: &Assets, name: &str, car: Option<&str>) -> Result<Value> {
    let t = a.track(name)?;
    let car = car.map_or_else(|| usual(a), Into::into);
    let make = Make::read(a, &car)?;
    let r = &t.road;
    let knots = if r.desc.on_land() { vec![] } else { r.desc.knots()?.iter().map(|k| [k.x, k.z]).collect() };
    let mut f = Found { r, knots, all: vec![] };
    line(&mut f);
    itself(&mut f);
    grid(&mut f, &make.desc, &car);
    pieces(&mut f);
    pit(&mut f);
    ground(&mut f, a, &t, name)?;
    let uses = |s: &String| SceneDesc::head(a, s).is_ok_and(|d| d.track.as_deref() == Some(name));
    let scenes: Vec<String> = a.list("scenes", "toml").into_iter().filter(uses).collect();
    let mut v = json!({
        "track": name, "length": r.len.round(), "car": car, "good": f.all.is_empty(), "scenes": scenes,
        "findings": f.all,
    });
    if scenes.is_empty() {
        v["note"] = json!(format!("no scene uses it: write track = \"{name}\" above the first table of a scene"));
    }
    Ok(v)
}
/// Enge, Knicke, Steigung und Kuppen der Mittellinie
fn line(f: &mut Found) {
    let r = f.r;
    let n = r.list.len();
    for i in 0..n {
        let (c, s) = (&r.list[i], i as f32 * r.step);
        let radius = 1.0 / c.k.abs().max(1e-5);
        if radius < c.half + 1.0 {
            let fix = format!("radius {radius:.1} m with {:.1} m of road: move the points apart", c.half * 2.0);
            f.say("corner tighter than the road is wide", s, fix);
        }
        if c.slope.abs() > 0.22 {
            f.say("very steep", s, format!("{:.0} %: spread the height over more points", c.slope.abs() * 100.0));
        }
        if i + 1 == n && !r.desc.closed {
            continue;
        }
        let next = &r.list[(i + 1) % n];
        if (next.slope - c.slope) / r.step < -0.018 {
            let fix = "raise the points beside it or leave it as a jump";
            f.say("crest that throws cars into the air", s, fix.into());
        }
        // Enge Kurven fährt man langsam: Dort darf sich die Krümmung schneller ändern
        if (next.k - c.k).abs() / r.step > 0.012f32.max(0.2 * c.k.abs().max(next.k.abs())) {
            f.say("kink", s, "the corner begins at once: give it one more point before it".into());
        }
    }
}
/// Zwei Teile der Straße auf gleicher Höhe, die sich kreuzen oder berühren: Runden und Fahrer kommen dort durcheinander
fn itself(f: &mut Found) {
    let r = f.r;
    let each = r.list.len().div_ceil(3000);
    let some: Vec<usize> = (0..r.list.len()).step_by(each).collect();
    for (k, i) in some.iter().enumerate() {
        let a = &r.list[*i];
        let s = *i as f32 * r.step;
        for j in &some[k + 1..] {
            let b = &r.list[*j];
            let (wide, far) = (a.half + b.half, *j as f32 * r.step);
            let flat = (a.p.x - b.p.x).hypot(a.p.z - b.p.z);
            if flat < wide && (a.p.y - b.p.y).abs() < 3.5 && r.gap(s, far).abs() > wide * 3.0 {
                let fix = format!(
                    "the part at {far:.0} m lies on it: move the points apart, or lift one part by 5 m for a bridge"
                );
                f.say("two parts of the road meet", s, fix);
                break;
            }
        }
    }
}
/// Passt das Feld vor die Linie, und stehen die Autos nicht ineinander?
fn grid(f: &mut Found, d: &CarDesc, car: &str) {
    let r = f.r;
    let g = &r.desc.grid;
    let [long, wide, _] = d.size;
    let slots: Vec<(f32, f32)> = (0..g.slots).map(|k| r.slot(k)).collect();
    let back = slots.iter().map(|p| r.start - p.0).fold(0.0, f32::max) + long;
    if !r.desc.closed && back > r.start {
        let fix = format!(
            "{} cars need {back:.0} m behind the line: write start = {back:.0}, or fewer slots under [grid]",
            g.slots
        );
        f.say("the grid begins before the road does", 0.0, fix);
    }
    let lanes = g.lanes.max(1) as usize;
    let meets = |a: &(f32, f32), b: &(f32, f32)| (a.0 - b.0).abs() < long + 0.1 && (a.1 - b.1).abs() < wide + 0.1;
    let crowd = slots.iter().enumerate().any(|(i, a)| slots[i + 1..].iter().take(lanes).any(|b| meets(a, b)));
    if crowd {
        let fix = format!(
            "'{car}' is {long:.1} m long and {wide:.1} m wide: write gap = {:.0} under [grid], or a wider road there",
            ((long + 0.3) * lanes as f32).ceil()
        );
        f.say("the cars stand in each other on the grid", r.start, fix);
    }
}
/// Was neben der Straße steht: verkehrte Meter, und Wände auf einem anderen Teil der Straße
fn pieces(f: &mut Found) {
    let r = f.r;
    let d = &r.desc;
    let kerbs = d.kerb.iter().filter_map(|k| match k.from {
        From::At(from) => Some(("kerb", from, k.to)),
        From::Word(_) => None,
    });
    let walls_ = d.wall.iter().map(|w| ("wall", w.from, w.to));
    let patches = d.patch.iter().map(|p| ("patch", p.from, p.to));
    let wrong: Vec<_> = kerbs.chain(walls_).chain(patches).filter(|p| p.2 <= p.1).collect();
    for (what, from, to) in wrong {
        let fix = if d.closed && to > 0.0 {
            format!("it goes over the start of the line: metres count on there, write to = {:.0}", to + r.len)
        } else {
            format!("from = {from:.0} and to = {to:.0}: 'to' has to be the larger one")
        };
        f.say(&format!("a [[{what}]] ends before it begins"), from, fix);
    }
    for w in walls(r, &|_, _| 0.0) {
        for (p, _) in &w.line {
            let Some(at) = r.place(*p).filter(|at| at.t.abs() < r.at(at.s).half - 0.05) else { continue };
            let fix = "end the [[wall]] earlier, or move the two parts of the road apart";
            f.say("a wall stands on the road", at.s, fix.into());
        }
    }
}
/// Die Gasse braucht festen Boden und freien Weg
fn pit(f: &mut Found) {
    let r = f.r;
    let (Some(d), Some(p)) = (&r.desc.pit, r.pit()) else { return };
    let side = if d.side == Side::Left { "left" } else { "right" };
    let right = (d.side == Side::Right) != r.desc.reverse;
    let mut s = 0.0;
    while s <= p.len {
        let at = r.wrap(p.from + s);
        let c = r.at(at);
        let on = |far: f32| r.soft_verge(at, if right { c.half + far } else { -c.half - far });
        if on(d.lane) || on(d.stand) {
            let fix = format!(
                "add [[patch]] with from = {:.0}, to = {:.0}, side = \"{side}\", width = {:.0}, surface = \"asphalt\"",
                (d.from - d.blend).max(0.0),
                d.to + d.blend,
                d.stand + 3.0
            );
            f.say("the pit lane lies on the verge", at, fix);
        }
        s += 5.0;
    }
    for w in &r.desc.wall {
        let same = w.side == Side::Both || w.side == d.side;
        if same && w.gap < d.stand + 1.5 && w.from < d.to + d.blend && w.to > d.from - d.blend {
            let fix = format!("give it gap = {:.0}, or leave out the metres of the pit", d.stand + 3.0);
            f.say("a [[wall]] stands in the pit lane", w.from.max(d.from), fix);
        }
    }
}
/// Gelände, das durch die Straße sieht
fn ground(f: &mut Found, a: &Assets, t: &Track, name: &str) -> Result<()> {
    let r = &t.road;
    let map = r.desc.height.as_deref().map(|h| a.height_map(h)).transpose()?.or(a.height.clone());
    // Auf einem Land liegt die Straße nicht über dem Boden, sie ist der Boden
    let Some(h) = map.filter(|_| !r.desc.on_land()) else { return Ok(()) };
    for i in 0..r.list.len() {
        let (c, s) = (&r.list[i], i as f32 * r.step);
        for k in -4..=4 {
            let p = r.point(s, c.half * k as f32 / 4.0);
            let over = h.at(p.x, p.z) - p.y;
            if over > 0.0 {
                let fix = format!("{over:.2} m too high: 'skald track heights {name} --from <map> --to <map>'");
                f.say("the ground looks through the road", s, fix);
                break;
            }
        }
    }
    Ok(())
}
