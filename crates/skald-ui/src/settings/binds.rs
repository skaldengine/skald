//! Tastenbelegung: Tasten einer Handlung ändern, und wer sich dabei in die Quere kommt.
use super::Settings;
use crate::input::{Action, Device, button};

/// Eine Handlung, die dieselbe Taste schon benutzt
#[derive(Clone, Debug, PartialEq)]
pub struct Clash {
    pub action: String,
    pub slot: usize,
}

fn key(d: Device, action: &str) -> String {
    format!("{}.{action}", d.name())
}
impl Settings {
    /// Tasten einer Handlung auf diesem Gerät
    pub fn bound<'a>(&'a self, a: &'a Action, d: Device) -> &'a [String] {
        self.saved.binds.get(&key(d, &a.name)).map(Vec::as_slice).unwrap_or_else(|| a.on(d))
    }
    fn action(&self, name: &str) -> Result<Action, String> {
        let a = self.actions.get(name).ok_or_else(|| format!("Unknown action '{name}'"))?;
        if a.fixed { Err(format!("The keys of '{name}' cannot be changed")) } else { Ok(a.clone()) }
    }
    /// Eine Taste an die Stelle `slot` (ab 0) setzen
    pub fn bind(&mut self, name: &str, d: Device, slot: usize, input: &str) -> Result<(), String> {
        let a = self.action(name)?;
        button::check(d, input).map_err(|e| e.to_string())?;
        let mut v = self.bound(&a, d).to_vec();
        if v.get(slot).is_some_and(|x| x == input) {
            return Ok(());
        }
        // Dieselbe Taste zweimal bei einer Handlung wäre verschenkt. Die alte an dieser Stelle weicht
        if slot < v.len() {
            v[slot] = String::new();
        } else {
            v.push(String::new());
        }
        v.retain(|x| x != input);
        *v.iter_mut().find(|x| x.is_empty()).unwrap() = input.into();
        self.store(&a, d, v);
        Ok(())
    }
    /// Eine Taste wegnehmen
    pub fn unbind(&mut self, name: &str, d: Device, slot: usize) -> Result<(), String> {
        let a = self.action(name)?;
        let mut v = self.bound(&a, d).to_vec();
        if slot < v.len() {
            v.remove(slot);
        }
        self.store(&a, d, v);
        Ok(())
    }
    pub fn reset_binds(&mut self, name: &str, d: Device) {
        self.saved.binds.remove(&key(d, name));
    }
    fn store(&mut self, a: &Action, d: Device, v: Vec<String>) {
        if v == a.on(d) {
            self.saved.binds.remove(&key(d, &a.name));
        } else {
            self.saved.binds.insert(key(d, &a.name), v);
        }
    }
    /// Wer benutzt diese Taste noch? Handlungen, die sie schon in der Vorgabe teilen oder nie zugleich gelten,
    /// stören sich nicht
    pub fn clashes(&self, name: &str, d: Device, input: &str) -> Vec<Clash> {
        let Some(me) = self.actions.get(name) else { return vec![] };
        let alone = |a: &Action| self.actions.groups.iter().any(|g| g.name == a.group && g.alone);
        let meet = |a: &Action| a.group == me.group || !alone(a) && !alone(me);
        let share = |a: &Action| a.on(d).iter().any(|k| me.on(d).contains(k));
        let others = self.actions.list.iter().filter(|a| !a.fixed && a.name != me.name && meet(a));
        others
            .filter(|a| !share(a))
            .filter_map(|a| {
                let slot = self.bound(a, d).iter().position(|k| k == input)?;
                Some(Clash { action: a.name.clone(), slot })
            })
            .collect()
    }
}
