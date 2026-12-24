//! Strömendes Feuer und Rauch in der Nähe, siehe shaders/flow_*.slang: Ein kleines Gitter je Brand rechnet Luft, Hitze
//! und Rauch, die Wände darin finden Strahlen. Ohne Feuer in der Nähe kostet es nichts. Auf einem geteilten Bildschirm
//! rechnet es einmal und wird für jede Kamera gezeichnet.
mod budget;
mod slot;

use super::{
    Ctx,
    pipes::{F16, veil},
};
use crate::quality::Level;
use anyhow::Result;
use budget::Budget;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use skald_gpu::{Cmd, Image, ImageDesc, Pipe, Pipelines};
use slot::{GridGpu, Slot, cells};

/// Wie viele Sekunden ohne Feuer die Bilder noch bleiben
const KEEP: f32 = 20.0;

/// Gegenstück: `Push` in shaders/flow_types.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    g: u64,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    n: u32,
    turn: u32,
    depth: u32,
    /// Siehe `Glass::side`
    pane: u32,
    size: [u32; 2],
    every: u32,
    fine: f32,
}
struct Pipes {
    scan: Pipe,
    doors: Pipe,
    go: Pipe,
    spin: Pipe,
    push: Pipe,
    gap: Pipe,
    press: Pipe,
    settle: Pipe,
    light: Pipe,
    view: Pipe,
    draw: Pipe,
}
/// Ein Bild an einem der vier Plätze eines Rechenschritts
#[derive(Clone, Copy)]
enum Arg<'a> {
    No,
    Read(&'a Image),
    Write(&'a Image),
}
use Arg::{No, Read, Write};
impl Arg<'_> {
    fn index(self) -> u32 {
        match self {
            No => 0,
            Read(i) => i.tex,
            Write(i) => i.rw[0],
        }
    }
}
fn none(_: &Slot) -> [Arg<'_>; 4] {
    [No; 4]
}
type Groups = fn([u32; 3]) -> [u32; 3];
const CUBE: Groups = |n| n.map(|n| n.div_ceil(4));

pub struct Flow {
    pipes: Pipes,
    level: Level,
    budget: Budget,
    slots: Vec<Slot>,
    /// Platz und Stelle in der Liste des Spiels für alles, was in diesem Bild strömt
    now: Vec<(usize, usize)>,
    /// Dasselbe auf der Karte, nur was schon zu sehen ist
    seen: (u64, u32),
    img: Option<Image>,
    idle: f32,
}
impl Flow {
    pub fn new(pl: &mut Pipelines) -> Self {
        let (walls, force, press) = ("flow_walls.slang", "flow_force.slang", "flow_press.slang");
        let pipes = Pipes {
            scan: pl.compute(walls, "flow_scan"),
            doors: pl.compute(walls, "flow_doors"),
            go: pl.compute("flow_move.slang", "flow_move"),
            spin: pl.compute(force, "flow_spin"),
            push: pl.compute(force, "flow_push"),
            gap: pl.compute(force, "flow_gap"),
            press: pl.compute(press, "flow_press"),
            settle: pl.compute(press, "flow_settle"),
            light: pl.compute("flow_light.slang", "flow_light"),
            view: pl.compute("flow_look.slang", "flow_view"),
            draw: pl.add(veil("smoke", "flow_look.slang", ["flow_vs", "flow_fs"])),
        };
        Self {
            pipes,
            level: Level::Off,
            budget: Budget::new(Level::Off),
            slots: vec![],
            now: vec![],
            seen: (0, 0),
            img: None,
            idle: 0.0,
        }
    }
    pub fn shift(&mut self, by: Vec3) {
        self.slots.iter_mut().for_each(|s| s.shift(by));
    }
    pub fn any(&self) -> bool {
        self.seen.1 > 0
    }
    /// Adresse der Gitter und ihre Zahl, für Teilchen, die darin mitziehen
    pub fn air(&self) -> (u64, u32) {
        self.seen
    }
    /// Ein Bild weiter. `dt`: Sekunden für die Teilchen, `fresh`: eine andere Welt
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, how: (Level, bool), dt: f32, fresh: bool) -> Result<()> {
        let (level, live) = how;
        if level != self.level {
            (self.level, self.budget) = (level, Budget::new(level));
            (self.slots, self.img) = (vec![], None);
        }
        if fresh {
            self.slots.iter_mut().for_each(|s| s.id = 0);
        }
        self.now.clear();
        self.seen = (0, 0);
        let most = level.of([0, 1, 2, 3, 4]);
        let flows = &x.v.effects.flows[..x.v.effects.flows.len().min(most)];
        self.idle = if flows.is_empty() { self.idle + x.v.dt } else { 0.0 };
        if flows.is_empty() {
            if self.idle > KEEP {
                (self.slots, self.img) = (vec![], None);
            }
            return Ok(());
        }
        for (i, f) in flows.iter().enumerate() {
            let k = match self.slots.iter().position(|s| s.id == f.id) {
                Some(k) => k,
                None => {
                    let free = |s: &Slot| flows.iter().all(|o| o.id != s.id);
                    let k = self.slots.iter().position(free).unwrap_or(self.slots.len());
                    if k == self.slots.len() {
                        self.slots.push(Slot::new(&cmd.gpu, cells(level))?);
                    }
                    self.slots[k].begin(f);
                    k
                }
            };
            self.slots[k].follow(f, dt);
            self.now.push((k, i));
        }
        self.make_room(cmd, x)?;
        if dt > 0.0 || self.now.iter().any(|(k, _)| !self.slots[*k].is_ready()) {
            self.budget.learn(&cmd.gpu.timings.lock());
            let owed: Vec<_> = self.now.iter().map(|(k, _)| self.slots[*k].owed).collect();
            let turn = self.budget.choose(&owed, live);
            if !turn.is_empty() {
                self.step(cmd, x, &turn);
            }
        }
        let ready = self.now.iter().filter(|(k, _)| self.slots[*k].is_ready());
        let all: Vec<GridGpu> = ready.map(|(k, i)| self.slots[*k].to_see(&flows[*i])).collect();
        if !all.is_empty() {
            self.seen = (cmd.data(&all), all.len() as u32);
        }
        Ok(())
    }
    /// Bildpunkte je Kante, die sich einen Blick durch den Rauch teilen, und die Größe des Bildes dafür
    fn grain(&self, x: &Ctx) -> (u32, [u32; 2]) {
        let every = if self.level == Level::Ultra { 1 } else { 2 };
        (every, x.t.res.map(|r| r.div_ceil(every)))
    }
    fn make_room(&mut self, cmd: &Cmd, x: &Ctx) -> Result<()> {
        let (_, [w, h]) = self.grain(x);
        let had = self.img.as_ref().map_or([0; 2], |i| [i.w(), i.h()]);
        if had[0] < w || had[1] < h {
            let d = ImageDesc::d2("smoke in view", F16, had[0].max(w), had[1].max(h));
            self.img = Some(cmd.gpu.image(&d.storage())?);
        }
        Ok(())
    }
    /// Die Gitter `turn` rechnen nebeneinander, damit sie sich das Warten zwischen den Schritten teilen
    fn step(&mut self, cmd: &mut Cmd, x: &Ctx, turn: &[usize]) {
        let v = x.v;
        cmd.scope("flow", |cmd| {
            let grid = |i: &usize| {
                let (k, f) = self.now[*i];
                (k, cmd.data(&[self.slots[k].to_step(cmd, &v.effects.flows[f], &v.treads)]))
            };
            let todo: Vec<_> = turn.iter().map(grid).collect();
            let pass = |pipe: Pipe, turn: u32, groups: Groups, args: &dyn Fn(&Slot) -> [Arg; 4]| {
                self.pass(cmd, x, &todo, (pipe, turn, groups), args);
            };
            let p = &self.pipes;
            pass(p.scan, 0, |n| [n[1].div_ceil(8), n[2].div_ceil(8), 1], &none);
            pass(p.scan, 1, |n| [n[0].div_ceil(8), n[2].div_ceil(8), 1], &none);
            pass(p.scan, 2, |n| [n[0].div_ceil(8), n[1].div_ceil(8), 1], &none);
            pass(p.doors, 0, CUBE, &none);
            pass(p.go, 0, CUBE, &|s| {
                let (a, b) = (s.at, 1 - s.at);
                [Read(&s.vel[a]), Write(&s.vel[b]), Read(&s.stuff[a]), Write(&s.stuff[b])]
            });
            pass(p.spin, 0, CUBE, &|s| [Read(&s.vel[1 - s.at]), Write(&s.spin), No, No]);
            pass(p.push, 0, CUBE, &|s| {
                let (a, b) = (s.at, 1 - s.at);
                [Read(&s.vel[b]), Read(&s.spin), Read(&s.stuff[b]), Write(&s.vel[a])]
            });
            pass(p.gap, 0, CUBE, &|s| [Read(&s.vel[s.at]), No, Read(&s.stuff[1 - s.at]), No]);
            for _ in 0..self.level.of([0, 8, 10, 12, 16]) {
                for half in 0..2 {
                    pass(p.press, half, |n| [n[0].div_ceil(8), n[1].div_ceil(4), n[2].div_ceil(4)], &none);
                }
            }
            pass(p.settle, 0, CUBE, &|s| [Read(&s.vel[s.at]), Write(&s.vel[1 - s.at]), No, No]);
            pass(p.light, 0, |n| n.map(|n| n.div_ceil(8)), &|s| {
                let (a, b) = (s.at, 1 - s.at);
                [Read(&s.light[a]), Write(&s.light[b]), Read(&s.stuff[b]), No]
            });
            // Lesen darf danach jeder: die Teilchen, der Blick hindurch
            for (k, _) in &todo {
                let s = &self.slots[*k];
                cmd.sampled(&[&s.vel[1 - s.at], &s.stuff[1 - s.at], &s.light[1 - s.at]]);
            }
            cmd.barrier();
        });
        for i in turn {
            self.slots[self.now[*i].0].stepped();
        }
    }
    fn pass(
        &self,
        cmd: &Cmd,
        x: &Ctx,
        todo: &[(usize, u64)],
        (pipe, turn, groups): (Pipe, u32, Groups),
        args: &dyn Fn(&Slot) -> [Arg; 4],
    ) {
        let slot = |k: usize| &self.slots[k];
        cmd.barrier();
        for arg in todo.iter().flat_map(|(k, _)| args(slot(*k))) {
            match arg {
                No => {}
                Read(i) => _ = cmd.sampled(&[i]),
                Write(i) => _ = cmd.storage(&[i]),
            }
        }
        for (k, g) in todo {
            let [a, b, c, d] = args(slot(*k)).map(Arg::index);
            let push = Push { f: x.f, g: *g, a, b, c, d, turn, ..Zeroable::zeroed() };
            cmd.dispatch(x.pl.get(pipe), &push, groups(slot(*k).n));
        }
    }
    fn push(&self, x: &Ctx, pane: u32) -> Push {
        let (every, size) = self.grain(x);
        let (g, n) = self.seen;
        let depth = x.t.depth[x.cur].tex;
        Push { f: x.f, g, n, depth, pane, size, every, fine: self.budget.fine, ..Zeroable::zeroed() }
    }
    /// Der Blick durch den Rauch, bevor die Teilchen gezeichnet werden
    pub fn view(&self, cmd: &mut Cmd, x: &Ctx, pane: u32) {
        let Some(img) = self.img.as_ref().filter(|_| self.any()) else { return };
        cmd.scope("smoke", |cmd| {
            let push = Push { b: img.rw[0], ..self.push(x, pane) };
            cmd.barrier();
            cmd.storage(&[img]);
            cmd.dispatch_px(x.pl.get(self.pipes.view), &push, push.size[0], push.size[1]);
            cmd.sampled(&[img]);
        });
    }
    /// Läuft mitten im Zeichnen der Teilchen
    pub fn draw(&self, c: &Cmd, x: &Ctx, pane: u32) {
        let Some(img) = self.img.as_ref().filter(|_| self.any()) else { return };
        c.bind(x.pl.get(self.pipes.draw), &Push { a: img.tex, ..self.push(x, pane) });
        c.draw(3, 1);
    }
}
