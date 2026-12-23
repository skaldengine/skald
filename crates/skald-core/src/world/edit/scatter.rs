//! Bewuchs im Editor: Wer seine Beschreibung ändert oder auf etwas wächst, das sich bewegt hat, wird neu gestreut.
use super::{
    follow::{Follow, Followed, hash},
    plan::{Own, Was, pair},
};
use crate::{assets::Assets, scene::ScatterDesc, world::World};

impl World {
    /// `moved`: Womöglich hat sich verschoben, worauf etwas wächst
    pub(super) fn follow_scatter(
        &mut self,
        a: &Assets,
        f: &mut Follow,
        mut moved: bool,
        done: &mut Followed,
        bad: &mut Option<anyhow::Error>,
    ) {
        let new: Vec<ScatterDesc> = self.scene.scatter.clone();
        let keys: Vec<u64> = new.iter().map(hash).collect();
        let mut plan = pair(std::mem::take(&mut f.scatter), &keys);
        self.remove_all(&plan.gone());
        self.grown.clear();
        // Erst weg mit den alten Feldern: Auf ihnen soll nichts Neues wachsen
        let mut left = keys.clone();
        let (mut had, stale): (Vec<_>, Vec<_>) = std::mem::take(&mut f.fields)
            .into_iter()
            .partition(|(k, _)| left.iter().position(|l| l == k).map(|i| left.swap_remove(i)).is_some());
        self.uproot(&stale.iter().map(|s| s.1).collect::<Vec<_>>());
        moved |= !stale.is_empty();
        for (i, s) in new.iter().enumerate() {
            let old = had.iter().position(|h| h.0 == keys[i]).map(|k| had.swap_remove(k).1);
            let (ids, field) = match plan.take(i) {
                Was::Same(o) if s.on.is_empty() || !moved => (o.ids, old),
                other => {
                    self.remove_all(&other.ids());
                    self.uproot(old.as_slice());
                    (done.made, moved) = (done.made + 1, true);
                    let first = self.next;
                    let field = self.scatter(a, s, &mut None).unwrap_or_else(|e| {
                        bad.get_or_insert(e.context(format!("[[scatter]] no. {}", i + 1)));
                        None
                    });
                    ((first..self.next).collect(), field)
                }
            };
            self.grown.push((ids.first().copied().unwrap_or(0), ids.last().map_or(0, |i| i + 1), field));
            f.fields.extend(field.map(|k| (keys[i], k)));
            f.scatter.push(Own { key: keys[i], ids });
        }
        self.remove_all(&plan.gone());
    }
    fn uproot(&mut self, fields: &[u64]) {
        self.fields.retain(|f| !fields.contains(&f.key));
    }
}
