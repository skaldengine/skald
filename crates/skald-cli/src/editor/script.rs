use super::{
    checks::{Check, OnDisk, Tree, Which},
    hands::{Hands, modifiers},
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use skald_editor::{
    Ask,
    egui::{Event, MouseWheelSource, MouseWheelUnit, PointerButton, TouchPhase, vec2},
    keys::Chord,
};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(untagged)]
pub enum Spot {
    At([f32; 2]),
    Text(String),
    View { view: [f32; 2] },
    World { world: [f32; 3] },
    Element(Which),
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    #[default]
    Left,
    Right,
    Middle,
}
impl From<Button> for PointerButton {
    fn from(b: Button) -> Self {
        match b {
            Button::Left => Self::Primary,
            Button::Right => Self::Secondary,
            Button::Middle => Self::Middle,
        }
    }
}
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Step {
    Wait(u32),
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
        #[serde(default)]
        keys: String,
        #[serde(default = "twelve")]
        steps: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shot: Option<PathBuf>,
    },
    Hold(String),
    Scroll {
        at: Spot,
        by: f32,
    },
    Key(String),
    Type(String),
    Run(String),
    Scene(String),
    Project(PathBuf),
    Panel(String),
    Camera {
        pos: [f32; 3],
        target: [f32; 3],
    },
    Shot(PathBuf),
    See(String),
    Miss(String),
    Eval {
        code: String,
        is: Value,
    },
    Await(Spot),
    Check(Check),
    Tree(Tree),
    File(OnDisk),
    Rest(f32),
    Cost(u32),
    Broken(String),
}
fn twelve() -> u32 {
    12
}

impl dyn Hands + '_ {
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
            Step::Drag { from, to, button, keys, steps, shot } => {
                self.drag([&from, &to], button.into(), &keys, steps, shot.as_deref())
            }
            Step::Hold(keys) => {
                let mods = modifiers(&keys)?;
                self.hold(mods)
            }
            Step::Scroll { at, by } => {
                let p = self.spot(&at)?;
                self.go(p)?;
                let (unit, delta, phase) = (MouseWheelUnit::Line, vec2(0.0, by), TouchPhase::Move);
                let (source, modifiers) = (MouseWheelSource::Wheel, self.hand().mods);
                self.hand().events.push(Event::MouseWheel { unit, delta, phase, source, modifiers });
                self.frames(20)
            }
            Step::Key(k) => self.key(Chord::parse(&k).with_context(|| format!("'{k}' is not a key"))?),
            Step::Type(t) => {
                self.hand().events.push(Event::Text(t));
                self.frames(3)
            }
            Step::Run(id) => {
                ensure!(skald_editor::action::find(&id).is_some(), "The editor has no command '{id}'");
                self.open()?.ed.run(&id);
                self.frames(3)
            }
            Step::Scene(s) => {
                self.open()?.ed.ask(Ask::Scene(s));
                self.settle(120.0)
            }
            Step::Project(p) => {
                let p = std::path::absolute(p)?;
                match self.front() {
                    Some(f) => f.choose(p),
                    None => self.open()?.ed.ask(Ask::Project(Some(p))),
                }
                self.frames(2)?;
                self.settle(120.0)
            }
            Step::Panel(id) => {
                ensure!(skald_editor::panel::find(&id).is_some(), "The editor has no panel '{id}'");
                self.open()?.ed.show.push(id);
                self.frames(20)
            }
            Step::Camera { pos, target } => {
                let l = &mut self.open()?.ed.look;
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
            Step::Await(s) => self.wait_for(&s),
            Step::Check(c) => self.check(&c),
            Step::Tree(t) => self.tree(&t),
            Step::File(f) => self.on_disk(&f),
            Step::Broken(why) => {
                let told = self.open()?.ed.play.error.clone().unwrap_or("nothing went wrong".into());
                ensure!(told.contains(&why), "the game was expected not to load because of '{why}', but: {told}");
                Ok(())
            }
            Step::Rest(seconds) => {
                let r = self.rest(seconds)?;
                self.hand().notes.rests.push(r);
                Ok(())
            }
            Step::Cost(frames) => {
                let c = self.cost(frames)?;
                self.hand().notes.costs.push(c);
                Ok(())
            }
        }
    }
    fn eval(&mut self, code: &str, is: &Value) -> Result<()> {
        self.open()?;
        let got = self.game().context("the game is not loaded")?.eval(code)?;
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
