mod answers;
mod side;
#[cfg(test)]
mod tests;
mod wire;

use anyhow::Result;
use serde_json::{Map, Value, json};
use side::{Live, Side};
use skald_core::files::Workspace;
use std::{
    io::{BufRead, BufReader, Write},
    sync::mpsc::{RecvTimeoutError, channel},
    time::Duration,
};
use wire::Out;

const BEAT: Duration = Duration::from_millis(50);

pub fn run(root: &Workspace, game: &str) -> Result<()> {
    serve(BufReader::new(std::io::stdin()), std::io::stdout(), Live::new(root, game))
}

fn serve(mut from: impl BufRead + Send + 'static, to: impl Write, side: impl Side) -> Result<()> {
    let (tx, rx) = channel();
    std::thread::Builder::new().name("debugger".into()).spawn(move || {
        while let Ok(Some(m)) = wire::read(&mut from) {
            if tx.send(m).is_err() {
                return;
            }
        }
    })?;
    let mut t = Talk::new(side, Out::new(to));
    while !t.over {
        match rx.recv_timeout(BEAT) {
            Ok(m) => t.hear(&m)?,
            Err(RecvTimeoutError::Timeout) => t.look()?,
            Err(RecvTimeoutError::Disconnected) => t.over = true,
        }
    }
    t.leave(false);
    Ok(())
}

struct Talk<S, W> {
    side: S,
    out: Out<W>,
    later: Vec<(&'static str, Value)>,
    engine: Vec<String>,
    courses: Value,
    stop: Option<u64>,
    error: Option<String>,
    launch: bool,
    ready: bool,
    left: bool,
    over: bool,
}
impl<S: Side, W: Write> Talk<S, W> {
    fn new(side: S, out: Out<W>) -> Self {
        Self {
            side,
            out,
            later: vec![],
            engine: vec![],
            courses: Value::Null,
            stop: None,
            error: None,
            launch: false,
            ready: false,
            left: false,
            over: false,
        }
    }
    fn hear(&mut self, m: &Value) -> Result<()> {
        if m["type"] != "request" {
            return Ok(());
        }
        let r = self.answer(m["command"].as_str().unwrap_or(""), &m["arguments"]);
        self.out.answer(m, r)?;
        self.tell()
    }
    fn tell(&mut self) -> Result<()> {
        std::mem::take(&mut self.later).into_iter().try_for_each(|(name, body)| self.out.event(name, body))
    }
    fn look(&mut self) -> Result<()> {
        if !self.left && self.side.is_there() && self.debug("where", json!({})).is_err() && !self.side.is_there() {
            self.later.push(("terminated", json!({})));
        }
        self.tell()
    }
    fn debug(&mut self, word: &str, args: Value) -> Result<Value> {
        let mut args: Map<String, Value> = args.as_object().cloned().unwrap_or_default();
        args.insert("do".into(), json!(word));
        let v = self.side.ask("debug", args)?;
        if v.get("stopped").is_some() {
            self.heed(&v);
        }
        Ok(v)
    }
    fn heed(&mut self, v: &Value) {
        for n in v["notes"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            self.later.push(("output", json!({ "category": "stdout", "output": format!("{n}\n") })));
        }
        let error = v["error"].as_str().map(String::from);
        if error != self.error {
            if let Some(e) = &error {
                self.later.push(("output", json!({ "category": "stderr", "output": format!("{e}\n") })));
            }
            self.error = error;
        }
        if !self.ready {
            return;
        }
        let stop = &v["stopped"];
        let id = stop["id"].as_u64();
        if id == self.stop {
            return;
        }
        self.stop = id;
        self.engine.clear();
        self.courses = v["courses"].clone();
        if id.is_none() {
            self.later.push(("continued", json!({ "threadId": 1, "allThreadsContinued": true })));
            return;
        }
        let (why, says) = match stop["why"].as_str().unwrap_or("") {
            "error" => ("exception", "Stopped at a mistake"),
            "breakpoint" => ("breakpoint", "Stopped at a breakpoint"),
            "pause" => ("pause", "Stopped"),
            _ => ("step", "Stopped after a step"),
        };
        self.later.push((
            "stopped",
            json!({
                "reason": why, "description": says, "text": stop["text"], "threadId": 1, "allThreadsStopped": true,
            }),
        ));
    }
    fn leave(&mut self, quit: bool) {
        if std::mem::replace(&mut self.left, true) || !self.side.is_there() {
            return;
        }
        let _ = if quit {
            self.side.ask("quit", Map::new())
        } else {
            self.side.ask("debug", Map::from_iter([("do".to_string(), json!("off"))]))
        };
    }
}
