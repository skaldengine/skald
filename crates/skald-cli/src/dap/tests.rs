use super::{serve, side::Side, wire};
use crate::{
    commands::{Args, debug::words},
    engine::idle,
};
use anyhow::{Context, Result};
use serde_json::{Map, Value, json};
use skald_core::{
    assets::Assets,
    files::Workspace,
    script::{
        Game,
        debug::{self, Go, Held, Turn},
    },
};
use std::{
    io::{BufReader, PipeReader, PipeWriter, Write},
    path::{Path, PathBuf},
    thread::JoinHandle,
};

const SCRIPT: &str = "local seen = { 1, 2 }
local function add(n)
    local twice = n * 2
    return twice
end
function start()
    began = clamp(9, 0, 1)
end
function tick()
    count = (count or 0) + 1
    if count == 5 then print('five') end
    local got = add(count)
    seen[1] = got
    if bad then nothing.here = 1 end
end
";

struct Bare {
    a: Assets,
    g: Game,
    held: Option<Held>,
    there: bool,
}
impl Bare {
    fn new(dir: &Path) -> Self {
        let a = Assets::open(&Workspace::flat(dir), "t").unwrap();
        let g = Game::new(&a, "s", Default::default()).unwrap();
        Self { a, g, held: None, there: true }
    }
    fn took(&mut self, t: Turn) {
        match t {
            Turn::Stopped(h) => self.held = Some(h),
            Turn::Done(r) => r.unwrap_or_else(|e| println!("{e:#}")),
        }
    }
    fn again(&mut self) {
        self.held.take().map(|h| h.finish(&mut self.g));
        self.g = Game::new(&self.a, "s", Default::default()).unwrap();
    }
}
impl Side for Bare {
    fn begin(&mut self, _: &Value) -> Result<()> {
        Ok(())
    }
    fn ask(&mut self, command: &str, args: Map<String, Value>) -> Result<Value> {
        let a = Args(&args);
        match (command, a.text("do").unwrap_or("")) {
            ("quit", _) => self.there = false,
            ("eval", _) => return Ok(json!({ "result": self.g.eval(a.need_text("code")?)? })),
            (_, "on") => {
                debug::attach(true);
                self.again();
            }
            (_, "off") => {
                debug::attach(false);
                self.again();
            }
            (_, "pause") => debug::pause(),
            (_, "where") if self.held.is_none() => {
                let t = debug::turn(&mut self.g, &self.a, idle(), [1920, 1080]);
                self.took(t);
            }
            (_, "where") => {}
            (_, w) => {
                let go = [("go", Go::On), ("over", Go::Over), ("into", Go::Into), ("out", Go::Out)];
                let Some((_, go)) = go.into_iter().find(|g| g.0 == w) else {
                    return words::answer(&self.a, w, &a)?.context("unknown");
                };
                let t = self.held.take().context("not stopped")?.go(&mut self.g, go);
                self.took(t);
            }
        }
        Ok(words::status(&self.a))
    }
    fn is_there(&self) -> bool {
        self.there
    }
    fn is_own(&self) -> bool {
        true
    }
}

struct Client {
    to: PipeWriter,
    from: BufReader<PipeReader>,
    events: Vec<Value>,
    count: u64,
    file: PathBuf,
    server: Option<JoinHandle<Result<()>>>,
}
impl Client {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-dap-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let write = |file: &str, text: &str| {
            let p = dir.join(file);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, text).unwrap();
            p
        };
        write("games/t/game.toml", "title = \"t\"\nstart = \"s\"");
        write("games/t/materials.toml", "");
        write("games/t/scenes/s.toml", "");
        write("cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#);
        let file = write("games/t/scripts/s.luau", SCRIPT);
        let ((theirs, to), (from, ours)) = (std::io::pipe().unwrap(), std::io::pipe().unwrap());
        let server = std::thread::spawn(move || serve(BufReader::new(theirs), ours, Bare::new(&dir)));
        Self { to, from: BufReader::new(from), events: vec![], count: 0, file, server: Some(server) }
    }
    fn read(&mut self) -> Value {
        wire::read(&mut self.from).unwrap().expect("the debugger hung up")
    }
    fn try_ask(&mut self, command: &str, args: Value) -> Result<Value, String> {
        self.count += 1;
        let text = json!({ "seq": self.count, "type": "request", "command": command, "arguments": args }).to_string();
        write!(self.to, "Content-Length: {}\r\n\r\n{text}", text.len()).unwrap();
        loop {
            let v = self.read();
            if v["type"] == "event" {
                self.events.push(v);
                continue;
            }
            assert_eq!(v["request_seq"], self.count);
            return if v["success"] == true { Ok(v["body"].clone()) } else { Err(v["message"].to_string()) };
        }
    }
    fn ask(&mut self, command: &str, args: Value) -> Value {
        self.try_ask(command, args).unwrap_or_else(|e| panic!("{command}: {e}"))
    }
    fn event(&mut self, name: &str) -> Value {
        loop {
            if let Some(k) = self.events.iter().position(|e| e["event"] == name) {
                return self.events.remove(k)["body"].clone();
            }
            let v = self.read();
            self.events.push(v);
        }
    }
    fn begin(&mut self, breaks: Value) -> Value {
        assert_eq!(self.ask("initialize", json!({ "adapterID": "skald" }))["supportsLogPoints"], true);
        self.ask("launch", json!({}));
        self.event("initialized");
        let v = self.mark(breaks);
        self.ask("setExceptionBreakpoints", json!({ "filters": ["uncaught"] }));
        self.ask("configurationDone", json!({}));
        v
    }
    fn mark(&mut self, breaks: Value) -> Value {
        let source = json!({ "path": self.file });
        self.ask("setBreakpoints", json!({ "source": source, "breakpoints": breaks }))["breakpoints"].clone()
    }
    fn stopped(&mut self, why: &str) -> Value {
        let v = self.event("stopped");
        assert_eq!(v["reason"], why, "{v}");
        self.ask("stackTrace", json!({ "threadId": 1 }))["stackFrames"].clone()
    }
    fn values(&mut self, inside: &Value) -> Vec<Value> {
        self.ask("variables", json!({ "variablesReference": inside }))["variables"].as_array().unwrap().clone()
    }
    fn end(mut self) {
        self.ask("disconnect", json!({}));
        self.server.take().unwrap().join().unwrap().unwrap();
    }
}

#[test]
fn an_editor_stops_a_script_and_walks_through_it() {
    let mut c = Client::new("walk");
    let placed = c.begin(json!([{ "line": 3, "condition": "n == 7" }, { "line": 99 }]));
    assert_eq!((&placed[0]["verified"], &placed[0]["line"]), (&json!(true), &json!(3)));
    assert!(placed[1]["verified"] == false && placed[1]["message"].is_string());
    let all = c.stopped("breakpoint");
    let short = |f: &Value| (f["name"].as_str().unwrap().to_string(), f["line"].as_u64().unwrap());
    assert_eq!((short(&all[0]), short(&all[1])), (("add".into(), 3), ("tick".into(), 12)));
    let path = all[0]["source"]["path"].as_str().unwrap();
    assert_eq!(std::fs::canonicalize(path).unwrap(), std::fs::canonicalize(&c.file).unwrap());
    assert_eq!(c.ask("threads", json!({}))["threads"][0]["id"], 1);
    assert!(c.events.iter().any(|e| e["body"]["output"] == "five\n"), "print is shown");

    let scopes = c.ask("scopes", json!({ "frameId": all[1]["id"] }))["scopes"].clone();
    assert_eq!((&scopes[0]["name"], &scopes[1]["name"]), (&json!("Locals"), &json!("Captured")));
    let captured = c.values(&scopes[1]["variablesReference"]);
    let seen = captured.iter().find(|v| v["name"] == "seen").unwrap().clone();
    assert_eq!((&seen["value"], &seen["type"]), (&json!("{ 12, 2 }"), &json!("table")));
    assert_eq!(c.values(&seen["variablesReference"])[1]["value"], "2");
    let new = c.ask(
        "setVariable",
        json!({ "variablesReference": seen["variablesReference"], "name": "[2]", "value": "20 + 1" }),
    );
    assert_eq!(new["value"], "21");
    let sum = json!({ "expression": "n + seen[2]", "frameId": all[0]["id"], "context": "watch" });
    assert!(c.try_ask("evaluate", sum).unwrap_err().contains("nil"), "add does not know seen");
    let sum = json!({ "expression": "count + seen[2]", "frameId": all[1]["id"], "context": "watch" });
    assert_eq!(c.ask("evaluate", sum)["result"], "28");

    c.ask("next", json!({ "threadId": 1 }));
    assert_eq!(short(&c.stopped("step")[0]), ("add".into(), 4));
    c.ask("stepOut", json!({ "threadId": 1 }));
    assert_eq!(short(&c.stopped("step")[0]), ("tick".into(), 13));
    c.ask("continue", json!({ "threadId": 1 }));
    assert_eq!(c.ask("threads", json!({}))["threads"][0]["name"], "The game");
    let talk = c.ask("evaluate", json!({ "expression": "began", "context": "repl" }));
    assert_eq!(talk["result"], "1");
    c.end();
}

#[test]
fn mistakes_engine_files_and_a_new_start() {
    let mut c = Client::new("mistakes");
    c.begin(
        json!([{ "line": 7 }, { "line": 12, "logMessage": "count is {count}" }, { "line": 13, "hitCondition": "3" }]),
    );
    assert_eq!(c.stopped("breakpoint")[0]["line"], 7);
    c.ask("restart", json!({}));
    assert_eq!(c.stopped("breakpoint")[0]["line"], 7);
    c.ask("continue", json!({}));
    let all = c.stopped("breakpoint");
    assert_eq!(all[0]["line"], 13);
    assert!(c.ask("evaluate", json!({ "expression": "count", "frameId": all[0]["id"] }))["result"] == "3");
    let engine = json!({ "path": "Z:/elsewhere/x.luau" });
    let other = c.ask("setBreakpoints", json!({ "source": engine, "breakpoints": [{ "line": 1 }] }));
    assert_eq!(other["breakpoints"][0]["verified"], false);

    c.mark(json!([]));
    c.ask("evaluate", json!({ "expression": "bad = true", "frameId": all[0]["id"], "context": "repl" }));
    c.ask("continue", json!({}));
    let v = c.event("stopped");
    assert_eq!(v["reason"], "exception");
    assert!(v["text"].as_str().unwrap().contains("nil"), "{v}");
    let frames = c.ask("stackTrace", json!({ "threadId": 1 }))["stackFrames"].as_array().unwrap().clone();
    assert_eq!(frames[0]["line"], 14);
    let own = frames.iter().find(|f| f["source"]["sourceReference"].is_u64()).unwrap();
    let text = c.ask("source", json!({ "sourceReference": own["source"]["sourceReference"] }));
    assert!(text["content"].as_str().unwrap().contains("xpcall"));
    assert!(c.try_ask("nonsense", json!({})).unwrap_err().contains("nonsense"));
    c.ask("terminate", json!({}));
    c.event("terminated");
    c.end();
}
