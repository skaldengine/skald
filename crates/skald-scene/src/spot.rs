//! Lage eines Prefabs in der Welt: Orte wandern und drehen sich mit ihm, Maße wachsen.
use super::{EntityDesc, PrefabDesc, Scale, quat_deg};
use glam::{EulerRot, Quat, Vec2, Vec3, Vec3Swizzles};
use skald_render::WaterDesc;

pub(super) struct Spot {
    pos: Vec3,
    pub rot: Quat,
    deg: [f32; 3],
    pub scale: f32,
}
impl Spot {
    pub fn new(d: &PrefabDesc) -> Self {
        Self { pos: d.pos, rot: quat_deg(d.rot), deg: d.rot, scale: d.scale }
    }
    pub fn point(&self, p: Vec3) -> Vec3 {
        self.pos + self.rot * (p * self.scale)
    }
    /// In der Ebene, nur um die Senkrechte gedreht
    pub fn flat(&self, p: Vec2) -> Vec2 {
        let q = Quat::from_rotation_y(self.deg[0].to_radians()) * Vec3::new(p.x, 0.0, p.y);
        self.pos.xz() + q.xz() * self.scale
    }
    pub fn turn(&self, r: [f32; 3]) -> [f32; 3] {
        // Um die Senkrechte gedreht bleibt jede Zahl genau, wie sie im Text steht
        if self.deg[1] == 0.0 && self.deg[2] == 0.0 {
            return [r[0] + self.deg[0], r[1], r[2]];
        }
        let (y, x, z) = (self.rot * quat_deg(r)).to_euler(EulerRot::YXZ);
        [y, x, z].map(f32::to_degrees)
    }
    pub fn size(&self, s: Scale) -> Scale {
        match s {
            Scale::One(s) => Scale::One(s * self.scale),
            Scale::Flat(s) => Scale::Flat(s.map(|s| s * self.scale)),
            Scale::Each(s) => Scale::Each(s.map(|s| s * self.scale)),
        }
    }
    /// Kanten in x und z von etwas, das immer gerade in der Welt liegt: Eine Vierteldrehung vertauscht sie
    fn sides(&self, [x, z]: [f32; 2]) -> [f32; 2] {
        let quarter = (self.deg[0] / 90.0).round();
        let across = (self.deg[0] - quarter * 90.0).abs() < 1.0 && quarter as i32 % 2 != 0;
        (if across { [z, x] } else { [x, z] }).map(|s| s * self.scale)
    }
    pub fn water(&self, w: &WaterDesc) -> WaterDesc {
        let mut w = w.clone();
        (w.pos, w.size) = (self.point(w.pos), self.sides(w.size));
        for q in &mut w.path {
            let v = self.point(Vec3::new(q[0], q[1], q[2]));
            *q = [v.x, v.y, v.z, q[3] * self.scale];
        }
        w.fill.iter_mut().for_each(|p| *p = self.point(*p));
        for s in &mut w.springs {
            (s.pos, s.vel, s.radius) = (self.point(s.pos), self.rot * s.vel, s.radius * self.scale);
        }
        w.top.iter_mut().chain(&mut w.bottom).for_each(|y| *y = self.pos.y + *y * self.scale);
        if let Some(s) = &mut w.sim {
            s.center = s.center.map(|c| self.flat(c.into()).into());
            s.size = s.size.map(|x| self.sides(x));
        }
        if let Some(s) = &mut w.swell {
            s.dir -= self.deg[0];
        }
        w
    }
}
impl EntityDesc {
    /// Orte in der Welt, die ein Ding nennt, ohne dort zu stehen: das Ziel seiner Lampe, das andere Ende seines Seils
    pub(super) fn aims(&mut self) -> impl Iterator<Item = &mut Vec3> {
        let light = self.light.iter_mut().filter_map(|l| l.target.as_mut());
        light.chain(self.rope.iter_mut().filter_map(|r| r.end.as_mut()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ChainDesc, ClothDesc, LightDesc, MistDesc, RopeDesc, SceneDesc, VolumeDesc};
    use skald_render::{SimDesc, SpringDesc};

    fn camp() -> SceneDesc {
        let lamp = LightDesc { target: Some(Vec3::X), ..Default::default() };
        let rope = RopeDesc { end: Some(Vec3::Z), ..Default::default() };
        let thing = EntityDesc { light: Some(lamp.clone()), rope: Some(rope), ..Default::default() };
        let pool = WaterDesc {
            size: [4.0, 2.0],
            sim: Some(SimDesc { center: Some([1.0, 0.0]), size: Some([2.0, 1.0]), ..Default::default() }),
            springs: vec![SpringDesc { pos: Vec3::X, vel: Vec3::X, ..Default::default() }],
            fill: vec![Vec3::X],
            top: Some(1.0),
            ..Default::default()
        };
        SceneDesc {
            entity: vec![thing],
            light: vec![lamp],
            water: vec![pool],
            mist: vec![MistDesc { rot: [10.0, 0.0, 0.0], ..Default::default() }],
            rope: vec![ChainDesc { a: "x".into(), from: Vec3::X, to: Vec3::X, ..Default::default() }],
            cloth: vec![ClothDesc::default()],
            volume: vec![VolumeDesc::default()],
            ..Default::default()
        }
    }
    fn near(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-4
    }
    #[test]
    fn everything_in_a_prefab_moves_turns_and_stands_on_the_ground() {
        let mut s = SceneDesc::default();
        let (pos, rot) = (Vec3::new(10.0, 1.0, 0.0), [90.0, 0.0, 0.0]);
        let d = PrefabDesc { prefab: "camp".into(), name: String::new(), pos, rot, scale: 2.0, ground: true };
        s.put(&camp(), &d, None);
        assert!(s.settle(|x, _| x));
        // Der Boden ist bei x = 10 zehn Meter hoch. x zeigt nach der Drehung nach -z, z nach x
        let x = Vec3::new(10.0, 11.0, -2.0);
        let e = &s.entity[0];
        assert!(near(e.light.as_ref().unwrap().target.unwrap(), x) && near(s.light[0].target.unwrap(), x));
        assert!(near(e.rope.as_ref().unwrap().end.unwrap(), Vec3::new(12.0, 11.0, 0.0)));
        let w = &s.water[0];
        assert!(near(w.springs[0].pos, x) && near(w.fill[0], x) && near(w.springs[0].vel, Vec3::NEG_Z));
        assert_eq!((w.size, w.top), ([4.0, 8.0], Some(13.0)));
        let sim = w.sim.as_ref().unwrap();
        let [cx, cz] = sim.center.unwrap();
        assert!(near(Vec3::new(cx, 0.0, cz), Vec3::new(10.0, 0.0, -2.0)) && sim.size == Some([2.0, 4.0]));
        assert_eq!(s.mist[0].rot, [100.0, 0.0, 0.0]);
        assert_eq!([s.cloth[0].pos.y, s.volume[0].pos.y], [11.0; 2]);
        // Ein Ende an einem Ding zählt in dessen Achsen, das freie steht in der Welt
        assert!(near(s.rope[0].from, Vec3::X * 2.0) && near(s.rope[0].to, x), "{:?}", s.rope[0]);
    }
}
