//! Welche Netze schon einen Körper zum Dagegenstoßen haben.
use super::Stage;
use serde_json::json;

impl Stage {
    /// Körper gelten für das Netz am selben Knoten, dann für das darüber, sonst für alles, was mit ihnen daran hängt.
    /// Das braucht dann keinen eigenen mehr. `bodies`: Knoten, an denen Körper hängen
    pub fn cover(&mut self, bodies: &[usize]) {
        let n = self.doc.list("nodes").len();
        let mut above = vec![None; n];
        for i in 0..n {
            self.below(i).into_iter().for_each(|c| above[c] = Some(i));
        }
        let mut seen = vec![false; n];
        let meshed = |s: &Self, i: usize| !s.doc.list("nodes")[i]["mesh"].is_null();
        for body in bodies {
            let near = [Some(*body), above[*body]].into_iter().flatten().find(|u| meshed(self, *u));
            if let Some(up) = near {
                *self.at(up, "extras") = json!({"skald_body": true});
                continue;
            }
            let mut todo = vec![*body];
            while let Some(i) = todo.pop() {
                if std::mem::replace(&mut seen[i], true) {
                    continue;
                }
                if meshed(self, i) {
                    *self.at(i, "extras") = json!({"skald_body": true});
                }
                todo.extend(self.below(i));
            }
        }
    }
}
