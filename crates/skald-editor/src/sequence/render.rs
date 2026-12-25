//! Die Zwischenszene als Filmdatei: `skald film` in einem eigenen Prozess, Bild für Bild in voller Güte.
use crate::{
    editor::Cx,
    job::Job,
    theme::{self, icons, widgets},
    toast::Tone,
};
use egui::{Context, RichText, Ui};

const SIZES: [(&str, &str); 4] =
    [("1280x720", "HD"), ("1920x1080", "Full HD"), ("2560x1440", "2K"), ("3840x2160", "4K")];
const RATES: [u32; 3] = [20, 30, 60];
const QUALITIES: [&str; 5] = ["low", "medium", "high", "ultra", "cinematic"];

pub struct Render {
    size: usize,
    rate: u32,
    quality: usize,
    now: Option<Running>,
}
struct Running {
    job: Job,
    /// Datei ab der Wurzel des Projekts
    file: String,
    frames: f32,
}
impl Default for Render {
    fn default() -> Self {
        Self { size: 1, rate: 30, quality: 2, now: None }
    }
}
/// Einmal je Bild, auch wenn der Bereich zu ist
pub fn step(cx: &mut Cx) {
    let r = &mut cx.ed.sequence.render;
    let Some((good, out)) = r.now.as_mut().and_then(|n| n.job.done()) else { return };
    let n = r.now.take().unwrap();
    let secs = n.job.since.elapsed().as_secs();
    if good {
        log::info!("{} is ready after {secs} s", n.file);
        cx.ed.toasts.add(Tone::Good, format!("The film is ready: {}", n.file));
    } else {
        log::error!("{}", out.trim());
        let last = out.trim().lines().last().unwrap_or_default().to_string();
        cx.ed.toasts.add(Tone::Bad, format!("The film failed: {last}"));
    }
}
pub fn button(ui: &mut Ui, cx: &mut Cx, secs: f32) {
    if let Some(n) = &cx.ed.sequence.render.now {
        // `120 frames, 4.0 s of film, rendering for 9 s`
        let line = n.job.line();
        let done = line.split_once(" frames").and_then(|(k, _)| k.parse::<f32>().ok()).unwrap_or(0.0);
        let t = format!("Rendering {:.0} %", (done / n.frames).min(1.0) * 100.0);
        ui.label(RichText::new(t).size(12.0).color(theme::ACCENT)).on_hover_text(format!("{}\n{line}", n.file));
        if widgets::mini(ui, icons::X, "Stop rendering").clicked() {
            cx.ed.sequence.render.now = None;
        }
        return;
    }
    let r = ui.menu_button(RichText::new(icons::FILM_REEL).size(15.0), |ui| menu(ui, cx, secs));
    crate::named::Named::named(&r.response, egui::Role::Button, "Render as a film");
    r.response.on_hover_text("Render as a film file");
}
fn menu(ui: &mut Ui, cx: &mut Cx, secs: f32) {
    ui.set_min_width(230.0);
    let r = &mut cx.ed.sequence.render;
    ui.label(theme::strong("Render as a film"));
    egui::Grid::new("film").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.weak("Picture");
        ui.menu_button(format!("{}  {}", SIZES[r.size].1, SIZES[r.size].0.replace('x', " × ")), |ui| {
            for (i, (size, name)) in SIZES.iter().enumerate() {
                if ui.selectable_label(i == r.size, format!("{name}  {}", size.replace('x', " × "))).clicked() {
                    r.size = i;
                    ui.close();
                }
            }
        });
        ui.end_row();
        ui.weak("Per second");
        ui.horizontal(|ui| RATES.map(|n| ui.selectable_value(&mut r.rate, n, n.to_string())));
        ui.end_row();
        ui.weak("Quality");
        ui.menu_button(QUALITIES[r.quality], |ui| {
            for (i, q) in QUALITIES.iter().enumerate() {
                if ui.selectable_label(i == r.quality, *q).clicked() {
                    r.quality = i;
                    ui.close();
                }
            }
        });
        ui.end_row();
    });
    ui.weak(format!("cache/film/{}.mp4 with sound. Needs ffmpeg.", cx.ed.sequence.name()));
    let open = cx.ed.docs.p.unsaved_files().len();
    if open > 0 {
        ui.label(RichText::new("The film shows what is saved. Save first (Ctrl+S).").color(theme::WARN).size(11.5));
    }
    let go = egui::Button::new(RichText::new("Render").color(theme::ON_ACCENT)).fill(theme::ACCENT);
    if ui.add_enabled(open == 0 && secs > 0.0, go).clicked() {
        start(ui.ctx(), cx, secs);
        ui.close();
    }
}
fn start(ctx: &Context, cx: &mut Cx, secs: f32) {
    let (name, scene) = (cx.ed.sequence.name().to_string(), cx.ed.docs.scene.clone());
    let file = format!("cache/film/{name}.mp4");
    let code = format!("go(function() require('skald/cutscene').play('{name}') end)");
    let r = &mut cx.ed.sequence.render;
    let (to, rate) = (format!("{secs:.3}"), r.rate.to_string());
    let mut args = vec!["film", "--scene", &scene, "--to", &to, "--fps", &rate, "--size", SIZES[r.size].0];
    args.extend(["--quality", QUALITIES[r.quality], "--eval", &code, "--out", &file]);
    match Job::start(&cx.ed.root, &cx.ed.game, &args, ctx) {
        Ok(job) => r.now = Some(Running { job, frames: (secs * r.rate as f32).max(1.0), file }),
        Err(e) => cx.ed.toasts.add(Tone::Bad, format!("The film could not start: {e:#}")),
    }
}
