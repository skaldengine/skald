//! Spielen im Editor: starten, anhalten, einzeln weiter, zurück zum Stand davor.
use crate::{action::Action, editor::Ask, theme::icons};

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
}
impl Play {
    pub fn on(&self) -> bool {
        self.mode != Mode::Edit
    }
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
    Action::new("play.stop", "Stop and go back", "Shift+F5", |cx| cx.ed.ask(Ask::Stop))
        .icon(icons::STOP)
        .menu("Play")
        .when(|cx| cx.ed.play.on()),
];
