//! Zu Fuß: vorausschauen und entscheiden, was vor der Figur liegt und wie sie darüberkommt.
use super::{
    Frame, Free, Go, Travel,
    ctx::{Ctx, Me, damp, dir_of, level},
    ledge::Lip,
    rope::Swing,
    rungs::Rungs,
    squeeze::Squeeze,
    swim::Swim,
    wall::Wall,
};
use glam::Vec3;

/// So hoch zieht sie sich ohne Sprung hinauf, und so hoch erreicht sie eine Kante im Sprung
const LOW: f32 = 1.3;
const HIGH: f32 = 2.3;
const LEAP: f32 = 3.15;
/// Ab hier hält sie nichts mehr auf, m/s abwärts
const LOST: f32 = 13.0;

impl Travel {
    pub(super) fn on_foot(&mut self, me: &mut Me, cx: &Ctx, f: &mut Frame) -> Option<Go> {
        let s = cx.s;
        self.watch_fall(me, cx);
        if self.opts.swim
            && let Some(w) = Swim::enter(me, cx)
        {
            self.tell("splash", 0.0, me.vel.length());
            return Some(Go::Swim(w));
        }
        if me.grounded || me.sliding {
            self.flight = None;
            let go = if me.grounded { self.on_ground(me, cx) } else { None };
            if go.is_some() {
                self.narrow = 0.0;
                return go;
            }
            self.beam(me, cx, f);
            if me.sliding {
                f.clip = "tr_slide";
                if self.ask.jump {
                    return Some(Go::Jump(level(me.vel) + Vec3::Y * self.opts.jump * s));
                }
            }
            return None;
        }
        self.narrow *= 1.0 - damp(8.0, cx.dt);
        if self.flight.is_some() {
            f.clip = if me.vel.y > -1.5 * s { "tr_jump" } else { "tr_fall" };
        }
        if self.cool > 0.0 || !self.opts.grab || me.vel.y < -LOST {
            return None;
        }
        self.in_air(me, cx)
    }
    /// Fallhöhe mitschreiben und die Landung melden
    fn watch_fall(&mut self, me: &Me, _cx: &Ctx) {
        if me.grounded || me.sliding {
            if let Some(top) = self.top.take() {
                self.tell("land", (top - me.pos.y).max(0.0), self.speed_down);
            }
            self.speed_down = 0.0;
        } else {
            self.top = Some(self.top.map_or(me.pos.y, |t| t.max(me.pos.y)));
            self.speed_down = (-me.vel.y).max(0.0);
        }
    }
    /// Wohin es gehen soll: Stick, sonst Blickrichtung
    fn heading(&self, me: &Me) -> Vec3 {
        let way = self.ask.way();
        if way.length() > 0.2 { way.normalize() } else { dir_of(me.yaw) }
    }
    fn on_ground(&mut self, me: &mut Me, cx: &Ctx) -> Option<Go> {
        let (s, ask) = (cx.s, self.ask);
        let (dir, stick) = (self.heading(me), ask.way().length());
        let speed = level(me.vel).length();
        if stick < 0.2 && !ask.jump && !ask.drop {
            self.push = 0.0;
            return None;
        }
        if ask.drop {
            return self.downward(me, dir, cx);
        }
        let auto = self.opts.auto && stick > 0.4;
        if ask.jump || auto {
            if let Some(r) = Rungs::near(me, dir, ask.jump, cx) {
                return Some(Go::Ladder(r));
            }
            if ask.jump
                && let Some(r) = Swing::near(me, 1.1, cx)
            {
                return Some(Go::Rope(r));
            }
        }
        // Am Rand über einer Leiter dreht sie sich von selbst um und steigt hinunter
        if auto && speed < 3.0 * s && cx.floor(me.pos + dir * 0.45 * s + Vec3::Y * 0.3 * s, 1.2 * s).is_none() {
            if let Some(w) = Rungs::from_top(me, dir, cx) {
                return Some(Go::Way(Box::new(w)));
            }
        }
        let reach = (0.62 + if ask.jump { 0.45 } else { 0.0 } + speed / s * 0.10) * s;
        if ask.jump || (auto && speed > 1.2 * s) {
            let base = me.pos - dir * 0.05 * s;
            let top = if ask.jump { LEAP } else { LOW };
            let all = cx.lips(base, dir, 0.42 * s, top * s, reach);
            if let Some(go) = all.iter().find_map(|l| self.over(me, l, dir, cx)) {
                return Some(go);
            }
        }
        // Bis zur Brust im Wasser: das Ufer ist hoch, aber das Wasser trägt mit
        if (ask.jump || auto)
            && let Some(w) = cx.w.wet(me.pos + Vec3::Y * 0.5 * s)
            && w.y - me.pos.y > 0.7 * s
            && let Some(w) = cx.ashore(me, w.y, dir)
        {
            return Some(Go::Way(Box::new(w)));
        }
        // Gegen eine Wand drücken, an der man klettern kann
        if ask.jump || auto {
            let wall = if self.opts.free == Free::None { None } else { Wall::find(me, dir, self.soil(), cx) };
            if let Some(w) = wall.filter(|w| ask.jump || w.plane.n.dot(dir) < -0.6) {
                self.push += cx.dt;
                if ask.jump || self.push > 0.22 {
                    return Some(Go::Wall(w));
                }
            } else {
                self.push = 0.0;
            }
            if auto && let Some(q) = Squeeze::find(me, dir, cx) {
                return Some(Go::Squeeze(q));
            }
        }
        if ask.jump {
            let v = cx.jump(me, dir, stick, self.opts.jump * s);
            self.tell("jump", 0.0, v.length());
            return Some(Go::Jump(v));
        }
        None
    }
    pub(super) fn soil(&self) -> bool {
        self.opts.free == Free::Soil
    }
    /// Was sich mit dieser Kante machen lässt
    fn over(&self, me: &Me, l: &Lip, dir: Vec3, cx: &Ctx) -> Option<Go> {
        let (s, ask) = (cx.s, self.ask);
        let high = (l.p.y - me.pos.y) / s;
        if l.n.dot(dir) > -0.55 {
            return None;
        }
        let far = level(l.p - me.pos).dot(dir) / s;
        let speed = level(me.vel).length() / s;
        let way = |w| Some(Go::Way(Box::new(w)));
        let sh = cx.shelf(me, l);
        if high <= LOW {
            if (ask.jump || speed > 2.2)
                && let Some(w) = cx.vault(me, l, &sh)
            {
                return way(w);
            }
            let w = sh.room.map(|room| cx.mantle(me, l, room, "step_up")).filter(|w| w.clear(cx, 0.1))?;
            return way(w);
        }
        if !ask.jump || far > 1.15 {
            return None;
        }
        if high <= HIGH
            && let Some(w) = sh.room.map(|room| cx.mantle(me, l, room, "mantle")).filter(|w| w.clear(cx, 0.35))
        {
            return way(w);
        }
        if cx.dangles(l) { way(cx.leap(me, l, "leap")) } else { None }
    }
    /// Hinab: an der Kante hängen, die Leiter hinunter
    fn downward(&mut self, me: &mut Me, dir: Vec3, cx: &Ctx) -> Option<Go> {
        if let Some(w) = Rungs::from_top(me, dir, cx) {
            return Some(Go::Way(Box::new(w)));
        }
        if let Some(w) = Swing::from_top(me, dir, cx) {
            return Some(Go::Way(Box::new(w)));
        }
        let around = [dir, -dir, dir.cross(Vec3::Y), Vec3::Y.cross(dir)];
        let l = around.into_iter().find_map(|d| cx.brink(me, d))?;
        Some(Go::Way(Box::new(cx.let_down(me, &l))))
    }
    /// Im Sprung zugreifen
    fn in_air(&mut self, me: &mut Me, cx: &Ctx) -> Option<Go> {
        let s = cx.s;
        if let Some(r) = Swing::near(me, 0.75, cx) {
            return Some(Go::Rope(r));
        }
        let dir = self.flight.and_then(|v| v.try_normalize()).unwrap_or_else(|| self.heading(me));
        if self.ask.way().dot(dir) < -0.5 || me.vel.y > 3.5 * s {
            return None;
        }
        if let Some(r) = Rungs::near(me, dir, true, cx) {
            return Some(Go::Ladder(r));
        }
        // Wo die Hände in diesem Bild hinkommen
        let base = me.pos + Vec3::Y * (me.vel.y * 0.06).min(0.0);
        let l = cx.lips(base, dir, 1.35 * s, 2.35 * s, 0.75 * s).into_iter().rfind(|l| l.n.dot(dir) < -0.45);
        if let Some(l) = l {
            let low = cx.floor(l.p + l.n * 0.3 * s, 1.9 * s).is_some();
            if !low && cx.dangles(&l) {
                return Some(Go::Way(Box::new(cx.catch(me, &l))));
            }
            let sh = cx.shelf(me, &l);
            if let Some(w) = sh.room.map(|room| cx.mantle(me, &l, room, "mantle")).filter(|w| w.clear(cx, 0.35)) {
                return Some(Go::Way(Box::new(w)));
            }
        }
        if self.opts.free != Free::None
            && let Some(w) = Wall::find(me, dir, self.soil(), cx)
        {
            return Some(Go::Wall(w));
        }
        None
    }
}
