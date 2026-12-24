//! Was am Anfang steht, umsonst und ohne dass es sich zurücknehmen ließe.
use super::*;
use crate::deed::named;
use anyhow::{Result, bail};
use glam::Vec2;

impl Factory {
    pub fn start(&mut self, s: &mut Stage, d: &SimDesc) -> Result<()> {
        let money = self.books.money.take();
        self.fresh(s);
        let find = |f: &Self, n: &String| named(f.list.parts.iter().map(|p| &p.name), "part", n);
        for r in &d.start.run {
            let k = find(self, &r.kind)?;
            let line: Vec<Vec2> = r.points.iter().map(|p| Vec2::from(*p)).collect();
            self.run(s, k, &line).map_err(|e| e.context(format!("[[start.run]] {} at {:?}", r.kind, r.points[0])))?;
        }
        // Alle zugleich: Nach jedem einzelnen alles neu zu ordnen, dauerte bei Tausenden zu lange
        if !d.start.part.is_empty() {
            let t = self.try_parts(s, &d.start.part)?;
            for f in t.parts.iter().filter(|f| !f.ok()) {
                let name = &self.list.parts[f.kind].name;
                bail!("[[start.part]] {name} at {}, {}: {}", f.at.x, f.at.y, f.why);
            }
            self.put_all(s, t.parts);
        }
        self.undo = Log::default();
        self.events.clear();
        self.books.money = money;
        Ok(())
    }
}
