//! Spielen im Editor: starten, anhalten, einzeln weiter, zurück zum Stand davor.
use crate::{
    action::Action,
    buttons::Button,
    editor::{Ask, Cx},
    panel::PanelInfo,
    theme::icons,
    toast::Tone,
};

pub const PANELS: &[&PanelInfo] = &[];
pub const BUTTONS: &[Button] = &[];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Start {
    /// Wie im fertigen Spiel
    #[default]
    Scene,
    /// Die Spielfigur beginnt dort, wo die Kamera des Editors steht
    Camera,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    Edit,
    Running,
    Paused,
}
#[derive(Default)]
pub struct Play {
    pub mode: Mode,
    /// Womit der Knopf beginnt
    pub start: Start,
    /// Tastatur und Maus gehören dem Spiel, Umschalt+F1 gibt sie frei
    pub captured: bool,
    /// Seit dem Start vergangene Spielzeit
    pub time: f32,
    pub error: Option<String>,
    /// Schritte des Textes beim Start, und wie viele beim Spielen dazukamen: behalten oder verwerfen?
    pub steps: usize,
    pub fresh: usize,
    /// Stand des Textes beim Anhalten, siehe [`skald_edit::Project::step_id`]. Wer danach weiterarbeitet, behält alles
    pub last: u64,
    /// Zeitleiste: Stelle und Länge der Aufzeichnung in Sekunden
    pub at: f32,
    pub length: f32,
    /// Das Spiel steht vor dem Ende seiner Aufzeichnung
    pub past: bool,
    /// Es läuft die Aufzeichnung, nicht die Tastatur
    pub again: bool,
    /// Unterwegs an eine andere Stelle: wo gerade, wohin
    pub winding: Option<[f32; 2]>,
}
impl Play {
    pub fn on(&self) -> bool {
        self.mode != Mode::Edit
    }
}

/// Zurück um so viele Sekunden, höchstens an den Anfang. Ein Hauch reicht für das Bild davor
fn back(cx: &mut Cx, by: f32) {
    let p = &cx.ed.play;
    let from = p.winding.map_or(p.at, |w| w[1]);
    cx.ed.ask(Ask::Rewind((from - by).max(0.0)));
}

pub const ACTIONS: &[Action] = &[
    Action::new("play.start", "Play from the start", "F5", |cx| {
        cx.ed.ask(match cx.ed.play.mode {
            Mode::Edit => Ask::Play(cx.ed.play.start),
            Mode::Running => Ask::Pause(true),
            Mode::Paused => Ask::Pause(false),
        });
    })
    .icon(icons::PLAY)
    .menu("Play"),
    Action::new("play.camera", "Play from the camera", "Alt+F5", |cx| cx.ed.ask(Ask::Play(Start::Camera)))
        .icon(icons::VIDEO_CAMERA)
        .menu("Play")
        .when(|cx| !cx.ed.play.on()),
    Action::new("play.pause", "Pause", "F6", |cx| {
        cx.ed.ask(Ask::Pause(cx.ed.play.mode == Mode::Running));
    })
    .icon(icons::PAUSE)
    .menu("Play")
    .when(|cx| cx.ed.play.on()),
    Action::new("play.step", "Next frame", "F7", |cx| cx.ed.ask(Ask::Step(1)))
        .icon(icons::SKIP_FORWARD)
        .menu("Play")
        .when(|cx| cx.ed.play.mode == Mode::Paused),
    Action::new("play.back", "Previous frame", "Shift+F7", |cx| back(cx, 1.0 / 240.0))
        .icon(icons::SKIP_BACK)
        .menu("Play")
        .when(|cx| cx.ed.play.mode == Mode::Paused),
    Action::new("play.rewind", "Back 3 seconds", "F8", |cx| back(cx, 3.0))
        .icon(icons::REWIND)
        .menu("Play")
        .when(|cx| cx.ed.play.on()),
    Action::new("play.again", "Watch the recording from here", "Shift+F8", |cx| {
        let p = &mut cx.ed.play;
        // Am Ende gibt es nichts mehr zu sehen: von vorn
        if !p.past && p.winding.is_none() {
            cx.ed.ask(Ask::Rewind(0.0));
        }
        cx.ed.ask(Ask::Again);
    })
    .icon(icons::REPEAT)
    .menu("Play")
    .when(|cx| cx.ed.play.on() && cx.ed.play.length > 0.0),
    Action::new("play.stop", "Stop and go back", "Shift+F5", |cx| cx.ed.ask(Ask::Stop))
        .icon(icons::STOP)
        .menu("Play")
        .when(|cx| cx.ed.play.on()),
    Action::new("play.forget_saves", "Delete the saves from playing here", "", |cx| {
        let Some(l) = &cx.live else { return };
        let n = l.a.saves.list().iter().filter(|h| l.a.saves.delete(&h.slot)).count();
        let text = format!("{n} saves deleted. Those of the finished game stay");
        cx.ed.toasts.add(Tone::Good, text);
    })
    .icon(icons::TRASH)
    .menu("Play")
    .when(|cx| !cx.ed.play.on() && cx.live.as_ref().is_some_and(|l| !l.a.saves.list().is_empty())),
];
