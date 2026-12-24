//! Umbau: Teile und Abstimmung sind Änderungen an der fertigen Beschreibung eines Autos. Danach wird sie geprüft wie eine
//! Datei, und die Physik rechnet mit dem Ergebnis, ohne etwas von Teilen zu wissen.
use super::{CarDesc, TyreDesc, finite};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use toml::{Table, Value};

/// Gilt für beide Achsen: `axles.spring` meint `front.spring` und `rear.spring`
const BOTH: &str = "axles.";

/// Ein Teil oder ein Regler. Schlüssel sind Wege in der Datei des Autos, etwa `engine.torque`
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Tune {
    pub set: BTreeMap<String, Value>,
    /// Mal so viel. Bei `[[U/min, Nm], …]` nur die zweite Spalte, bei einer Liste jede Zahl
    pub scale: BTreeMap<String, f32>,
    /// So viel dazu, mit denselben Regeln
    pub add: BTreeMap<String, f32>,
}
impl Tune {
    pub fn is_empty(&self) -> bool {
        self.set.is_empty() && self.scale.is_empty() && self.add.is_empty()
    }
}

/// Die Tabelle, in der das letzte Stück des Wegs steht, und dieses Stück
fn walk<'a, 'b>(t: &'a mut Table, path: &'b str) -> Result<(&'a mut Table, &'b str)> {
    let Some((first, rest)) = path.split_once('.') else { return Ok((t, path)) };
    let known = t.keys().cloned().collect::<Vec<_>>().join(", ");
    match t.get_mut(first) {
        Some(Value::Table(t)) => walk(t, rest),
        _ => bail!("'{first}' is no table of a car. There are: {known}"),
    }
}
/// Beide Achsen oder nur der eine Weg
fn paths(path: &str) -> Vec<String> {
    match path.strip_prefix(BOTH) {
        Some(rest) => vec![format!("front.{rest}"), format!("rear.{rest}")],
        None => vec![path.into()],
    }
}
fn number(v: &Value) -> Option<f64> {
    v.as_float().or_else(|| v.as_integer().map(|i| i as f64))
}
fn change(v: &mut Value, f: &dyn Fn(f64) -> f64) -> Result<()> {
    if let Some(x) = number(v) {
        *v = Value::Float(f(x));
        return Ok(());
    }
    let Value::Array(all) = v else { bail!("is not a number") };
    for v in all {
        match v {
            // Eine Kurve: Die erste Spalte ist die Drehzahl
            Value::Array(pair) if pair.len() == 2 => change(&mut pair[1], f)?,
            v => change(v, f)?,
        }
    }
    Ok(())
}
fn each(t: &mut Table, all: &BTreeMap<String, f32>, f: fn(f64, f64) -> f64) -> Result<()> {
    for (path, by) in all {
        ensure!(by.is_finite(), "{path}: the value has to be an ordinary number");
        for path in paths(path) {
            let (t, last) = walk(t, &path).with_context(|| path.clone())?;
            let known = t.keys().cloned().collect::<Vec<_>>().join(", ");
            let Some(v) = t.get_mut(last) else { bail!("{path} does not exist. There are: {known}") };
            change(v, &|x| f(x, *by as f64)).with_context(|| path.clone())?;
        }
    }
    Ok(())
}

impl CarDesc {
    /// Der Wert an einem Weg, etwa `front.spring`. Was es bei diesem Auto nicht gibt, ist ein Fehler
    pub fn value(&self, path: &str) -> Result<Value> {
        let mut t = Table::try_from(self).context("the car cannot be read")?;
        let (t, last) = walk(&mut t, path)?;
        let known = t.keys().cloned().collect::<Vec<_>>().join(", ");
        t.get(last).cloned().with_context(|| format!("{path} does not exist. There are: {known}"))
    }
    /// Dasselbe Auto mit diesen Änderungen, der Reihe nach. `tyres` liefert Reifen des Spiels nach Namen
    pub fn tuned(&self, all: &[Tune], tyres: &dyn Fn(&str) -> Option<Table>) -> Result<(Self, [TyreDesc; 2])> {
        let mut t = Table::try_from(self).context("the car cannot be changed")?;
        for c in all {
            for (path, v) in &c.set {
                for path in paths(path) {
                    let (t, last) = walk(&mut t, &path).with_context(|| path.clone())?;
                    t.insert(last.into(), v.clone());
                }
            }
            each(&mut t, &c.scale, |x, by| x * by)?;
            each(&mut t, &c.add, |x, by| x + by)?;
        }
        finite(&t)?;
        let d: Self = Value::Table(t).try_into()?;
        d.check()?;
        // Hülle, Dinge und Zahl der Räder stehen schon in der Welt
        let shell = |d: &Self| (d.size, d.clearance, d.wheelbase, d.model.clone(), d.lean.is_some(), d.belts.clone());
        let things = d.part == self.part && d.wiper == self.wiper && d.cabin == self.cabin && d.lamps == self.lamps;
        ensure!(
            shell(&d) == shell(self) && things,
            "size, clearance, wheelbase, model, [lean], [belts], [cabin], [lamps], [[part]] and [[wiper]] belong to \
             the file of the car, a part cannot change them"
        );
        let get = |n: &str| d.tyre.get(n).cloned().or_else(|| tyres(n));
        let pair = [
            TyreDesc::find(&d.front.tyre, &get).context("front.tyre")?,
            TyreDesc::find(&d.rear.tyre, &get).context("rear.tyre")?,
        ];
        Ok((d, pair))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tune(text: &str) -> Tune {
        toml::from_str(text).unwrap()
    }
    #[test]
    fn every_preset_survives_being_changed_in_no_way() {
        for (name, _) in super::super::PRESETS {
            let (d, t) = CarDesc::preset(name).unwrap();
            assert_eq!(d.tuned(&[], &|_| None).unwrap(), (d.clone(), t), "{name}");
        }
    }
    #[test]
    fn parts_add_up_in_their_order() {
        let (d, _) = CarDesc::preset("gt").unwrap();
        let all = [
            tune("scale = { 'engine.torque' = 1.1, 'axles.spring' = 2 }\nadd = { mass = -100, 'engine.limit' = 300 }"),
            tune(
                "set = { 'axles.tyre' = 'slick', 'brakes.balance' = 0.5 }\nscale = { mass = 0.5, 'gearbox.gears' = 0.9 }",
            ),
        ];
        let (n, t) = d.tuned(&all, &|_| None).unwrap();
        assert!((n.mass - (d.mass - 100.0) * 0.5).abs() < 0.01 && n.engine.limit == d.engine.limit + 300.0);
        assert!((n.engine.torque[2][1] - d.engine.torque[2][1] * 1.1).abs() < 0.01);
        assert_eq!(n.engine.torque[2][0], d.engine.torque[2][0]);
        assert_eq!((n.front.spring, n.rear.spring), (d.front.spring * 2.0, d.rear.spring * 2.0));
        assert!((n.gearbox.gears[3] - d.gearbox.gears[3] * 0.9).abs() < 1e-4 && n.brakes.balance == 0.5);
        assert!(t[0].grip > 1.4 && n.rear.tyre == "slick");
    }
    #[test]
    fn nonsense_is_named() {
        let (d, _) = CarDesc::preset("gt").unwrap();
        for (bad, what) in [
            ("scale = { 'front.sprung' = 2 }", "front.sprung does not exist"),
            ("scale = { 'wing.angle' = 2 }", "'wing' is no table"),
            ("scale = { title = 2 }", "is not a number"),
            ("add = { mass = -5000 }", "mass"),
            ("set = { 'engine.horses' = 2 }", "horses"),
            ("set = { 'front.tyre' = 'glue' }", "glue"),
            ("add = { wheelbase = 1 }", "belong to the file"),
        ] {
            let e = format!("{:#}", d.tuned(&[tune(bad)], &|_| None).unwrap_err());
            assert!(e.contains(what), "{bad}: {e}");
        }
    }
}
