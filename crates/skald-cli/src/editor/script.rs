//! Schritte für `skald edit --script`: klicken, ziehen, tippen, warten, prüfen. Beschreibung in docs/en/editor.md
use super::headless::Stage;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use skald_editor::{
    Ask,
    egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, TouchPhase, pos2, vec2},
    keys::Chord,
};
use std::path::PathBuf;

/// Ein Ort: Punkte im Fenster, Anteil am Bildbereich oder ein sichtbarer Text
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(untagged)]
pub enum Spot {
    At([f32; 2]),
    Text(String),
    /// `{"view": [0.5, 0.5]}` ist die Mitte des Spielbildes
    View {
        view: [f32; 2],
    },
    /// `{"world": [0, 1, 0]}` ist ein Ort in der Szene
    World {
        world: [f32; 3],
    },
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    #[default]
    Left,
    Right,
    Middle,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Step {
    /// Bilder warten
    Wait(u32),
    /// Warten, bis alles geladen und jedes Vorschaubild gezeichnet ist, höchstens so viele Sekunden
    Settle(f32),
    Click(Spot),
    Double(Spot),
    Menu(Spot),
    Hover(Spot),
    Drag {
        from: Spot,
        to: Spot,
        #[serde(default)]
        button: Button,
        /// Gehaltene Tasten, z. B. `Alt` oder `Ctrl+Shift`
        #[serde(default)]
        keys: String,
        /// Zwischenschritte
        #[serde(default = "twelve")]
        steps: u32,
    },
    Scroll {
        at: Spot,
        by: f32,
    },
    /// `Ctrl+P`, `Delete`
    Key(String),
    Type(String),
    /// Kennung eines Befehls
    Run(String),
    /// Diese Szene öffnen
    Scene(String),
    /// Das Projekt in diesem Ordner öffnen, aus dem Startfenster wie aus dem Editor
    Project(PathBuf),
    /// Bereich nach vorn holen: `sound`, `story`, …
    Panel(String),
    /// Kamera: Ort und Ziel
    Camera {
        pos: [f32; 3],
        target: [f32; 3],
    },
    Shot(PathBuf),
    /// Dieser Text muss zu sehen sein
    See(String),
    /// Dieser Text darf nicht zu sehen sein
    Miss(String),
    /// Luau in der Welt, die gerade zu sehen ist, muss `is` ergeben
    Eval {
        code: String,
        is: Value,
    },
}
fn twelve() -> u32 {
    12
}

impl Stage {
    fn spot(&self, s: &Spot) -> Result<Pos2> {
        let look = || self.desk.as_ref().map(|d| &d.shell.ed.look).context("no project is open");
        Ok(match s {
            Spot::At([x, y]) => pos2(*x, *y),
            Spot::View { view: [x, y] } => look()?.rect.lerp_inside(vec2(*x, *y)),
            Spot::World { world } => {
                look()?.world().at((*world).into()).with_context(|| format!("{world:?} is behind the camera"))?
            }
            Spot::Text(t) => self.find_text(t).with_context(|| format!("'{t}' is not visible in the editor"))?.center(),
        })
    }
    fn go(&mut self, p: Pos2) -> Result<()> {
        self.events.push(Event::MouseMoved(p - self.mouse));
        self.mouse = p;
        self.events.push(Event::PointerMoved(p));
        self.frames(1)
    }
    fn press(&mut self, button: PointerButton, pressed: bool) -> Result<()> {
        self.events.push(Event::PointerButton { pos: self.mouse, button, pressed, modifiers: self.mods });
        self.frames(1)
    }
    fn click(&mut self, s: &Spot, b: PointerButton) -> Result<()> {
        let p = self.spot(s)?;
        self.go(p)?;
        self.frames(1)?;
        self.press(b, true)?;
        self.press(b, false)?;
        self.frames(3)
    }
    fn hold(&mut self, m: Modifiers) -> Result<()> {
        self.mods = m;
        self.events.push(Event::ModifiersChanged(m));
        self.frames(1)
    }
    fn key(&mut self, c: Chord) -> Result<()> {
        self.hold(c.mods)?;
        for pressed in [true, false] {
            let (key, modifiers) = (c.key, c.mods);
            self.events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
            self.frames(1)?;
        }
        self.hold(Modifiers::NONE)?;
        self.frames(2)
    }

    pub fn act(&mut self, s: Step) -> Result<()> {
        match s {
            Step::Wait(n) => self.frames(n),
            Step::Settle(most) => self.settle(most),
            Step::Click(s) => self.click(&s, PointerButton::Primary),
            Step::Menu(s) => self.click(&s, PointerButton::Secondary),
            Step::Double(s) => {
                self.click(&s, PointerButton::Primary)?;
                self.press(PointerButton::Primary, true)?;
                self.press(PointerButton::Primary, false)?;
                self.frames(3)
            }
            Step::Hover(s) => {
                let p = self.spot(&s)?;
                self.go(p)?;
                self.frames(40)
            }
            Step::Drag { from, to, button, keys, steps } => self.drag(&from, &to, button, &keys, steps),
            Step::Scroll { at, by } => {
                let p = self.spot(&at)?;
                self.go(p)?;
                let (unit, delta, phase) = (MouseWheelUnit::Line, vec2(0.0, by), TouchPhase::Move);
                let (source, modifiers) = (MouseWheelSource::Wheel, self.mods);
                self.events.push(Event::MouseWheel { unit, delta, phase, source, modifiers });
                self.frames(20)
            }
            Step::Key(k) => self.key(Chord::parse(&k).with_context(|| format!("'{k}' is not a key"))?),
            Step::Type(t) => {
                self.events.push(Event::Text(t));
                self.frames(3)
            }
            Step::Run(id) => {
                ensure!(skald_editor::action::find(&id).is_some(), "The editor has no command '{id}'");
                self.desk()?.shell.ed.run(&id);
                self.frames(3)
            }
            Step::Scene(s) => {
                self.desk()?.shell.ed.ask(Ask::Scene(s));
                self.settle(120.0)
            }
            Step::Project(p) => {
                let p = std::path::absolute(p)?;
                match &mut self.front {
                    Some(f) => f.page.choose(p),
                    None => self.desk()?.shell.ed.ask(Ask::Project(Some(p))),
                }
                self.frames(2)?;
                self.settle(120.0)
            }
            Step::Panel(id) => {
                ensure!(skald_editor::panel::find(&id).is_some(), "The editor has no panel '{id}'");
                self.desk()?.shell.ed.show.push(id);
                self.frames(20)
            }
            Step::Camera { pos, target } => {
                let l = &mut self.desk()?.shell.ed.look;
                l.cam = skald_editor::viewport::Cam::looking(pos.into(), target.into(), l.cam.fov);
                (l.goal, l.side) = (None, None);
                self.frames(40)
            }
            Step::Shot(p) => self.shot(&p),
            Step::See(t) => self.spot(&Spot::Text(t)).map(drop),
            Step::Miss(t) => {
                ensure!(self.find_text(&t).is_none(), "'{t}' is visible");
                Ok(())
            }
            Step::Eval { code, is } => self.eval(&code, &is),
        }
    }
    fn drag(&mut self, from: &Spot, to: &Spot, button: Button, keys: &str, steps: u32) -> Result<()> {
        let b = match button {
            Button::Left => PointerButton::Primary,
            Button::Right => PointerButton::Secondary,
            Button::Middle => PointerButton::Middle,
        };
        let mods = if keys.is_empty() {
            Modifiers::NONE
        } else {
            Chord::parse(&format!("{keys}+A")).with_context(|| format!("'{keys}' are not modifier keys"))?.mods
        };
        let (a, z) = (self.spot(from)?, self.spot(to)?);
        self.hold(mods)?;
        self.go(a)?;
        self.frames(3)?;
        self.press(b, true)?;
        for i in 1..=steps.max(1) {
            self.go(a.lerp(z, i as f32 / steps.max(1) as f32))?;
        }
        self.frames(2)?;
        self.press(b, false)?;
        self.hold(Modifiers::NONE)?;
        self.frames(3)
    }
    fn eval(&mut self, code: &str, is: &Value) -> Result<()> {
        let s = self.desk()?.game.as_mut().context("the game is not loaded")?;
        let got = s.e.game.eval(code)?;
        let near = |a: f64| got.trim().parse::<f64>().is_ok_and(|b| (a - b).abs() < 0.02);
        let good = match is {
            Value::Number(n) => n.as_f64().is_some_and(near),
            Value::String(t) => got == *t,
            Value::Null => got == "nil",
            v => serde_json::from_str::<Value>(&got).is_ok_and(|g| g == *v),
        };
        if !good {
            bail!("'{code}' is {got}, expected {is}");
        }
        Ok(())
    }
}
