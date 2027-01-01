use super::{Saved, Settings, Val};
use serde::{Deserialize, Serialize};
use skald_wheel::{Profile, Tune};
use std::collections::BTreeMap;

pub(super) const OWN: &str = "steering";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OfDevice {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, Val>,
    #[serde(skip_serializing_if = "is_plain")]
    pub profile: Profile,
}
fn is_plain(p: &Profile) -> bool {
    *p == Profile::default()
}
pub(super) fn of_wheel(key: &str) -> bool {
    key.strip_prefix(OWN).is_some_and(|k| k.starts_with('.'))
}
impl Saved {
    pub(super) fn value(&self, key: &str) -> Option<&Val> {
        let own = of_wheel(key).then(|| self.devices.get(&self.wheel)).flatten();
        own.and_then(|d| d.values.get(key)).or_else(|| self.values.get(key))
    }
    pub(super) fn place(&mut self, key: &str) -> &mut BTreeMap<String, Val> {
        if of_wheel(key) && !self.wheel.is_empty() {
            return &mut self.devices.entry(self.wheel.clone()).or_default().values;
        }
        &mut self.values
    }
}
impl Settings {
    pub fn profile(&self, id: &str) -> Profile {
        self.saved.devices.get(id).map(|d| d.profile.clone()).unwrap_or_default()
    }
    pub fn tune(&self) -> Tune {
        let num = |k: &str| self.get(&format!("{OWN}.{k}")).num();
        let on = |k: &str| self.get(&format!("{OWN}.{k}")).on();
        Tune {
            range: num("range"),
            lock: num("lock"),
            dead: num("dead") / 100.0,
            curve: num("curve") / 100.0,
            invert: on("invert"),
            strength: num("force") / 100.0,
            flip: match self.get(&format!("{OWN}.force_flip")).text() {
                "normal" => Some(false),
                "reversed" => Some(true),
                _ => None,
            },
        }
    }
    pub(super) fn take_device(&mut self, id: &str, v: &toml::Value) -> Option<String> {
        let mut d: OfDevice = match v.clone().try_into() {
            Ok(d) => d,
            Err(e) => return Some(format!("'devices.{id}': {}", e.message())),
        };
        d.profile.mend();
        let fits = |k: &String, v: &mut Val| {
            let good = self.catalog.get(k).filter(|_| of_wheel(k)).and_then(|o| o.fit(v.clone()).ok());
            good.map(|g| *v = g).is_some()
        };
        d.values.retain(fits);
        self.saved.devices.insert(id.into(), d);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::wheel::{Fit, Role, Turn};
    #[test]
    fn every_wheel_keeps_its_own_values() {
        let mut s = Settings::builtin();
        assert_eq!((s.tune().strength, s.tune().range, s.tune().lock), (0.4, 900.0, 540.0));
        s.saved.wheel = "046d_c24f".into();
        s.set("steering.range", Val::Num(1080.0)).unwrap();
        s.saved.wheel = "044f_b66e".into();
        assert_eq!(s.tune().range, 900.0);
        s.set("steering.range", Val::Num(270.0)).unwrap();
        let fit = Fit { axis: 5, rest: 1.0, full: 0.25 };
        let steer = Some(Turn { axis: 0, left: 0.0, centre: 0.5, right: 1.0 });
        let d = s.saved.devices.get_mut("044f_b66e").unwrap();
        (d.name, d.profile) =
            ("Wheel".into(), Profile { steer, fits: [(Role::Throttle, fit)].into(), flip: Some(true) });
        let text = s.text().unwrap();
        let mut new = Settings::builtin();
        assert_eq!(new.take(&text), Vec::<String>::new());
        assert_eq!(new.saved, s.saved, "{text}");
        assert_eq!((new.tune().range, new.profile("044f_b66e").fits[&Role::Throttle]), (270.0, fit));
        assert_eq!((new.tune().flip, new.profile("044f_b66e").flip), (None, Some(true)));
        new.set("steering.force_flip", Val::Text("normal".into())).unwrap();
        assert_eq!(new.tune().flip, Some(false));
        new.reset("steering.range");
        assert_eq!(new.tune().range, 900.0);
        new.saved.wheel = "046d_c24f".into();
        assert_eq!(new.tune().range, 1080.0);
        new.reset("");
        assert!(new.saved.devices.is_empty());
    }
    #[test]
    fn a_damaged_device_says_so_and_changes_nothing() {
        let mut s = Settings::builtin();
        let bad = s.take("[devices.046d_c24f]\nvalues = 3\n[devices.1111_2222.values]\n\"steering.range\" = 99999");
        assert_eq!(bad.len(), 1);
        assert!(bad[0].contains("046d_c24f"), "{bad:?}");
        assert_eq!(s.saved.devices["1111_2222"].values["steering.range"], Val::Num(2520.0));
    }
}
