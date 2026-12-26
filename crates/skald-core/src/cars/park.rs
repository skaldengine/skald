use super::{Garage, Vehicle, noise::Noise, parts::Hold};
use crate::world::World;
use anyhow::Result;

impl Garage {
    pub fn one(&self, id: u32) -> Option<&Vehicle> {
        self.cars.get(&id).or_else(|| self.parked.get(&id))
    }
    pub fn one_mut(&mut self, id: u32) -> Option<&mut Vehicle> {
        self.cars.get_mut(&id).or_else(|| self.parked.get_mut(&id))
    }
    fn park(&mut self, id: u32, w: &mut World) {
        let Some(mut v) = self.cars.remove(&id) else { return };
        let (pos, rot) = (v.car.origin(), v.car.s.rot);
        v.car.place(pos, rot, 0.0);
        v.noise.silence(id, &mut w.audio);
        v.noise = Noise::default();
        w.phys.clear(id);
        let lost: Vec<u32> = v.parts.iter().filter(|p| p.hold == Hold::Off).map(|p| p.thing).collect();
        for t in v.things().filter(|t| !lost.contains(t)) {
            w.get_mut(t).into_iter().for_each(|e| e.visible = false);
        }
        self.parked.insert(id, v);
    }
    fn start(&mut self, id: u32, w: &mut World) -> Result<()> {
        let (Some(v), Some(e)) = (self.parked.get_mut(&id), w.get(id)) else { return Ok(()) };
        let (pos, rot) = (e.pos, e.rot.normalize());
        w.phys.car(id, &v.make.desc, pos, rot)?;
        w.phys.car_alone(id, v.ahead.as_ref().is_some_and(|a| a.guess));
        v.car.place(pos, rot, 0.0);
        v.through = false;
        v.lap.moved();
        let things: Vec<u32> = v.things().collect();
        self.cars.extend(self.parked.remove_entry(&id));
        self.show(w);
        for t in things {
            w.get_mut(t).into_iter().for_each(|e| e.prev = e.xform());
        }
        Ok(())
    }
}
impl World {
    pub(crate) fn park(&mut self, id: u32, off: bool) -> Result<()> {
        let changes = |g: &Garage| if off { g.cars.contains_key(&id) } else { g.parked.contains_key(&id) };
        let Some(mut g) = self.garage.take_if(|g| changes(&**g)) else { return Ok(()) };
        let done = if off {
            g.park(id, self);
            Ok(())
        } else {
            g.start(id, self)
        };
        self.garage = Some(g);
        done
    }
}
