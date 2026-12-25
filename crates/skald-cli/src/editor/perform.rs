use super::{
    Opts,
    hands::{Hand, Hands, Notes},
    script::Step,
    windows::TEXTURE,
};
use anyhow::{Context, Result, ensure};
use skald_editor::egui::{Event, Pos2, RawInput, Rect, ViewportId, vec2};
use std::path::Path;

pub fn steps(o: &Opts) -> Result<Vec<Step>> {
    let Some(p) = &o.script else { return Ok(vec![]) };
    let t = std::fs::read_to_string(p).with_context(|| format!("{} cannot be read", p.display()))?;
    serde_json::from_str(&t).with_context(|| p.display().to_string())
}
pub fn hand(o: &Opts, own: &Path) -> Hand {
    let here = std::env::current_dir().unwrap_or_default();
    let names = [(own, "OWN"), (here.as_path(), "HERE")].map(|(p, n)| (p.to_string_lossy().into_owned(), n));
    let shown = names.clone().map(|(p, n)| (p.replace('\\', "/"), n));
    let version = [(env!("CARGO_PKG_VERSION").into(), "VERSION")];
    let names = names.into_iter().chain(shown).chain(version).collect();
    let dir = o.script.as_deref().and_then(Path::parent).unwrap_or(Path::new("")).into();
    Hand { notes: Notes { dir, accept: o.accept, names, ..Notes::default() }, ..Hand::default() }
}
pub fn input(o: &Opts, time: f64, events: Vec<Event>) -> RawInput {
    let all = Rect::from_min_size(Pos2::ZERO, vec2(o.size[0] as f32, o.size[1] as f32) / o.scale);
    let mut raw = RawInput {
        screen_rect: Some(all),
        max_texture_side: Some(TEXTURE),
        time: Some(time),
        events,
        ..Default::default()
    };
    if let Some(v) = raw.viewports.get_mut(&ViewportId::ROOT) {
        v.native_pixels_per_point = Some(o.scale);
    }
    raw
}
pub fn all(on: &mut dyn Hands, steps: Vec<Step>) -> Result<()> {
    let n = steps.len();
    for (i, x) in steps.into_iter().enumerate() {
        let name = format!("step {} of {n}: {}", i + 1, serde_json::to_string(&x)?);
        if let Err(e) = on.act(x) {
            eprintln!("The editor shows:\n{}", on.elements());
            let wrong = std::mem::take(&mut on.hand().notes.wrong);
            eprintln!("{}", wrong.join("\n"));
            return Err(e.context(name));
        }
    }
    let wrong = std::mem::take(&mut on.hand().notes.wrong);
    ensure!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}
