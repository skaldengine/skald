//! Nach dem Laden: Dinge einer Szene oder Zone so hinstellen, wie der Spielstand sie beschreibt.
use super::{
    flat::{LINKS, MAPS},
    line::JOINTS,
    room::VOLUMES,
    thing::{held, put_on},
};
use crate::{scene::EntityDesc, world::World};
use serde_json::{Map, Value};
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
        // Zuerst alles, was fehlt: Es kann etwas anderes tragen
        for (k, d) in saved.iter().filter_map(|(k, v)| Some((k, v.get("new")?))) {
            if !ids.contains_key(k)
                && let Some(id) = self.revive(d)
            {
                ids.insert(k.clone(), id);
            }
        }
        let (mut gone, mut riders) = (vec![], vec![]);
        for (k, v) in saved.iter().filter(|s| ![MAPS, LINKS, JOINTS, VOLUMES].contains(&&s.0[..])) {
            // Steht nicht mehr in der Szene, das Spiel ist neuer als der Spielstand
            let (Some(m), Some(id)) = (v.as_object(), ids.get(k).copied()) else { continue };
            if m.contains_key("gone") {
                gone.push(id);
            } else {
                self.put_back(id, m, &ids);
                riders.extend(m.get("rides").and_then(Value::as_str).map(|on| (id, on)));
            }
        }
        // Wer ritt, sitzt gleich wieder oben, sobald auch sein Tier steht
        for (id, on) in riders {
            let far = || self.memory.base.values().flatten().find(|b| b.1 == on).map(|b| b.0);
            if let Some(on) = ids.get(on).copied().or_else(far)
                && let Err(e) = self.mount(id, on, 0.0)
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
    fn put_back(&mut self, id: u32, m: &Map<String, Value>, ids: &HashMap<String, u32>) {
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
        let known = |k: &str| {
            let mut all = self.memory.base.values().flatten();
            ids.get(k).copied().or_else(|| Some(all.find(|b| b.1 == k)?.0))
        };
        let on_it = m.get("held").map(|h| held(h, known)).or(m.contains_key("free").then_some(None));
        if matches!(on_it, Some(None)) {
            self.let_go(id);
        }
        let Some(e) = self.get_mut(id) else { return };
        let (loose, boat) = (e.body.as_ref().is_some_and(|b| b.mass > 0.0), e.boat.is_some());
        let resized = m.contains_key("scale");
        put_on(e, m);
        let flat = e.body2.is_some();
        if let Some(Some(l)) = on_it
            && let Err(e) = self.hang_below(id, l.parent, l.local, l.socket)
        {
            log::warn!("save: {e:#}");
        }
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
