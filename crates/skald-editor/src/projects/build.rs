//! Das Spiel fertig packen: `skald build` in einem eigenen Prozess, mit Fortschritt und dem Ordner am Ende.
use crate::{
    action::Action,
    editor::Cx,
    job::Job,
    question::Question,
    theme::{self, icons},
    toast::Tone,
};
use egui::{Button, Context, RichText, Ui, vec2};
use std::{path::PathBuf, time::Duration};

/// Erstes Wort der Zeile, mit der ein Abschnitt anfängt, und was darin geschieht. Der letzte passende gilt
const STAGES: [(&str, &str); 4] = [
    ("", "Checking every file and every scene"),
    ("Checked (", "Preparing models, textures, sounds and shaders"),
    ("Compiling", "Compiling the player from the sources of the engine"),
    (" files ready (", "Writing the finished game"),
];

#[derive(Default)]
pub struct Build {
    /// Beim nächsten Bild anfangen
    want: bool,
    now: Option<(Job, usize)>,
    /// Ordner des fertigen Spiels und eine Zeile dazu, oder warum es keines gibt
    last: Option<Result<(PathBuf, String), String>>,
}
pub const BUILD: Action = Action::new("project.build", "Build the game", "", |cx| {
    cx.ed.show.push("project".into());
    if !cx.ed.docs.p.is_dirty() {
        cx.ed.projects.build.want = true;
        return;
    }
    cx.ed.question = Some(Question {
        title: "Save before building?".into(),
        text: format!("The build reads the files. Not saved yet: {}", cx.ed.docs.p.unsaved_files().join(", ")),
        answers: vec![
            ("Save", |cx| {
                cx.ed.save();
                cx.ed.projects.build.want = !cx.ed.docs.p.is_dirty();
            }),
            ("Build without", |cx| cx.ed.projects.build.want = true),
            ("Cancel", |_| {}),
        ],
    });
})
.icon(icons::PACKAGE)
.menu("File")
.when(|cx| cx.ed.projects.build.now.is_none());

/// Einmal je Bild im Hauptfenster, auch wenn niemand den Bereich sieht
pub fn step(ctx: &Context, cx: &mut Cx) {
    if std::mem::take(&mut cx.ed.projects.build.want) && cx.ed.projects.build.now.is_none() {
        match Job::start(&cx.ed.root, &cx.ed.game, &["build"], ctx) {
            Ok(j) => (cx.ed.projects.build.now, cx.ed.projects.build.last) = (Some((j, 0)), None),
            Err(e) => cx.ed.projects.build.last = Some(Err(format!("The build could not start: {e:#}"))),
        }
    }
    let Some((job, stage)) = &mut cx.ed.projects.build.now else { return };
    // Die Uhr läuft auch, wenn lange keine Zeile kommt
    ctx.request_repaint_after(Duration::from_secs(1));
    *stage = reached(&job.line(), *stage);
    let Some((good, out)) = job.done() else { return };
    let r = match finished(&out).filter(|_| good) {
        Some(d) => Ok(d),
        None => Err(reason(&job.err, &out)),
    };
    match &r {
        Ok((d, _)) => {
            log::info!("The finished game is in {}", d.display());
            cx.ed.toasts.add(Tone::Good, format!("The finished game is in {}", d.display()));
        }
        Err(e) => {
            log::error!("The game could not be built: {e}");
            let first = e.lines().next().unwrap_or_default();
            cx.ed.toasts.add(Tone::Bad, format!("The game could not be built: {first}"));
        }
    }
    (cx.ed.projects.build.now, cx.ed.projects.build.last) = (None, Some(r));
}
fn reached(line: &str, now: usize) -> usize {
    STAGES.iter().rposition(|(w, _)| !w.is_empty() && line.contains(w)).map_or(now, |n| n.max(now))
}
/// `Done in 63 s: C:/games/mill/dist/The Mill (1.23 GB, 12 files)`
fn finished(out: &str) -> Option<(PathBuf, String)> {
    let line = out.lines().rfind(|l| l.starts_with("Done in "))?;
    let (took, rest) = line.split_once(": ")?;
    let (dir, size) = rest.trim_end().rsplit_once(" (")?;
    Some((dir.into(), format!("{took}, {}", size.trim_end_matches(')'))))
}
/// Der Fehler steht am Ende, davor vielleicht Warnungen
fn reason(err: &str, out: &str) -> String {
    let e = err.rfind("Error: ").map(|k| &err[k + 7..]).unwrap_or(if err.trim().is_empty() { out } else { err });
    let e = e.trim();
    if e.is_empty() { "it ended without a reason".into() } else { e.into() }
}

/// Teil des Bereichs „Project“
pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    let mut stop = false;
    if let Some((job, stage)) = &cx.ed.projects.build.now {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(format!("{} …", STAGES[*stage].1));
        });
        let secs = job.since.elapsed().as_secs();
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{}:{:02} min", secs / 60, secs % 60)).size(11.5).color(theme::WEAK));
            stop = ui.button("Stop").clicked();
        });
        ui.label(RichText::new("You can work on. What you change now is not in it").size(11.5).color(theme::FAINT));
    } else {
        let b = RichText::new(format!("{}  Build the game", icons::PACKAGE)).color(theme::ON_ACCENT);
        if ui.add(Button::new(b).fill(theme::ACCENT).min_size(vec2(150.0, 28.0))).clicked() {
            cx.ed.run("project.build");
        }
    }
    if stop {
        cx.ed.projects.build.now = None;
        cx.ed.toasts.add(Tone::Info, "The build was stopped, its folder is not complete");
    }
    ui.add_space(4.0);
    let mut show = None;
    match &cx.ed.projects.build.last {
        Some(Ok((dir, text))) => {
            ui.label(RichText::new(format!("{}  {text}", icons::CHECK_CIRCLE)).color(theme::GOOD));
            ui.add(egui::Label::new(RichText::new(dir.display().to_string()).size(11.5).color(theme::WEAK)).wrap());
            if ui.button(format!("{}  Open its folder", icons::FOLDER_OPEN)).clicked() {
                show = Some(dir.clone());
            }
        }
        Some(Err(e)) => {
            ui.add(egui::Label::new(RichText::new(e).size(12.0).color(theme::BAD)).wrap());
        }
        None if cx.ed.projects.build.now.is_none() => {
            let t = "Checks everything, then packs the game with its program into dist. Players need nothing else";
            ui.add(egui::Label::new(RichText::new(t).size(11.5).color(theme::WEAK)).wrap());
        }
        None => {}
    }
    if let Some(d) = show {
        cx.ed.show_path(&d);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_output_of_skald_build_is_understood() {
        let t = "Checked (3 s).\n12 files ready (9 s). Writing …\n\
                 Done in 63 s: C:\\a\\dist\\Mill (old) (1.23 GB, 12 files)\n";
        let (dir, text) = finished(&format!("{t}     900 MB  base.skp\n")).unwrap();
        assert_eq!((dir, &text[..]), ("C:\\a\\dist\\Mill (old)".into(), "Done in 63 s, 1.23 GB, 12 files"));
        let mut at = 0;
        let all: Vec<usize> = t.lines().map(|l| (at = reached(l, at), at).1).collect();
        assert_eq!(all, [1, 3, 3]);
        let e = "[WARN] x\nError: Fix these errors first:\nscenes/a.toml: no\n";
        assert_eq!(reason(e, "Checked"), "Fix these errors first:\nscenes/a.toml: no");
        assert_eq!((reason("", " no \n"), finished("Checked (3 s).")), ("no".into(), None));
    }
}
