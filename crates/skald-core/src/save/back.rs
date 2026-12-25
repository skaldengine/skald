//! Nach dem Laden: Dinge einer Szene oder Zone so hinstellen, wie der Spielstand sie beschreibt.
use super::{
    flat::{LINKS, MAPS},
    hang::{Entry, left_out},
    line::JOINTS,
    room::VOLUMES,
    thing::put_on,
};
use crate::{scene::EntityDesc, world::World};
use glam::Vec3;
use serde_json::Value;
use std::collections::HashMap;

impl World {
    pub(crate) fn restore_place(&mut self, place: &str) {
        if self.others.follows() {
            return;
        }
        let saved = self.store.get("_world").and_then(|w| w.get(place)).and_then(Value::as_object).cloned();
        let Some(saved) = saved else { return };
        let mut ids: HashMap<String, u32> =
            self.memory.base.get(place).into_iter().flatten().map(|(id, k, _)| (k.clone(), *id)).collect();
        if let Some(m) = saved.get(MAPS) {
            self.put_maps(m);
        }
        if let Some(l) = saved.get(LINKS) {
            self.put_links(l);
        }
        // Was gerissen ist, zieht an nichts mehr, wenn die Dinge an ihren Platz kommen
        if let Some(l) = saved.get(JOINTS) {
            self.put_lines(place, l);
        }
        if let Some(v) = saved.get(VOLUMES) {
            self.put_volumes(place, v);
        }
        let mut known = self.carriers(&saved, &ids);
        let lost = left_out(&saved, &known);
        // Zuerst alles, was fehlt: Es kann etwas anderes tragen
        for (k, d) in saved.iter().filter_map(|(k, v)| Some((k, v.get("new")?))) {
            if !ids.contains_key(k)
                && !lost.contains(&k[..])
                && let Some(id) = self.revive(d)
            {
                ids.insert(k.clone(), id);
                known.insert(k, id);
            }
        }
        let (mut gone, mut todo) = (vec![], vec![]);
        for (k, v) in saved.iter().filter(|s| ![MAPS, LINKS, JOINTS, VOLUMES].contains(&&s.0[..])) {
            // Steht nicht mehr in der Szene, das Spiel ist neuer als der Spielstand
            let (Some(m), Some(id)) = (v.as_object(), ids.get(k).copied()) else { continue };
            if m.contains_key("gone") {
                gone.push(id);
            } else {
                todo.push((id, &k[..], m));
            }
        }
        let wants = self.saved_links(&todo, &known);
        self.let_go_moved(&wants);
        let had: Vec<(bool, Vec3)> = todo.iter().map(|(id, _, m)| self.put_values(*id, m)).collect();
        self.hang_again(&wants);
        self.settle();
        for ((id, _, m), had) in todo.iter().zip(had) {
            self.put_back(*id, m, had);
        }
        for (id, _, m) in &todo {
            if let Some(on) = m.get("active").and_then(Value::as_bool)
                && let Err(e) = self.activate(*id, on)
            {
                log::warn!("save: {e:#}");
            }
        }
        // Wer ritt, sitzt gleich wieder oben, sobald auch sein Tier steht
        for (id, on) in todo.iter().filter_map(|(id, _, m)| Some((*id, m.get("rides")?.as_str()?))) {
            if let Some(on) = known.get(on)
                && let Err(e) = self.mount(id, *on, 0.0)
            {
                log::warn!("save: {e:#}");
            }
        }
        // Zuletzt: Mit einem Träger geht, was noch an ihm hängt, und manches hatte sich vorher gelöst
        if !gone.is_empty() {
            self.remove_all(&gone);
        }
        self.move_pegs();
    }
    fn revive(&mut self, d: &Value) -> Option<u32> {
        let d: EntityDesc = serde_json::from_value(d.clone()).ok()?;
        self.spawn(&d).inspect_err(|e| log::warn!("a saved entity cannot be placed: {e:#}")).ok()
    }
    fn put_values(&mut self, id: u32, m: &Entry) -> (bool, Vec3) {
        if let Some(n) = m.get("model").and_then(Value::as_str)
            && let Err(e) = self.set_model(id, n)
        {
            log::warn!("save: {e:#}");
        }
        if let Some(s) = m.get("sprite").and_then(|s| serde_json::from_value(s.clone()).ok())
            && let Err(e) = self.redraw(id, s)
        {
            log::warn!("save: {e:#}");
        }
        self.put_look(id, m);
        self.resume_effect(id, m);
        let on = self.get(id).and_then(|e| e.body.as_ref()).is_some_and(|b| b.on);
        if let Some(b) = m.get("body") {
            self.regain_body(id, b);
        }
        let Some(e) = self.get_mut(id) else { return (on, Vec3::ONE) };
        let size = e.scale;
        put_on(e, m);
        (on, size)
    }
    fn put_back(&mut self, id: u32, m: &Entry, (on, size): (bool, Vec3)) {
        let Some(e) = self.get(id) else { return };
        let (loose, boat) = (e.body.as_ref().is_some_and(|b| b.mass > 0.0), e.boat.is_some());
        let (resized, flat) = (e.scale != size, e.body2.is_some());
        if flat {
            let on = m.get("solid").and_then(Value::as_bool).unwrap_or(true);
            self.body_on(id, on);
            return;
        }
        let want = m.get("solid").and_then(Value::as_bool).unwrap_or(on);
        let mut fit = Ok(());
        if on && (!want || loose && resized) {
            fit = self.collider(id, false);
        }
        // Sonst zieht derselbe Körper um: An ihm hängen Gelenke, Räder und der Rumpf eines Boots
        if let Some(i) = self.index(id).filter(|_| loose || boat) {
            self.settle_body(i);
        }
        if want {
            fit = fit.and_then(|()| self.collider(id, true));
        }
        // Ein Ding ohne Körper ist besser als ein Spielstand, der sich nicht laden lässt
        if let Err(e) = fit {
            log::warn!("save: {e:#}");
        }
        self.break_again(id, m);
        self.burn_again(id, m);
        self.drive_again(id, m);
        self.put_moor(id, m);
    }
}
