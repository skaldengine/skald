use super::{
    super::{Birth, Shelf, Thing},
    Op, Seen, View,
};
use glam::Vec3;

const OFTEN: u32 = 10;
const WALK: f32 = 2.0;
const CLOSE: f32 = 10.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Eye {
    pub pos: Vec3,
    pub look: Option<Vec3>,
}
impl From<Vec3> for Eye {
    fn from(pos: Vec3) -> Self {
        Self { pos, look: None }
    }
}
impl Eye {
    fn care(&self, at: Vec3, away: f32) -> f32 {
        let Some(look) = self.look.filter(|_| away > CLOSE) else { return 1.0 };
        let front = (at - self.pos).dot(look) / away;
        let k = ((front + 0.3) / 0.7).clamp(0.0, 1.0);
        0.33 + 0.67 * k * k * (3.0 - 2.0 * k)
    }
}

impl View {
    pub(super) fn choose(&mut self, shelf: &Shelf, eye: &Eye) {
        let eyes: Vec<(usize, Eye)> = [(self.seat, *eye)].into_iter().chain(self.beside.iter().copied()).collect();
        self.want.clear();
        self.seen.resize(shelf.things.len().max(self.seen.len()), Seen::default());
        self.round = self.round.wrapping_add(1).max(1);
        let known = self.active.len() + self.calm.len();
        let (news, end) = shelf.since(self.read);
        self.read = end;
        let mut calm = std::mem::take(&mut self.calm);
        for id in std::mem::take(&mut self.active) {
            self.look(shelf, &eyes, id);
        }
        let still = eyes.len() == self.from.len()
            && eyes.iter().zip(&self.from).all(|(e, from)| e.0 == from.0 && e.1.pos.distance(from.1) < WALK);
        let few = news.filter(|n| self.rest > 0 && n.len() < known * 2 + 500 && still);
        if let Some(ids) = few {
            self.rest -= 1;
            calm.append(&mut self.calm);
            self.calm = calm;
            ids.for_each(|id| self.look(shelf, &eyes, id));
            return;
        }
        self.rest = OFTEN + self.seat as u32 % 8;
        self.from.clear();
        self.from.extend(eyes.iter().map(|e| (e.0, e.1.pos)));
        calm.into_iter().for_each(|id| self.look(shelf, &eyes, id));
        if self.whole {
            (0..shelf.things.len()).for_each(|id| self.look(shelf, &eyes, id as u16));
        } else {
            eyes.iter().for_each(|e| shelf.near(e.1.pos, &mut |id| self.look(shelf, &eyes, id)));
        }
    }
    fn look(&mut self, shelf: &Shelf, eyes: &[(usize, Eye)], id: u16) {
        let Some(s) = self.seen.get_mut(id as usize).filter(|s| s.round != self.round) else { return };
        s.round = self.round;
        let t = shelf.things.get(id as usize).and_then(Option::as_ref);
        let same = t.filter(|t| s.born == 0 || s.born == t.born);
        let whole = self.whole;
        let known = s.known;
        let sees = |t: &Thing, (seat, e): &(usize, Eye)| {
            let range = shelf.plans[t.plan].range * if known { 1.15 } else { 1.0 };
            let near = whole || range <= 0.0 || t.owner == Some(*seat) || t.pos.distance(e.pos) < range;
            t.who >> seat & 1 == 1 && near
        };
        let here = same.is_some_and(|t| eyes.iter().any(|e| sees(t, e)));
        let veiled = same
            .is_some_and(|t| t.veiled != 0 && !whole && !eyes.iter().any(|e| sees(t, e) && t.veiled >> e.0 & 1 == 0));
        let (op, weight) = match same.filter(|_| here) {
            None if !s.known => {
                *s = Seen { round: s.round, ..Default::default() };
                return;
            }
            None if s.leaving && !s.lost => {
                self.active.push(id);
                return;
            }
            None => (Op::Gone, 2.0),
            Some(t) => {
                if s.leaving {
                    (s.base, s.sent, s.leaving) = (0, 0, false);
                }
                s.born = t.born;
                if s.veiled != veiled {
                    (s.base, s.sent, s.veiled) = (0, 0, veiled);
                }
                if s.sent == 0 {
                    s.since = shelf.now;
                }
                let changed = if veiled { t.told } else { t.changed() };
                let news = changed > s.sent || s.lost || s.sent == 0;
                let has = s.base > 0 && changed <= s.base;
                if !news || has {
                    let list = if has { &mut self.calm } else { &mut self.active };
                    list.push(id);
                    return;
                }
                let op = match s.base > 0 && t.at(s.base).is_some() {
                    _ if veiled => Op::Veil,
                    true => Op::Update,
                    false => Op::Full,
                };
                (op, eyes.iter().filter(|e| sees(t, *e)).map(|(k, e)| weight(shelf, t, e, *k)).fold(0.0, f32::max))
            }
        };
        s.urge += weight;
        self.active.push(id);
        self.want.push((s.urge, id, op));
    }
}
fn weight(shelf: &Shelf, t: &Thing, eye: &Eye, seat: usize) -> f32 {
    let away = t.pos.distance(eye.pos);
    let near =
        if t.birth == Birth::State { 8.0 } else { (60.0 / (away + 4.0)).clamp(0.2, 8.0) * eye.care(t.pos, away) };
    let own = if t.owner == Some(seat) { 10.0 } else { 1.0 };
    shelf.plans[t.plan].priority * near * own
}

#[cfg(test)]
mod tests {
    use super::super::super::{Kind, Mirror, Plan, Value};
    use super::*;
    #[test]
    fn what_lies_ahead_comes_more_often() {
        let mut p = Plan::new("body");
        p.add("pos", Kind::Grid(0.01));
        let f = p.fields[1].clone();
        let mut s = Shelf::new(vec![p], 60.0);
        let all: Vec<_> =
            (0..63).map(|k| (s.add(0, Birth::Made(k)).unwrap(), k as f32 / 63.0 * std::f32::consts::TAU)).collect();
        let mut v = View::new(0);
        let mut got = [0u32; 63];
        for step in 1..200 {
            s.now = step * 2;
            for (id, a) in &all {
                let at = Vec3::new(a.sin(), step as f32 * 0.001, a.cos()) * 30.0;
                let mut c = s.plans[0].blank();
                f.kind.pack(&Value::Vector(at), &mut s.texts, &mut c[f.span()]).unwrap();
                s.put(*id, &c);
                s.place(*id, at, u64::MAX, None);
            }
            for (tag, _) in v.pack(&s, Eye { pos: Vec3::ZERO, look: Some(Vec3::Z) }, b"", 70) {
                v.fate(tag, true);
            }
            for (k, (id, _)) in all.iter().enumerate() {
                got[k] += (v.seen[*id as usize].sent == s.now) as u32;
            }
        }
        assert!(got[0] > got[31] * 2 && got[31] > 5, "{got:?}");
    }
    #[test]
    fn calm_things_wait_for_news() {
        let mut p = Plan::new("lamp");
        p.add("on", Kind::Bool);
        p.range = 50.0;
        let f = p.fields[1].clone();
        let mut s = Shelf::new(vec![p], 60.0);
        let ids: Vec<u16> = (0..40).map(|k| s.add(0, Birth::Scene(k)).unwrap()).collect();
        let mut v = View::new(3);
        let mut go = |s: &mut Shelf, x: f32| {
            s.now += 2;
            for (tag, _) in v.pack(s, Vec3::X * x, b"", 2000) {
                v.fate(tag, true);
            }
            (v.active.len(), v.want.len())
        };
        assert_eq!(go(&mut s, 0.0), (40, 40));
        assert_eq!((go(&mut s, 0.0), go(&mut s, 0.5)), ((0, 0), (0, 0)));
        let mut c = s.plans[0].blank();
        f.kind.pack(&Value::Bool(true), &mut s.texts, &mut c[f.span()]).unwrap();
        s.now += 2;
        s.put(ids[7], &c);
        assert_eq!(go(&mut s, 0.5).1, 1);
        s.remove(ids[9]);
        assert_eq!(go(&mut s, 0.5).1, 1);
        assert_eq!(go(&mut s, 200.0).1, 39);
    }
    #[test]
    fn two_people_see_through_one_line() {
        let mut p = Plan::new("lamp");
        p.range = 20.0;
        let mut s = Shelf::new(vec![p], 60.0);
        let ids: Vec<u16> = (0..3).map(|k| s.add(0, Birth::Scene(k)).unwrap()).collect();
        for (k, id) in ids.iter().enumerate() {
            s.place(*id, Vec3::X * [0.0, 500.0, 500.0][k], if k == 2 { 1 << 5 } else { u64::MAX }, None);
        }
        let mut v = View::new(0);
        let mut go = |beside: Vec<(usize, Eye)>| {
            s.now += 2;
            v.beside = beside;
            v.pack(&s, Vec3::ZERO, b"", 2000).into_iter().for_each(|(tag, _)| v.fate(tag, true));
            v.want.len()
        };
        let far = Eye::from(Vec3::X * 500.0);
        assert_eq!(go(vec![]), 1);
        assert_eq!(go(vec![(3, far)]), 1);
        assert_eq!(go(vec![(5, far)]), 1);
        assert_eq!(go(vec![(5, far)]), 0);
        assert_eq!(go(vec![]), 2);
    }
    #[test]
    fn nobody_learns_where_a_veiled_thing_is() {
        let mut p = Plan::new("body");
        p.add("pos", Kind::Grid(0.01));
        p.add("kills", Kind::Whole(0, 99));
        p.hide(|f| f.name != "pos");
        let (at, kills) = (p.fields[1].clone(), p.fields[2].clone());
        let mut s = Shelf::new(vec![p.clone()], 60.0);
        let id = s.add(0, Birth::Made(0)).unwrap();
        s.veil(id, 1 << 2);
        let (mut v, mut m) = (View::new(2), Mirror::new(vec![p.clone()], 60.0));
        let mut dice = crate::line::Dice(4);
        let mut go = |s: &mut Shelf, m: &mut Mirror, x: f32, n: f64| {
            s.now += 2;
            let mut c = s.plans[0].blank();
            at.kind.pack(&Value::Vector(Vec3::X * x), &mut s.texts, &mut c[at.span()]).unwrap();
            kills.kind.pack(&Value::Number(n), &mut s.texts, &mut c[kills.span()]).unwrap();
            s.put(id, &c);
            let mut bytes = 0;
            for (tag, data) in v.pack(s, Vec3::ZERO, b"", 2000) {
                let lost = dice.chance(0.3);
                if !lost {
                    m.read(&data).unwrap();
                }
                v.fate(tag, !lost);
                bytes += data.len();
            }
            bytes
        };
        let know = |m: &Mirror| {
            let c = m.get(id).unwrap();
            (c.veiled(&p, &c.at(1e9, 60.0).unwrap()), m.value(c, 1), m.value(c, 2))
        };
        (0..30).for_each(|k| _ = go(&mut s, &mut m, k as f32, 3.0));
        assert_eq!(know(&m), (true, Value::Vector(Vec3::ZERO), Value::Number(3.0)));
        let still = go(&mut s, &mut m, 40.0, 3.0);
        assert!(go(&mut s, &mut m, 90.0, 3.0) <= still && still < 12, "{still}");
        (0..20).for_each(|_| _ = go(&mut s, &mut m, 50.0, 4.0));
        assert_eq!(know(&m).2, Value::Number(4.0));
        s.veil(id, 0);
        (0..20).for_each(|_| _ = go(&mut s, &mut m, 60.0, 4.0));
        assert_eq!(know(&m), (false, Value::Vector(Vec3::X * 60.0), Value::Number(4.0)));
        s.veil(id, 1 << 2);
        (0..20).for_each(|_| _ = go(&mut s, &mut m, 70.0, 5.0));
        assert_eq!(know(&m), (true, Value::Vector(Vec3::X * 60.0), Value::Number(5.0)));
    }
}
