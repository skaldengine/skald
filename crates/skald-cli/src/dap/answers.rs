use super::{Side, Talk};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value, json};
use std::{io::Write, path::Path};

const SCOPES: [&str; 3] = ["Locals", "Captured", "Globals"];

impl<S: Side, W: Write> Talk<S, W> {
    pub(super) fn answer(&mut self, command: &str, a: &Value) -> Result<Value> {
        match command {
            "initialize" => Ok(abilities()),
            "launch" | "attach" => self.begin(command == "launch", a),
            "setBreakpoints" => self.breaks(a),
            "setExceptionBreakpoints" => self.errors(a),
            "configurationDone" => self.ready(),
            "threads" => Ok(json!({ "threads": self.threads() })),
            "stackTrace" => self.stack(a),
            "scopes" => self.scopes(a),
            "variables" => self.variables(a),
            "setVariable" => self.set(a),
            "evaluate" => self.evaluate(a),
            "source" => self.source(a),
            "continue" => self.go("go"),
            "next" => self.go("over"),
            "stepIn" => self.go("into"),
            "stepOut" => self.go("out"),
            "pause" => self.debug("pause", json!({})).map(|_| Value::Null),
            "restart" => {
                self.stop = None;
                self.debug("on", json!({ "again": true })).map(|_| Value::Null)
            }
            "terminate" => {
                self.leave(self.side.is_own());
                self.later.push(("terminated", json!({})));
                Ok(Value::Null)
            }
            "disconnect" => {
                let quit = a["terminateDebuggee"].as_bool().unwrap_or(true) && self.side.is_own();
                self.leave(quit && a["restart"] != true);
                self.over = true;
                Ok(Value::Null)
            }
            c => bail!("Skald does not know the request '{c}'"),
        }
    }
    fn begin(&mut self, launch: bool, a: &Value) -> Result<Value> {
        self.launch = launch;
        self.side.begin(a)?;
        self.debug("on", json!({}))?;
        self.later.push(("initialized", json!({})));
        Ok(Value::Null)
    }
    fn ready(&mut self) -> Result<Value> {
        self.ready = true;
        let v = self.debug(if self.launch { "on" } else { "where" }, json!({ "again": self.launch }))?;
        if v["paused"] == true {
            self.side.ask("resume", Map::new())?;
        }
        Ok(Value::Null)
    }
    fn go(&mut self, word: &str) -> Result<Value> {
        self.stop = None;
        self.debug(word, json!({}))?;
        Ok(json!({ "allThreadsContinued": true }))
    }
    fn breaks(&mut self, a: &Value) -> Result<Value> {
        let what = self.file(&a["source"]).context("setBreakpoints: the file is missing")?;
        let empty = vec![];
        let wanted = a["breakpoints"].as_array().unwrap_or(&empty);
        let one = |b: &Value| {
            let mut v = Map::from_iter([("line".to_string(), b["line"].clone())]);
            let text = |k: &str| b[k].as_str().map(str::trim).filter(|t| !t.is_empty());
            if let Some(t) = text("condition") {
                v.insert("condition".into(), json!(t));
            }
            if let Some(t) = text("logMessage") {
                v.insert("log".into(), json!(t));
            }
            if let Some(n) = text("hitCondition").and_then(count) {
                v.insert("hits".into(), json!(n));
            }
            Value::Object(v)
        };
        let all: Vec<Value> = wanted.iter().map(one).collect();
        let placed = match self.debug("break", json!({ "what": what, "all": all })) {
            Ok(v) => v["placed"].as_array().cloned().unwrap_or_default(),
            Err(e) => vec![json!({ "ok": false, "why": format!("{e:#}") }); wanted.len()],
        };
        let shown = |p: &Value| match p["why"].as_str() {
            Some(why) => json!({ "verified": false, "message": why }),
            None => json!({ "verified": p["ok"], "line": p["line"] }),
        };
        Ok(json!({ "breakpoints": placed.iter().map(shown).collect::<Vec<_>>() }))
    }
    fn errors(&mut self, a: &Value) -> Result<Value> {
        let has = |n: &str| a["filters"].as_array().is_some_and(|f| f.iter().any(|f| f == n));
        let what = match (has("uncaught"), has("all")) {
            (_, true) => "all",
            (true, _) => "uncaught",
            _ => "none",
        };
        self.debug("errors", json!({ "what": what })).map(|_| Value::Null)
    }
    fn threads(&self) -> Vec<Value> {
        let all = self.courses.as_array().filter(|_| self.stop.is_some());
        all.cloned().unwrap_or_else(|| vec![json!({ "id": 1, "name": "The game" })])
    }
    fn stack(&mut self, a: &Value) -> Result<Value> {
        let v = self.debug("stack", json!({ "course": a["threadId"] }))?;
        let all = v["stack"].as_array().cloned().unwrap_or_default();
        let from = a["startFrame"].as_u64().unwrap_or(0) as usize;
        let most = a["levels"].as_u64().filter(|n| *n > 0).unwrap_or(u64::MAX) as usize;
        let frames: Vec<Value> = all.iter().skip(from).take(most).map(|f| self.frame(f)).collect();
        Ok(json!({ "stackFrames": frames, "totalFrames": all.len() }))
    }
    fn frame(&mut self, f: &Value) -> Value {
        let file = f["file"].as_str().unwrap_or("");
        let source = match f["path"].as_str() {
            Some(p) => json!({ "name": Path::new(p).file_name().map(|n| n.to_string_lossy()), "path": p }),
            None => json!({ "name": file, "sourceReference": self.number(file), "presentationHint": "deemphasize" }),
        };
        let hint = if f["engine"] == true { "subtle" } else { "normal" };
        json!({
            "id": f["id"], "name": f["name"], "line": f["line"], "column": 1, "source": source,
            "presentationHint": hint,
        })
    }
    fn number(&mut self, file: &str) -> usize {
        let at = self.engine.iter().position(|f| f == file).unwrap_or_else(|| {
            self.engine.push(file.into());
            self.engine.len() - 1
        });
        at + 1
    }
    fn file(&self, source: &Value) -> Option<String> {
        let own = source["sourceReference"].as_u64().filter(|n| *n > 0);
        match own {
            Some(n) => self.engine.get(n as usize - 1).cloned(),
            None => source["path"].as_str().map(String::from),
        }
    }
    fn source(&mut self, a: &Value) -> Result<Value> {
        let number = json!({ "sourceReference": a["sourceReference"] });
        let file = self.file(&number).context("this file of the engine is not known any more")?;
        let v = self.debug("source", json!({ "what": file }))?;
        Ok(json!({ "content": v["text"], "mimeType": "text/x-lua" }))
    }
    fn scopes(&mut self, a: &Value) -> Result<Value> {
        let v = self.debug("vars", json!({ "frame": a["frameId"] }))?;
        let have =
            SCOPES.iter().filter(|n| **n == SCOPES[0] || v[**n]["vars"].as_array().is_some_and(|a| !a.is_empty()));
        let one = |n: &&str| json!({ "name": n, "variablesReference": v[*n]["inside"], "expensive": false });
        Ok(json!({ "scopes": have.map(one).collect::<Vec<_>>() }))
    }
    fn variables(&mut self, a: &Value) -> Result<Value> {
        let v = self.debug("vars", json!({ "inside": a["variablesReference"] }))?;
        let all = v["vars"].as_array().cloned().unwrap_or_default();
        let one = |i: &Value| {
            let mut v = value(i, "value");
            v["name"] = i["name"].clone();
            v
        };
        Ok(json!({ "variables": all.iter().map(one).collect::<Vec<_>>() }))
    }
    fn set(&mut self, a: &Value) -> Result<Value> {
        let args = json!({ "inside": a["variablesReference"], "what": a["name"], "value": a["value"] });
        Ok(value(&self.debug("set", args)?, "value"))
    }
    fn evaluate(&mut self, a: &Value) -> Result<Value> {
        let text = a["expression"].as_str().unwrap_or("");
        if self.stop.is_some() {
            let args = json!({ "what": text, "frame": a["frameId"].as_u64().unwrap_or(0) });
            return Ok(value(&self.debug("eval", args)?, "result"));
        }
        ensure!(a["context"] == "repl", "The script is not stopped");
        let mut run = |code: String| self.side.ask("eval", Map::from_iter([("code".to_string(), json!(code))]));
        let v = match run(format!("return {text}")) {
            Ok(v) => v,
            Err(_) => run(text.into())?,
        };
        Ok(json!({ "result": v["result"], "variablesReference": 0 }))
    }
}

fn value(item: &Value, name: &str) -> Value {
    let mut v = json!({ "type": item["kind"], "variablesReference": item["inside"].as_u64().unwrap_or(0) });
    v[name] = item["text"].clone();
    v
}
fn count(text: &str) -> Option<u32> {
    text.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().ok()
}
fn abilities() -> Value {
    let filter = |name: &str, label: &str, on: bool| json!({ "filter": name, "label": label, "default": on });
    json!({
        "supportsConfigurationDoneRequest": true,
        "supportsConditionalBreakpoints": true,
        "supportsHitConditionalBreakpoints": true,
        "supportsLogPoints": true,
        "supportsEvaluateForHovers": true,
        "supportsSetVariable": true,
        "supportsRestartRequest": true,
        "supportsTerminateRequest": true,
        "supportTerminateDebuggee": true,
        "exceptionBreakpointFilters": [
            filter("uncaught", "Mistakes", true),
            filter("all", "Mistakes that pcall catches", false),
        ],
    })
}
