//! Schlaffe Glieder auf Dauer: ein verletzter Arm, der beim Gehen hängt, ein müder Kopf. Sie überleben Sturz und
//! Aufstehen, weil sie an der Figur stehen und nicht an ihren Körpern.
use super::Fate;
use crate::world::World;
use anyhow::{Context, Result};

impl World {
    /// Den Muskeln ab `bone` den Anteil `share` nehmen, 0 = gesund, 1 = hängt nur noch. Ohne Knochen: überall
    pub fn slacken(&mut self, id: u32, bone: Option<&str>, share: f32) -> Result<()> {
        let Some((i, plan)) = self.figure(id)? else { return Ok(()) };
        let Self { entities, phys, .. } = self;
        let c = entities[i].char.as_mut().unwrap();
        let n = plan.parts.len();
        let which = match bone {
            Some(name) => {
                let mut at = Some(c.anim.rig.bone(name).with_context(|| format!("there is no bone '{name}'"))?);
                // Finger und Zehen haben keinen eigenen Körper, dann zählt das Teil darüber
                let part = loop {
                    let Some(b) = at else { break 0 };
                    if let Some(k) = plan.parts.iter().position(|p| p.bone == b) {
                        break k;
                    }
                    at = usize::try_from(c.anim.rig.parent[b]).ok();
                };
                plan.below(part)
            }
            None => vec![true; n],
        };
        c.slack.resize(n, 0.0);
        // Die Hüfte hält alles andere, sie bleibt, wie sie ist
        for k in (1..n).filter(|k| which[*k]) {
            let new = share.clamp(0.0, 1.0);
            if let Some(d) = c.doll.as_ref().filter(|d| d.fate == Fate::Struck && new > 0.0 && c.slack[k] <= 0.0) {
                phys.let_go(d.limbs[k], true);
            }
            c.slack[k] = new;
        }
        if c.slack.iter().all(|s| *s <= 0.0) {
            c.slack.clear();
        }
        Ok(())
    }
    /// Körper aufstellen, wenn Glieder schlaff sind und es noch keine gibt
    pub(super) fn go_slack(&mut self, i: usize) -> bool {
        let Some(c) = self.entities[i].char.as_ref().filter(|c| !c.slack.is_empty()) else { return false };
        let Some(plan) = self.chars.get(&c.name).map(|k| k.doll.clone()) else { return false };
        let free: Vec<bool> = c.slack.iter().map(|s| *s > 0.0).collect();
        if free.len() != plan.parts.len() {
            return false;
        }
        // Eben lag sie vielleicht noch: Der Sprung in den Stand ist keine Geschwindigkeit
        self.entities[i].char.as_mut().unwrap().anim.remember();
        self.stand_limbs(i, plan, Fate::Struck, &free);
        true
    }
}
