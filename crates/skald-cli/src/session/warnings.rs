//! Warnungen für `state`, `perf` und den Bericht nach einer Änderung.
use super::Session;
use skald_core::script::Hot;
use skald_render::MAX_INST;

/// Ab hier lohnt es sich, in die Skripte zu sehen
const SCRIPT_MS: f32 = 3.0;
/// Und ab hier in den Rest eines Schritts
const STEP_MS: f32 = 6.0;
/// Abschnitte eines Schritts neben den Skripten
const STEP: [&str; 9] =
    ["weather", "ways", "characters", "physics", "particles", "senses", "acoustics", "attached", "zones"];

/// Die teuersten Zeilen der Skripte
pub fn slow_lines(s: &Session, n: usize) -> Vec<Hot> {
    let mut v = s.e.game.script.watch.hot().0;
    v.truncate(n);
    v
}

/// `gpu`: gemessene Zeit der Grafikkarte in ms
pub fn warnings(s: &Session, gpu: f32) -> Vec<String> {
    let mut w = vec![];
    let b = s.budget();
    if gpu > b {
        w.push(format!("The GPU needs {gpu:.1} ms, the target is {b:.1} ms. 'skald perf' shows which pass costs most"));
    }
    let n = s.e.game.world.borrow().entities.iter().filter(|e| !e.model.is_empty() && e.visible).count();
    if n > MAX_INST as usize {
        w.push(format!("The scene has {n} visible entities, only the nearest {MAX_INST} are drawn. Lower 'count' in [[scatter]] or remove its 'collide'"));
    }
    if s.e.r.stats.load > 1.0 {
        w.push("Too much geometry is visible at once, some of it is missing in the picture. Set 'far' in [[scatter]] or look at fewer things".into());
    }
    if s.e.r.res.streaming().rough > 1.3 {
        w.push(
            "Graphics memory does not hold the geometry in view, detail was reduced. Fewer different models help"
                .into(),
        );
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
    let parts = s.work.tally(120).parts();
    let of = |k: &str| parts.get(k).copied().unwrap_or(0.0);
    let script = of("script") + of("events and draw()");
    if script > SCRIPT_MS {
        let at = |h: &Hot| format!("{} {:.1} ms", h.at, h.share * script);
        let worst: Vec<_> = slow_lines(s, 3).iter().map(at).collect();
        w.push(format!("Scripts need {script:.1} ms per frame, most of it here: {}", worst.join(", ")));
    }
    if m[1] - script > STEP_MS {
        let mut all: Vec<_> = STEP.iter().map(|k| (*k, of(k))).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        let worst: Vec<_> = all.iter().take(3).map(|(k, ms)| format!("{k} {ms:.1}")).collect();
        w.push(format!(
            "The world needs {:.1} ms per frame besides the scripts ({}). 'skald perf cpu' shows every part",
            m[1] - script,
            worst.join(", ")
        ));
    }
    for x in s.e.gpu.messages.0.lock().iter().take(5) {
        w.push(format!("Vulkan: {x}"));
    }
    w
}
