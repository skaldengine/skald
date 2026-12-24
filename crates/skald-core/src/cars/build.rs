//! Die Werkstatt baut ein Auto um, das schon in der Welt steht: andere Teile, andere Abstimmung.
use super::Vehicle;
use crate::{phys::Phys, world::World};
use anyhow::{Context, Result};
use skald_drive::desc::Tune;
use std::sync::Arc;

impl Vehicle {
    /// Von der Fabrik aus neu gebaut, also ohne alles, was vorher daran geändert war. Geht es nicht, bleibt es, wie es
    /// ist. Neue Reifen bekommt es nur, wenn der Umbau andere verlangt
    pub(super) fn rebuild(&mut self, id: u32, phys: &mut Phys, tunes: Vec<Tune>) -> Result<()> {
        let tunes: Vec<Tune> = tunes.into_iter().filter(|t| !t.is_empty()).collect();
        let make = if tunes.is_empty() { self.stock.clone() } else { Arc::new(self.stock.tuned(&tunes)?) };
        let on = self.car.tyres.each_ref().map(|t| t.desc.clone());
        self.car.rebuild(make.desc.clone(), &on);
        for a in 0..2 {
            let [old, new] = [&self.make, &make].map(|m| if a == 0 { &m.desc.front.tyre } else { &m.desc.rear.tyre });
            if old != new {
                self.car.fit(a, &make.tyres[a]);
                self.tyres[a] = new.clone();
            }
        }
        phys.car_weigh(id, &make.desc);
        // Der Fahrer rechnet neu, wie schnell die Kurven jetzt gehen
        self.driver.iter_mut().for_each(|d| d.forget());
        (self.make, self.tunes) = (make, tunes);
        Ok(())
    }
}
impl World {
    pub fn rebuild_car(&mut self, id: u32, tunes: Vec<Tune>) -> Result<()> {
        let v = self.garage.as_mut().and_then(|g| g.cars.get_mut(&id)).context("the car no longer exists")?;
        v.rebuild(id, &mut self.phys, tunes)
    }
}
