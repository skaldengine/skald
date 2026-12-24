//! `skald car`: Autos auflisten, auf dem Prüffeld messen und vergleichen, ohne Grafikkarte.
use super::motions::Canvas;
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use skald_core::{assets::Assets, cars::Make, files::Workspace};
use skald_drive::{CarDesc, desc::PRESETS, measure};
use std::path::PathBuf;

#[derive(clap::Subcommand)]
pub enum Cmd {
    /// All cars of the game and the presets, with power, weight and drive
    List,
    /// Drive a car over a test field: acceleration, top speed, braking distance, cornering, roll, balance
    Test {
        /// File in cars/ or a preset
        name: String,
        /// Draw speed and gears over time and the steering over the cornering into this picture
        #[arg(long)]
        chart: Option<PathBuf>,
    },
    /// The numbers of several cars side by side
    Compare {
        #[arg(num_args = 1..)]
        names: Vec<String>,
    },
}

/// Das Auto, das gemeint ist, wenn niemand eines nennt: das einzige des Spiels, sonst `gt`
pub(super) fn usual(a: &Assets) -> String {
    match &a.list("cars", "toml")[..] {
        [one] => one.clone(),
        _ => "gt".into(),
    }
}
fn numbers(a: &Assets, name: &str) -> Result<(Value, measure::Trace)> {
    let m = Make::read(a, name)?;
    let (sheet, trace) = measure::sheet((*m.desc).clone(), &m.tyres);
    Ok((rounded(serde_json::to_value(sheet)?), trace))
}
/// Was die Zahlen nicht selbst sagen: warum eine fehlt und was am Auto noch fehlt
fn notes(d: &CarDesc, v: &Value) -> Vec<String> {
    let mut out = vec![];
    let top = v["top_kmh"].as_f64().unwrap_or(0.0) as f32;
    if v["to_100"].is_null() {
        out.push(format!(
            "it only reaches {top:.0} km/h, so there is no time to 100: give [engine] more torque, or let a larger \
             'final' in [gearbox] turn it into more pull"
        ));
    }
    // So schnell drehen die Räder, wenn der letzte Gang am Begrenzer ist
    let front = d.drive.share();
    let radius = d.front.radius * front + d.rear.radius * (1.0 - front);
    let ratio = d.gearbox.ratio(d.gearbox.gears.len() as i32).max(0.01);
    let most = d.engine.limit / 60.0 * std::f32::consts::TAU * radius / ratio * 3.6;
    if top > most * 0.95 {
        out.push(format!(
            "the last gear ends at {most:.0} km/h, not the power: a smaller 'final' or one more gear makes it faster"
        ));
    }
    if d.model.is_empty() {
        out.push("it has no 'model', so nobody sees it: name one, or give the [[entity]] a model".into());
    } else if let Some(b) = &d.belts {
        if b.roller.is_empty() || b.link.is_empty() {
            out.push("it has no belts to see: name a model as 'roller' and one as 'link' under [belts]".into());
        }
    } else if d.front.wheel.is_empty() || d.rear.wheel.is_empty() {
        out.push("it has no wheels to see: name a model as 'wheel' under [front] and [rear]".into());
    }
    out
}
/// Zwei Stellen genügen zum Lesen
fn rounded(v: Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, rounded(v))).collect()),
        Value::Number(n) => json!((n.as_f64().unwrap_or(0.0) * 100.0).round() / 100.0),
        v => v,
    }
}
pub fn run(root: &Workspace, game: &str, c: &Cmd) -> Result<Value> {
    let a = Assets::open(root, game)?;
    match c {
        Cmd::List => {
            let own = a.list("cars", "toml");
            let all = own.iter().map(String::as_str).chain(PRESETS.iter().map(|p| p.0));
            let row = |n: &str| -> Result<Value> {
                let d = Make::read(&a, n)?.desc;
                let (watt, rpm) = d.engine.power();
                Ok(json!({
                    "name": n, "title": d.title, "preset": !own.iter().any(|o| o == n), "kw": (watt / 1000.0).round(),
                    "at_rpm": rpm.round(), "nm": d.engine.peak().round(), "kg": d.mass, "drive": d.drive.layout,
                    "gears": d.gearbox.gears.len(), "tyres": [d.front.tyre, d.rear.tyre],
                }))
            };
            Ok(json!(all.map(row).collect::<Result<Vec<_>>>()?))
        }
        Cmd::Test { name, chart } => {
            let (mut v, trace) = numbers(&a, name)?;
            v["car"] = json!(name);
            v["units"] = json!("seconds, km/h, metres, g, degrees. null = it never gets that fast");
            let notes = notes(&Make::read(&a, name)?.desc, &v);
            if !notes.is_empty() {
                v["notes"] = json!(notes);
            }
            if let Some(p) = chart {
                draw(name, &trace).save(p)?;
                v["chart"] = json!(p);
            }
            Ok(v)
        }
        Cmd::Compare { names } => {
            ensure!(names.len() > 1, "name at least two cars. 'skald car list' shows them");
            let mut out = serde_json::Map::new();
            for n in names {
                let Value::Object(o) = numbers(&a, n)?.0 else { continue };
                for (k, v) in o {
                    out.entry(k).or_insert_with(|| json!({}))[n] = v;
                }
            }
            Ok(Value::Object(out))
        }
    }
}
const PAPER: [u8; 3] = [18, 20, 24];
const GRID: [u8; 3] = [52, 57, 66];
const INK: [u8; 3] = [214, 219, 226];

fn draw(name: &str, t: &measure::Trace) -> Canvas {
    let mut c = Canvas::new(1500, 620, PAPER);
    c.text([30.0, 22.0], name, 4, INK);
    // Links: Tempo und Gang über der Zeit
    let end = t.run.last().map_or(1.0, |p| p[0]).clamp(1.0, 60.0);
    let top = t.run.iter().map(|p| p[1]).fold(100.0, f32::max);
    let at = |x: f32, y: f32| [70.0 + x / end * 860.0, 560.0 - y / top * 470.0];
    for k in 0..=(top / 50.0) as i32 {
        let y = k as f32 * 50.0;
        c.line(at(0.0, y), at(end, y), 0.4, GRID);
        c.text([20.0, at(0.0, y)[1] - 5.0], &format!("{y}"), 2, INK);
    }
    let step = if end > 25.0 { 5.0 } else { 2.0 };
    for k in 0..=(end / step) as i32 {
        let x = k as f32 * step;
        c.line(at(x, 0.0), at(x, top), 0.4, GRID);
        c.text([at(x, 0.0)[0] - 4.0, 572.0], &format!("{x}"), 2, INK);
    }
    c.text([70.0, 596.0], "km/h over seconds, dots: gear changes", 2, INK);
    for w in t.run.windows(2).filter(|w| w[1][0] <= end) {
        c.line(at(w[0][0], w[0][1]), at(w[1][0], w[1][1]), 1.3, [255, 172, 60]);
        if w[0][3] != w[1][3] {
            c.dot(at(w[1][0], w[1][1]), 5.0, INK);
        }
    }
    // Rechts: Lenkwinkel über der Querbeschleunigung
    let (g, deg) = t.turn.iter().fold((1.0f32, 4.0f32), |m, p| (m.0.max(p[1]), m.1.max(p[0])));
    let at = |x: f32, y: f32| [1010.0 + x / g * 440.0, 560.0 - y / deg * 470.0];
    for k in 0..=(g * 5.0) as i32 {
        let x = k as f32 * 0.2;
        c.line(at(x, 0.0), at(x, deg), 0.4, GRID);
        c.text([at(x, 0.0)[0] - 8.0, 572.0], &format!("{x:.1}"), 2, INK);
    }
    for k in 0..=(deg / 2.0) as i32 {
        let y = k as f32 * 2.0;
        c.line(at(0.0, y), at(g, y), 0.4, GRID);
        c.text([984.0, at(0.0, y)[1] - 5.0], &format!("{y}"), 2, INK);
    }
    c.text([1010.0, 596.0], "degrees at the wheel over g, 50 m circle", 2, INK);
    for w in t.turn.windows(2) {
        c.line(at(w[0][1], w[0][0]), at(w[1][1], w[1][0]), 1.3, [96, 178, 255]);
    }
    c
}
