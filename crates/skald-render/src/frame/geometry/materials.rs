use super::{super::Ctx, GeoPush, Geometry, Q_OWN, QUEUE, Task};
use skald_gpu::{Cmd, Pipe, vk};

impl Geometry {
    pub(super) fn surfaces(&self, cmd: &mut Cmd, x: &Ctx, j: &Task, base: &GeoPush) {
        let (pl, t, s) = (x.pl, x.t, &self.sieve);
        let indirect = |cmd: &Cmd, p: Pipe, q: u64| cmd.dispatch_indirect(pl.get(p), base, &s.lists, q * QUEUE);
        let made = |p: &Pipe| pl.get(*p) != vk::Pipeline::null();
        let stuck = self.stuck.filter(|p| self.sticky && made(p));
        let own = self.own.filter(|_| self.mine);
        let own_large = own.map(|o| o.shown[1]).filter(|p| self.own_large && made(p));
        let deep = GeoPush { level: t.depth[x.cur].tex, ..*base };
        let mut lean = None;
        if let Some(o) = own {
            cmd.part("sorting the pixels", pl.desc(o.gather), |cmd| {
                cmd.barrier();
                lean = o.lean.and_then(|p| Some((p, s.lean(cmd, t.res)?)));
                cmd.barrier();
                let blown = lean.is_some() && o.windy;
                let phase = own_large.is_some() as u32 | 2 * lean.is_some() as u32 | 4 * blown as u32;
                let push = GeoPush { phase, ..deep };
                cmd.dispatch_px(pl.get(o.gather), &push, t.res[0], t.res[1]);
            });
        }
        let both = self.rich && stuck.is_none();
        for r in 0..=both as usize {
            let fine = Some(self.slim_fine).filter(|_| self.fine && !self.marked && r == 0);
            let pipe = stuck.or(fine).unwrap_or(self.resolve[r][self.marked as usize]);
            let name = ["without a shader", "without a shader, layers and paint"][r];
            cmd.part(name, pl.desc(pipe), |cmd| {
                cmd.dispatch_px(pl.get(pipe), &GeoPush { phase: 2 * both as u32, ..deep }, t.res[0], t.res[1]);
            });
        }
        if x.v.land.is_some() {
            let land = self.land[self.snowy as usize];
            let p = self.soil.of(self.land_own.map(|l| l.shown), land).find(made).unwrap_or(self.land[0][0]);
            cmd.part("landscape", pl.desc(p), |cmd| cmd.dispatch_px(pl.get(p), base, t.res[0], t.res[1]));
        }
        if j.far.at != 0 {
            let p = self.far.resolve;
            cmd.part("distant trees", pl.desc(p), |cmd| cmd.dispatch_px(pl.get(p), base, t.res[0], t.res[1]));
        }
        if let Some(o) = own {
            cmd.barrier();
            cmd.part("with a shader", pl.desc(o.shown[0]), |cmd| indirect(cmd, o.shown[0], Q_OWN));
            if let Some(p) = own_large {
                let name = "with a shader, layers and paint";
                cmd.part(name, pl.desc(p), |cmd| indirect(cmd, p, Q_OWN + 1));
            }
            if let Some((p, (b, at))) = lean {
                let name = "with a shader, smallest program";
                cmd.part(name, pl.desc(p), |cmd| cmd.dispatch_indirect(pl.get(p), base, b, at));
            }
        }
    }
}
