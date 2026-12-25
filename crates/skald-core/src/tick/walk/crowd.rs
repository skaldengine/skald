use super::long;
use crate::world::{Char, Entity};
use glam::{Quat, Vec3};

struct Other {
    id: u32,
    pos: Vec3,
    radius: f32,
    height: f32,
    weight: f32,
    half: Option<Vec3>,
}
impl Other {
    fn blocks(&self, e: &Entity, c: &Char) -> bool {
        let up = self.pos.y - e.pos.y;
        let room = if up > 0.0 { c.desc.height * e.scale.y } else { self.height };
        self.id != e.id && self.id != c.pair && up.abs() <= room.min(3.0)
    }
}
pub(super) struct Others {
    all: Vec<Other>,
    most: f32,
}
impl Others {
    pub fn new(entities: &[Entity], chars: &[usize]) -> Self {
        let mut all = Vec::with_capacity(chars.len());
        let mut most = 0f32;
        for e in chars.iter().map(|i| &entities[*i]) {
            let c = e.char.as_ref().unwrap();
            if !(e.stands() && c.mount.is_none()) {
                continue;
            }
            let (radius, half) = (c.desc.radius * e.scale.x, long::reach(e, c));
            most = most.max(radius + half.map_or(0.0, Vec3::length));
            let (height, weight) = (c.desc.height * e.scale.y, c.desc.weight);
            all.push(Other { id: e.id, pos: e.pos, radius, height, weight, half });
        }
        all.sort_by(|a, b| a.pos.x.total_cmp(&b.pos.x).then(a.id.cmp(&b.id)));
        Self { all, most }
    }
    pub fn way(&self, e: &Entity, root: Vec3, dt: f32) -> Vec3 {
        let (s, c) = (e.scale.x, e.char.as_ref().unwrap());
        let (radius, half) = (c.desc.radius * s, long::reach(e, c));
        let mut lunge = Quat::from_rotation_y(c.yaw.to_radians()) * root;
        let reach = self.most + radius + half.map_or(0.0, Vec3::length) + c.desc.gap * s + lunge.length();
        let near = |o: &&Other| (o.pos.z - e.pos.z).abs() <= reach && o.blocks(e, c);
        let from = self.all.partition_point(|o| o.pos.x < e.pos.x - reach);
        let row = &self.all[from..];
        let row = &row[..row.partition_point(|o| o.pos.x <= e.pos.x + reach)];
        let row = if c.solid { row } else { &[] };
        for o in row.iter().filter(near) {
            let to = long::between(e.pos, half, o.pos, o.half);
            let (d, room) = (to.length(), to.length() - radius - o.radius - c.desc.gap * s);
            if d < 1e-3 {
                continue;
            }
            let into = lunge.dot(to / d);
            if into > 0.6 * lunge.length() && into > room {
                lunge -= to / d * (into - room.max(0.0));
            }
        }
        let mut mv = c.vel * dt + lunge;
        for o in row.iter().filter(near) {
            let d = -long::between(e.pos, half, o.pos, o.half);
            let gap = radius + o.radius - d.length();
            if gap > 0.0 {
                mv += d.normalize_or(Vec3::X) * gap * (o.weight / (o.weight + c.desc.weight)) * 0.6;
            }
        }
        mv.y = 0.0;
        mv
    }
}
