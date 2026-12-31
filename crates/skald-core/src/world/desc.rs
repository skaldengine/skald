use super::{Entity, World};
use crate::scene::{EffectRef, EntityDesc, Scale, object::Place};
use glam::EulerRot;

impl Entity {
    fn desc(&self) -> EntityDesc {
        let solid = self.body.as_ref();
        let figure = self.char.as_ref();
        let clothes = figure.is_some_and(|c| c.desc.model == self.model);
        EntityDesc {
            name: self.name.clone(),
            model: if clothes { String::new() } else { self.model.clone() },
            character: figure.map(|c| c.name.clone()),
            snow: self.snow,
            glow: self.glow,
            tint: self.tint,
            dirt: self.dirt,
            dirt_color: self.dirt_color,
            paint: self.paint.as_deref().cloned().unwrap_or_default(),
            shade: self.shade.as_deref().cloned().unwrap_or_default(),
            visible: self.visible,
            wind: self.wind,
            rt: self.rt,
            rt_detail: self.rt_detail,
            shelter: self.shelter,
            far: self.far,
            collider: solid.map(|b| (*b.desc).clone()),
            mass: solid.map_or(0.0, |b| b.mass),
            falls: self.falls,
            breaks: self.breaks,
            boat: self.boat.as_deref().cloned(),
            plane: self.plane.as_ref().map(|p| (*p.desc).clone()),
            tags: self.tags.clone(),
            light: self.light.clone(),
            channels: (1..=8).filter(|k| self.channels & 1 << (k - 1) != 0).collect(),
            mark: self.mark,
            fire: self.fire.clone(),
            mist: self.mist,
            effect: self.effect.clone().map(EffectRef::Full),
            origin: self.origin.clone(),
            sound: self.sound.clone(),
            climb: self.climb,
            ladder: self.ladder.clone(),
            rope: self.rope.as_ref().map(|r| r.desc.clone()),
            sprite: self.sprite.as_ref().map(|s| s.desc.clone()),
            body: self.body2.as_ref().map(|b| b.desc.clone()),
            parts: self.parts.as_deref().cloned().unwrap_or_default(),
            ..Default::default()
        }
    }
}
impl World {
    pub fn desc_of(&self, id: u32) -> Option<EntityDesc> {
        let e = self.get(id)?;
        let Place { pos, rot, scale } = self.place_now(id);
        let (yaw, pitch, roll) = rot.to_euler(EulerRot::YXZ);
        let turn = [yaw, pitch, roll].map(f32::to_degrees);
        let rot = e.char.as_ref().map_or(turn, |c| [c.yaw.rem_euclid(360.0), 0.0, 0.0]);
        let mut d = EntityDesc { pos, rot, scale: Scale::Each(scale.into()), ..e.desc() };
        if let Some(car) = self.garage.as_ref().and_then(|g| g.cars.get(&id)) {
            let desc = &car.stock.desc;
            d.car = Some(car.stock.name.clone());
            d.model = if d.model == desc.model { String::new() } else { d.model };
            d.paint.retain(|from, to| desc.paint.get(from) != Some(to));
        }
        Some(d)
    }
}
