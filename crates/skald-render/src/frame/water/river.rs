//! Strömung um Steine und Figuren, im Fenster vor der Kamera. Dazu Gischt, wo Wasser aufprallt.
use super::{
    super::{Ctx, mips::mips, pipes::veil},
    lake::{CELL, Lake, RINGS, SPRAY, Window},
    swash::Swash,
};
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use skald_gpu::{Cmd, Pipe, Pipelines};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RiverPush {
    f: u64,
    falls: u64,
    spray: u64,
    corner: [f32; 2],
    cell: f32,
    dt: f32,
    shift: [f32; 2],
    falls_n: u32,
    fresh: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    flow_map: u32,
    n: u32,
    pad: f32,
    /// Zähler, aus dem gewürfelt wird
    turn: u32,
    /// Verschiebung der Welt seit dem letzten Bild
    moved: [f32; 2],
}

pub struct River {
    ground: Pipe,
    advect: Pipe,
    divergence: Pipe,
    relax: Pipe,
    project: Pipe,
    surf: Pipe,
    spray_step: Pipe,
    spray: Pipe,
}
impl River {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "river.slang";
        Self {
            ground: pl.compute(file, "ground"),
            advect: pl.compute(file, "advect"),
            divergence: pl.compute(file, "divergence"),
            relax: pl.compute(file, "relax"),
            project: pl.compute(file, "project_flow"),
            surf: pl.compute(file, "surf"),
            spray_step: pl.compute(file, "spray_step"),
            spray: pl.add(veil("spray", file, ["spray_vs", "spray_fs"])),
        }
    }

    pub fn record(&self, cmd: &Cmd, x: &Ctx, lake: &mut Lake, win: &Window, moving: Option<&Swash>) {
        // Steht die Uhr, steht das Wasser. Sonst zeigte ein Bild aus vielen Durchgängen Schaum, der im Spiel erst
        // Sekunden später da ist
        if x.last.still(x.v) && !win.fresh && win.shift == [0.0; 2] && win.moved == Vec2::ZERO {
            return;
        }
        let base = RiverPush {
            f: x.f,
            falls: lake.falls.addr,
            spray: lake.river.spray.addr,
            corner: win.corner.into(),
            cell: CELL,
            dt: if win.fresh { 0.06 } else { x.last.passed(x.v).min(0.05) },
            shift: win.shift,
            falls_n: lake.falls_n,
            fresh: win.fresh as u32,
            flow_map: lake.flow.tex,
            n: SPRAY,
            turn: win.age,
            moved: win.moved.into(),
            ..Zeroable::zeroed()
        };
        self.ground(cmd, x, lake, &base);
        // Nach einem Schnitt laufen zwei Sekunden vorweg, damit die Wirbel schon da sind
        // Ohne Flüsse kommt alles aus dem Fenster für bewegtes Wasser
        let alone = moving.is_some() && lake.set.list.iter().all(|w| w.path.is_empty());
        let warm = if win.fresh && !alone { 36 } else { 1 };
        for k in 0..warm {
            let base = if k == 0 { base } else { RiverPush { shift: [0.0; 2], moved: [0.0; 2], fresh: 0, ..base } };
            if !alone {
                self.flow(cmd, x, lake, &base, if win.fresh { 25 } else { 17 });
            }
            let hit = &lake.river.hit;
            if k == 0 || k + 1 == warm || k % 8 == 0 {
                if let Some(s) = moving {
                    self.surf(cmd, x, lake, s, &base, alone);
                }
                cmd.blit(&hit[0], &hit[1]);
                mips(cmd, &hit[1]);
                cmd.sampled(&[&hit[1]]);
            }
            cmd.barrier();
            let ground = lake.river.ground[lake.river.at].tex;
            let push = RiverPush {
                a: hit[1].tex,
                c: ground,
                pad: moving.is_some() as u32 as f32,
                turn: win.age.wrapping_mul(36) + k,
                ..base
            };
            cmd.dispatch(x.pl.get(self.spray_step), &push, [SPRAY.div_ceil(64), 1, 1]);
            cmd.barrier();
        }
        cmd.sampled(&[&lake.river.flow[0]]);
    }

    /// Brandung und Aufprall aus dem Fenster für bewegtes Wasser dazu
    fn surf(&self, cmd: &Cmd, x: &Ctx, lake: &Lake, s: &Swash, base: &RiverPush, alone: bool) {
        let rv = &lake.river;
        cmd.storage(&[&rv.hit[0], &rv.flow[0]]);
        let c = if alone { rv.flow[0].rw[0] } else { u32::MAX };
        cmd.dispatch_px(
            x.pl.get(self.surf),
            &RiverPush { spray: s.tide, c, d: rv.hit[0].rw[0], ..*base },
            RINGS,
            RINGS,
        );
        cmd.sampled(&[&rv.flow[0]]);
    }

    /// Grund und Hindernisse abtasten
    fn ground(&self, cmd: &Cmd, x: &Ctx, lake: &mut Lake, base: &RiverPush) {
        let rv = &mut lake.river;
        let (old, new) = (&rv.ground[rv.at], &rv.ground[1 - rv.at]);
        cmd.sampled(&[old]).storage(&[new]);
        let push = RiverPush { a: old.tex, b: new.rw[0], ..*base };
        cmd.dispatch_px(x.pl.get(self.ground), &push, RINGS, RINGS);
        cmd.sampled(&[new]);
        rv.at = 1 - rv.at;
    }

    /// Ein Zeitschritt: mitwandern, Druck in `rounds` Runden ausgleichen und abziehen
    fn flow(&self, cmd: &Cmd, x: &Ctx, lake: &Lake, base: &RiverPush, rounds: usize) {
        let rv = &lake.river;
        let (ground, flow, press, hit) = (rv.ground[rv.at].tex, &rv.flow, &rv.press, &rv.hit[0]);
        let run = |pipe: Pipe, push: RiverPush| {
            cmd.dispatch_px(x.pl.get(pipe), &RiverPush { a: ground, ..push }, RINGS, RINGS);
        };
        cmd.sampled(&[&flow[0], &press[0]]).storage(&[&flow[1]]);
        run(self.advect, RiverPush { b: flow[0].tex, c: press[0].tex, d: flow[1].rw[0], ..*base });
        cmd.sampled(&[&flow[1]]).storage(&[&press[1]]);
        run(self.divergence, RiverPush { b: flow[1].tex, c: press[0].tex, d: press[1].rw[0], ..*base });
        for i in 0..rounds {
            let (from, to) = (&press[1 - (i & 1)], &press[i & 1]);
            cmd.sampled(&[from]).storage(&[to]);
            run(self.relax, RiverPush { c: from.tex, d: to.rw[0], ..*base });
        }
        cmd.sampled(&[&press[0]]).storage(&[&flow[0], hit]);
        let pad = hit.rw[0] as f32;
        run(self.project, RiverPush { b: flow[1].tex, c: press[0].tex, d: flow[0].rw[0], pad, ..*base });
    }

    pub fn draw_spray(&self, cmd: &Cmd, x: &Ctx, lake: &Lake, b: u32) {
        let (spray, a) = (lake.river.spray.addr, x.t.depth[x.cur].tex);
        cmd.bind(x.pl.get(self.spray), &RiverPush { f: x.f, spray, a, b, ..Zeroable::zeroed() });
        cmd.draw((SPRAY as f32 * x.crowd.min(1.0)) as u32 * 6, 1);
    }
}
