//! Warnungen für `state`, `perf` und den Bericht nach einer Änderung.
use super::Session;
use skald_render::MAX_INST;

/// `gpu`: gemessene Zeit der Grafikkarte in ms
pub fn warnings(s: &Session, gpu: f32) -> Vec<String> {
    let mut w = vec![];
    let b = s.budget();
    if gpu > b {
        w.push(format!("The GPU needs {gpu:.1} ms, the target is {b:.1} ms. 'skald perf' shows which pass costs most"));
    }
    let n = s.e.game.world.borrow().entities.iter().filter(|e| !e.model.is_empty() && e.visible).count();
    if n > MAX_INST as usize {
        w.push(format!("The scene has {n} visible entities, only the nearest {MAX_INST} are drawn. Lower 'count' or set 'far' in [[scatter]]"));
    }
    let (u, t) = s.e.gpu.memory();
    if u as f64 > t as f64 * 0.85 {
        w.push(format!(
            "Graphics memory is almost full: {} of {} MB. 'skald perf --memory' shows the largest allocations",
            u >> 20,
            t >> 20
        ));
    }
    let m = s.meter.avg(120);
    if m[1] > 8.0 {
        w.push(format!("Scripts and physics need {:.1} ms per frame", m[1]));
    }
    for x in s.e.gpu.messages.0.lock().iter().take(5) {
        w.push(format!("Vulkan: {x}"));
    }
    w
}
