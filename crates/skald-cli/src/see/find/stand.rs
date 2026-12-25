//! Steht alles auf etwas? Findet Schwebendes, Versunkenes und Figuren, deren Füße den Boden nicht berühren.
use super::{Finding, Ground, p3};
use crate::see::{name::named, space::Body};
use glam::Vec3;

/// So viel Luft zwischen zwei Flächen gilt noch als Berührung, in Metern
const TOUCH: f32 = 0.03;
/// Was größer ist, trägt sich selbst: Felswände, Höhlen, Berge
const HUGE: f32 = 12.0;
/// So viele Stellen eines Dings werden geprüft
const PROBES: usize = 240;

/// Schwebendes: Ketten von Dingen, die einander berühren, aber nirgends den Boden
pub fn floats(g: &Ground) -> Vec<Finding> {
    let s = g.space;
    let mut set = Sets((0..=s.bodies.len()).collect());
    // Der letzte Platz ist der Boden
    let earth = s.bodies.len();
    let probes: Vec<Vec<Vec3>> = s.bodies.iter().map(probes).collect();
    // Ohne Gelände stehen Figuren auf y = 0
    let soil = |p: Vec3| g.soil(p).unwrap_or(0.0);
    for (i, b) in s.bodies.iter().enumerate() {
        let slack = slack(b);
        if b.size().max_element() > HUGE || probes[i].iter().any(|p| p.y < soil(*p) + slack) {
            set.join(i, earth);
        }
    }
    for (i, b) in s.bodies.iter().enumerate() {
        let k = Vec3::splat(slack(b) + 0.02);
        for j in s.near(b.lo - k, b.hi + k) {
            if j != i && set.top(i) != set.top(j) && touches(b, &probes[i], &s.bodies[j], &probes[j]) {
                set.join(i, j);
            }
        }
    }
    let mut groups = std::collections::BTreeMap::<usize, Vec<usize>>::new();
    for i in 0..earth {
        if set.top(i) != set.top(earth) {
            groups.entry(set.top(i)).or_default().push(i);
        }
    }
    groups.into_values().filter_map(|all| group(g, &all, &probes)).collect()
}
/// Eine schwebende Kette melden. Was ein Skript, die Physik oder ein Träger bewegt, darf schweben.
fn group(g: &Ground, all: &[usize], probes: &[Vec<Vec3>]) -> Option<Finding> {
    let s = g.space;
    let free = |i: &usize| {
        let e = g.w.get(s.bodies[*i].id);
        e.is_none_or(|e| {
            g.moving.contains(&e.id) || g.w.is_carried(e.id) || e.body.as_ref().is_some_and(|b| b.mass > 0.0)
        })
    };
    if all.iter().any(free) {
        return None;
    }
    let big = *all.iter().max_by(|a, b| {
        let size = |i: usize| s.bodies[i].size().length();
        size(**a).total_cmp(&size(**b)).then(b.cmp(a))
    })?;
    let own = |b: &Body| all.iter().any(|i| s.bodies[*i].id == b.id);
    let gap = all.iter().flat_map(|i| &probes[*i]).filter_map(|p| s.drop(*p, 60.0, own)).min_by(f32::total_cmp);
    let e = g.w.get(s.bodies[big].id)?;
    let with = if all.len() > 1 { format!(" together with {} things that touch it", all.len() - 1) } else { "".into() };
    let limit = slack(&s.bodies[big]);
    Some(match gap {
        Some(d) => Finding::new("floats", e, d, limit, format!("hangs {d:.2} m above what is below it{with}"))
            .fix(format!("lower it: pos y = {:.2}", e.pos.y - d)),
        None => Finding::new("floats", e, 60.0, limit, format!("hangs in the air, nothing is below it{with}"))
            .fix("move it onto the ground or attach it to something".into()),
    })
}
fn slack(b: &Body) -> f32 {
    TOUCH + b.shape.error * b.scale * 2.0
}
/// Stellen eines Dings: Ecken und Mitten seiner Dreiecke, die untersten zuerst
fn probes(b: &Body) -> Vec<Vec3> {
    let n = b.shape.tris.len();
    let step = (n * 4 / PROBES).max(1);
    let all = (0..n * 4).step_by(step).map(|i| {
        let [a, c, d] = b.tri((i / 4) as u32);
        [a, c, d, (a + c + d) / 3.0][i % 4]
    });
    // Die tiefste Ecke gehört immer dazu, auf ihr steht das Ding
    let low = b.shape.tris.iter().flatten().map(|p| b.m.transform_point3(*p)).min_by(|a, b| a.y.total_cmp(&b.y));
    let mut all: Vec<Vec3> = all.chain(low).collect();
    all.sort_by(|a, b| a.y.total_cmp(&b.y));
    all
}
fn touches(a: &Body, pa: &[Vec3], b: &Body, pb: &[Vec3]) -> bool {
    let k = slack(a).max(slack(b));
    let hits = |p: &[Vec3], b: &Body| {
        let near = |p: &&Vec3| p.cmpge(b.lo - k).all() && p.cmple(b.hi + k).all();
        p.iter().filter(near).any(|p| b.distance(*p, k).is_some())
    };
    hits(pa, b)
        || hits(pb, a)
        || pa.iter().step_by(16).any(|p| b.holds(*p))
        || pb.iter().step_by(16).any(|p| a.holds(*p))
}
/// Was zu einem Haufen gehört
struct Sets(Vec<usize>);
impl Sets {
    fn top(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }
    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.top(a), self.top(b));
        self.0[a.min(b)] = a.max(b);
    }
}

/// Ab diesem Anteil ist etwas ganz verschwunden. Namenloses darf das nur unnötig, Benanntes ist ein Fehler
pub const BURIED: f32 = 0.98;
pub const REMOVE: &str = "remove it, or keep the scatter tool from placing things there";
/// Im Gelände verschwunden: Dinge, von denen fast nichts mehr herausschaut
pub fn sunk(g: &Ground) -> Vec<Finding> {
    const MOST: f32 = 0.9;
    let one = |b: &Body| {
        let e = g.w.get(b.id)?;
        let all = b.samples(200);
        let deep = |p: Vec3| g.soil(p).is_some_and(|y| p.y < y - 0.01);
        let part = all.iter().filter(|p| deep(p.0)).count() as f32 / all.len().max(1) as f32;
        let up = g.soil(b.lo.midpoint(b.hi))? - b.lo.y;
        if part >= BURIED && !named(e) {
            let text = format!("{:.0} % of it is below the terrain", part * 100.0);
            return Some(Finding::new("buried", e, part, BURIED, text).fix(REMOVE.into()));
        }
        (part > MOST && named(e)).then(|| {
            Finding::new("sunk", e, part, MOST, format!("{:.0} % of its surface is below the terrain", part * 100.0))
                .fix(format!("raise it to pos y = {:.2} or remove it", e.pos.y + up))
        })
    };
    g.space.bodies.iter().filter_map(one).collect()
}
/// Figuren, die über dem Boden stehen, in ihm stecken oder in etwas Festem
pub fn figures(g: &Ground) -> Vec<Finding> {
    const OFF: f32 = 0.12;
    let mut out = vec![];
    for e in g.w.entities.iter().filter(|e| e.visible) {
        let Some(c) = &e.char else { continue };
        // Drachen und Schlangen folgen einer Linie, Schwebende bewegt ein Skript
        if c.anim.rig.free.is_some() || !c.grounded || c.frozen || g.w.hung(e.id).is_some() || super::feet::held(c) {
            continue;
        }
        let build = c.build(e.id, e.scale.x);
        let f = g.w.phys.footing(g.w.height.as_deref(), e.id);
        let off = e.pos.y - f.top(e.pos.x, e.pos.z, e.pos.y + c.step(e.scale.x), 20.0).y;
        if off.abs() > OFF {
            let (kind, word) = if off > 0.0 { ("floats", "above") } else { ("sunk", "below") };
            out.push(
                Finding::new(kind, e, off.abs(), OFF, format!("its feet are {:.2} m {word} the ground", off.abs()))
                    .fix(format!("set pos y = {:.2}", e.pos.y - off)),
            );
        }
        // Was es trägt, ist fest, aber zu sehen ist es woanders
        let eye = e.pos + Vec3::Y * 0.6;
        let seen = g.space.drop(eye, 20.0, |b| b.shape.cards).map_or(f32::MAX, |d| d - 0.6);
        if off.abs() <= OFF && seen > OFF * 1.5 && seen < 20.0 {
            out.push(
                Finding::new(
                    "floats",
                    e,
                    seen,
                    OFF * 1.5,
                    format!("stands on a collider {seen:.2} m above what is visible"),
                )
                .fix("make the collider below it as high as its model, or use collider = \"mesh\"".into()),
            );
        }
        if c.solid && !g.w.phys.fits(&build, e.pos) {
            let by = g.space.near(e.pos, e.pos + Vec3::Y * c.desc.height).into_iter().map(|i| g.space.bodies[i].id);
            let by = by.filter_map(|i| g.w.get(i)).find(|b| b.body.is_some()).map(|b| crate::see::name::label(g.w, b));
            let by = by.unwrap_or_else(|| "something solid".into());
            out.push(
                Finding::new("stuck", e, 1.0, 0.0, format!("stands inside the collider of {by} at {:?}", p3(e.pos)))
                    .fix("move it out, or make the collider smaller".into()),
            );
        }
    }
    out
}
