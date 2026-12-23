//! Animationen: `ufbx` rechnet Schichten, Drehreihenfolgen und Drehpunkte zu Lagen je Knoten aus, hier entstehen
//! daraus Kurven.
use super::{Build, name, room, three};
use serde_json::{Value, json};
use ufbx::BakeOpts;

/// Längste Aufnahme in Sekunden
const LONGEST: f64 = 3600.0;

/// Kurven einer Aufnahme
#[derive(Default)]
struct Take {
    channels: Vec<Value>,
    samplers: Vec<Value>,
    /// Bewegt sich überhaupt etwas?
    alive: bool,
}
impl Build<'_> {
    pub fn moves(&mut self) {
        let scene = self.scene;
        for s in scene.anim_stacks.iter() {
            let own = name(&s.element);
            if !(0.0..LONGEST).contains(&(s.time_end - s.time_begin)) {
                self.note(format!("Animation '{own}' is left out, it claims to be longer than an hour"));
                continue;
            }
            let o = BakeOpts {
                temp_allocator: room(),
                result_allocator: room(),
                trim_start_time: true,
                key_reduction_enabled: true,
                ..Default::default()
            };
            let baked = match ufbx::bake_anim(scene, &s.anim, o) {
                Ok(b) => b,
                Err(e) => {
                    self.note(format!("Animation '{own}' is left out: {}", e.description));
                    continue;
                }
            };
            let mut t = Take::default();
            for n in &baked.nodes {
                let Some(node) = scene.nodes.get(n.typed_id as usize) else { continue };
                let (rest, r) = (&node.local_transform, &node.local_transform.rotation);
                let keys = |v: &ufbx::List<ufbx::BakedVec3>| v.iter().map(|k| (k.time, three(&k.value))).collect();
                let turn = |k: &ufbx::BakedQuat| {
                    let q = &k.value;
                    (k.time, [q.x as f32, q.y as f32, q.z as f32, q.w as f32])
                };
                let turned: Vec<(f64, [f32; 4])> = n.rotation_keys.iter().map(turn).collect();
                let still = [r.x as f32, r.y as f32, r.z as f32, r.w as f32];
                let (moved, sized): (Vec<_>, Vec<_>) = (keys(&n.translation_keys), keys(&n.scale_keys));
                self.track(&mut t, n.typed_id, "translation", moved, three(&rest.translation));
                self.track(&mut t, n.typed_id, "rotation", turned, still);
                self.track(&mut t, n.typed_id, "scale", sized, three(&rest.scale));
            }
            // Viele Programme legen eine leere Aufnahme dazu. In einer Datei ohne Modell ist sie eine Haltung
            if !t.channels.is_empty() && (t.alive || scene.meshes.count == 0) {
                self.doc.add("animations", json!({"name": own, "channels": t.channels, "samplers": t.samplers}));
            }
        }
    }
    fn track<const N: usize>(
        &mut self,
        t: &mut Take,
        node: u32,
        path: &str,
        mut keys: Vec<(f64, [f32; N])>,
        rest: [f32; N],
    ) {
        keys.retain(|k| k.0.is_finite() && k.1.iter().all(|x| x.is_finite()));
        let Some(first) = keys.first().map(|k| k.1) else { return };
        let same = |a: &[f32; N], b: &[f32; N]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6);
        if keys.iter().all(|k| same(&k.1, &first)) {
            keys.truncate(1);
            if same(&first, &rest) {
                return;
            }
        } else {
            t.alive = true;
        }
        let times: Vec<f32> = keys.iter().map(|k| k.0 as f32).collect();
        let values: Vec<f32> = keys.iter().flat_map(|k| k.1).collect();
        let (input, output) = (self.doc.add_floats(1, &times), self.doc.add_floats(N, &values));
        t.channels.push(json!({"sampler": t.samplers.len(), "target": {"node": node, "path": path}}));
        t.samplers.push(json!({"input": input, "output": output}));
    }
}
