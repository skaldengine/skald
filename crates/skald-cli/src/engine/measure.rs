use super::{Engine, Eye};
use anyhow::Result;
use skald_gpu::PartTime;
use skald_render::Counted;

const LOOKS: u32 = 8;

pub struct Times {
    pub passes: Vec<(String, f32)>,
    pub total: f32,
    pub parts: Vec<PartTime>,
}
pub fn measure(e: &mut Engine, eye: &Eye, frames: u32) -> Result<Times> {
    after(e, eye, 4, frames)
}
pub fn after(e: &mut Engine, eye: &Eye, skip: u32, frames: u32) -> Result<Times> {
    let mut sum: Vec<(String, f32)> = vec![];
    let mut parts: Vec<PartTime> = vec![];
    let mut all = 0.0;
    let cut = std::mem::replace(&mut e.game.world.borrow_mut().cut, false);
    e.r.measuring = true;
    let mut done = Ok(());
    for i in 0..frames + skip {
        done = e.draw(None, eye).map(drop);
        if done.is_err() {
            break;
        }
        if i < skip {
            continue;
        }
        all += e.gpu_ms() / frames as f32;
        for (n, t) in e.timings() {
            match sum.iter_mut().find(|x| x.0 == n) {
                Some(x) => x.1 += t / frames as f32,
                None => sum.push((n, t / frames as f32)),
            }
        }
        for p in e.gpu.parts.lock().iter() {
            let ms = p.ms / frames as f32;
            let same = |x: &&mut PartTime| (&x.pass, x.part, &x.program) == (&p.pass, p.part, &p.program);
            match parts.iter_mut().find(same) {
                Some(x) => x.ms += ms,
                None => parts.push(PartTime { ms, ..p.clone() }),
            }
        }
    }
    e.r.measuring = false;
    e.game.world.borrow_mut().cut = cut;
    done?;
    Ok(Times { passes: sum, total: all, parts })
}
pub fn measure_apart(e: &mut Engine, eye: &Eye, frames: u32) -> Result<Times> {
    e.gpu.take_apart(true);
    let t = measure(e, eye, frames);
    e.gpu.take_apart(false);
    t
}
pub fn idle(e: &mut Engine, eye: &Eye, savings: &[&'static str]) -> Result<Vec<(&'static str, String)>> {
    let ran = measure_apart(e, eye, LOOKS)?.parts;
    let mut v = e.sees(eye);
    eye.turn(&mut v.cam);
    Ok(savings.iter().filter_map(|n| Some((*n, e.r.idle(n, &v, &ran)?))).collect())
}
pub fn count(e: &mut Engine, eye: &Eye) -> Result<Option<Counted>> {
    e.r.counting = true;
    let done = e.draw(None, eye);
    e.r.counting = false;
    done?;
    e.gpu.wait_submitted()?;
    Ok(e.r.counted())
}
pub fn r2(v: f32) -> f64 {
    (v as f64 * 100.0).round() / 100.0
}
