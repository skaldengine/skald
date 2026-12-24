//! Die Fabrik, wie sie jetzt steht, als `[[start.…]]`: Was jemand gebaut hat, wird wieder eine Textdatei.
use super::*;
use crate::table::HEADING;
use std::fmt::Write;

impl Factory {
    /// Wie viele Teile jeder Art stehen
    pub fn kinds(&self, s: &Stage) -> Vec<(String, usize)> {
        let mut n = vec![0; self.list.parts.len()];
        for t in &s.tables[BELTS..=WAGONS] {
            t.each().for_each(|r| n[t.u(KIND)[r] as usize] += 1);
        }
        self.list.parts.iter().map(|p| p.name.clone()).zip(n).filter(|k| k.1 > 0).collect()
    }
    pub fn plan(&self, s: &Stage) -> String {
        let mut out = String::from("# Written by skald sim plan\n");
        for table in BELTS..=WAGONS {
            let t = &s.tables[table];
            for r in t.each() {
                let p = self.part(s, table, r);
                let _ = write!(out, "[[start.part]]\nkind = \"{}\"\npos = [{}, {}]\n", p.name, t.f(X)[r], t.f(Z)[r]);
                let yaw = t.f(HEADING)[r].rem_euclid(360.0);
                if yaw != 0.0 && !matches!(p.is, crate::desc::PartIs::Pipe | crate::desc::PartIs::Pole) {
                    let _ = writeln!(out, "yaw = {yaw}");
                }
                if table == MACHINES && p.recipes.len() > 1 && t.u(RECIPE)[r] > 0 {
                    let _ = writeln!(out, "recipe = \"{}\"", self.list.recipes[t.u(RECIPE)[r] as usize - 1].name);
                }
                if t.u(ONLY)[r] > 0 {
                    let _ = writeln!(out, "only = \"{}\"", self.list.goods[t.u(ONLY)[r] as usize - 1]);
                }
            }
        }
        out
    }
}
