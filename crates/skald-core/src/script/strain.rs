//! `e:strain{…}`: wie müde, beladen und verletzt eine Figur ist. Man sieht es an ihrer Haltung und ihrem Schritt.
use super::{R, access::attempt, character::figure, entity::Ent, error::bad};
use crate::anim::{Area, Strain};
use mlua::{Lua, LuaSerdeExt, Table, UserDataMethods, Value};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Opts {
    tired: Option<f32>,
    /// kg
    load: Option<f32>,
    /// −1 = linke Hand, 0 = Rücken, 1 = rechte
    side: Option<f32>,
    head: Option<f32>,
    chest: Option<f32>,
    belly: Option<f32>,
    arm_l: Option<f32>,
    arm_r: Option<f32>,
    leg_l: Option<f32>,
    leg_r: Option<f32>,
}
impl Opts {
    /// `weight`: Gewicht der Figur in kg
    fn put(&self, s: &mut Strain, weight: f32) {
        // 0 / 0 aus einem Skript bliebe sonst für immer in der Haltung
        let known = |v: f32| if v.is_nan() { 0.0 } else { v };
        s.tired = self.tired.map_or(s.tired, |v| known(v).clamp(0.0, 1.0));
        s.load = self.load.map_or(s.load, |v| known(v).max(0.0) / weight);
        s.side = self.side.map_or(s.side, |v| known(v).clamp(-1.0, 1.0));
        // In der Reihenfolge von `Area::ALL`
        let sore = [self.head, self.chest, self.belly, self.arm_l, self.arm_r, self.leg_l, self.leg_r];
        for (a, v) in Area::ALL.into_iter().zip(sore) {
            if let Some(v) = v {
                s.set_sore(a, known(v));
            }
        }
    }
}

pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    // Nur die genannten Werte ändern sich, `false` nimmt alles weg. Gibt zurück, was jetzt gilt
    m.add_method("strain", |lua: &Lua, t, o: Value| -> R<Table> {
        let (o, clear) = match o {
            Value::Nil => (Opts::default(), false),
            Value::Boolean(false) => (Opts::default(), true),
            v => (lua.from_value(v)?, false),
        };
        let (s, load) = attempt(lua, |w| {
            let Some(e) = w.get_mut(t.0) else { return bad("the character no longer exists") };
            let scale = e.scale.x;
            let c = figure(e)?;
            if !c.anim.rig.human() {
                return bad("e:strain needs a character with a human skeleton");
            }
            let weight = (c.desc.weight * scale.powi(3)).max(1e-3);
            let s = &mut c.anim.life.strain;
            if clear {
                s.clear();
            }
            o.put(s, weight);
            Ok((s.clone(), s.load * weight))
        })?;
        let out = lua.create_table()?;
        (out.set("tired", s.tired)?, out.set("load", load)?, out.set("side", s.side)?);
        for a in Area::ALL {
            out.set(a.name(), s.sore(a))?;
        }
        Ok(out)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_what_is_named_changes() {
        let mut s = Strain::default();
        Opts { load: Some(40.0), leg_r: Some(2.0), ..Default::default() }.put(&mut s, 80.0);
        Opts { tired: Some(0.3), ..Default::default() }.put(&mut s, 80.0);
        assert_eq!((s.tired, s.load, s.side), (0.3, 0.5, 0.0));
        assert_eq!((s.sore(Area::Leg(1)), s.sore(Area::Leg(0))), (1.0, 0.0));
        s.clear();
        assert!(s.load == 0.0 && s.sore(Area::Leg(1)) == 0.0);
        let none = Some(f32::NAN);
        Opts { tired: none, load: none, side: none, head: none, ..Default::default() }.put(&mut s, 80.0);
        assert_eq!((s.tired, s.load, s.side, s.sore(Area::Head)), (0.0, 0.0, 0.0, 0.0));
    }
}
