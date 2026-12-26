use super::Project;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Stdio},
};

pub(super) struct Agent {
    child: Child,
    to: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    count: u32,
}
impl Agent {
    pub(super) fn new(p: &Project, name: &str) -> Self {
        let mut c = p.command(env!("CARGO_BIN_EXE_skald"));
        let mut child = c.arg("mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let (to, from) = (child.stdin.take(), BufReader::new(child.stdout.take().unwrap()));
        let mut agent = Self { child, to, from, count: 0 };
        let hello = json!({"protocolVersion": "2025-06-18", "clientInfo": {"name": name, "version": "1"}});
        assert_eq!(agent.asks("initialize", hello)["serverInfo"]["name"], "skald");
        agent
    }
    fn asks(&mut self, method: &str, params: Value) -> Value {
        self.count += 1;
        let line = json!({"jsonrpc": "2.0", "id": self.count, "method": method, "params": params});
        writeln!(self.to.as_mut().unwrap(), "{line}").unwrap();
        let mut said = String::new();
        self.from.read_line(&mut said).unwrap();
        let mut answer: Value = serde_json::from_str(&said).unwrap_or_else(|e| panic!("{e}: {said}"));
        assert_eq!(answer["id"], self.count, "{answer}");
        answer["result"].take()
    }
    pub(super) fn calls(&mut self, tool: &str, args: Value) -> Result<String, String> {
        let result = self.asks("tools/call", json!({"name": tool, "arguments": args}));
        let text = result["content"][0]["text"].as_str().unwrap().to_string();
        if result["isError"] == true { Err(text) } else { Ok(text) }
    }
    pub(super) fn tells(&mut self, tool: &str, args: Value) -> Result<Value, String> {
        self.calls(tool, args).map(|text| serde_json::from_str(&text).unwrap_or(json!(text)))
    }
    fn object(&mut self, args: Value) -> Result<Value, String> {
        self.tells("object", args)
    }
    fn puts(&mut self, x: u32, over: bool) -> Result<Value, String> {
        let mut args = json!({"do": "set", "what": "box", "key": "pos", "value": [x, 0, 0], "scene": "pile"});
        if over {
            args["over"] = json!(true);
        }
        self.object(args)
    }
    fn reads(&mut self) -> Value {
        self.object(json!({"do": "get", "what": "box", "key": "pos", "scene": "pile"})).unwrap()
    }
}
impl Drop for Agent {
    fn drop(&mut self) {
        self.to.take();
        self.child.wait().ok();
    }
}

#[test]
fn a_change_that_waits_is_no_error_over_mcp() {
    let open = Project::pile("mcp_asks");
    open.agents("review = \"ask\"\n");
    let editor = open.editor(&json!([{"settle": 60}, {"scene": "pile"}, {"await": "Claude: End"}]));
    let mut claude = Agent::new(&open, "Claude");
    let answer = claude.puts(5, false).unwrap();
    assert_eq!((&answer["review"], &answer["proposal"]), (&json!("waiting"), &json!("p1")));
    let says = answer["warnings"][0].as_str().unwrap();
    assert!(says.contains("nothing has happened yet") && says.contains("skald edit proposal p1"), "{says}");
    assert!(open.read("scenes/pile.toml").contains("pos = [1, 0, 0]"));
    let sack = json!({"command": "model new", "args": ["sack", "--like", "sack", "--px", "256"]});
    let answer: Value = serde_json::from_str(&claude.calls("stock", sack).unwrap()).unwrap();
    assert_eq!((&answer["review"], &answer["proposal"]), (&json!("waiting"), &json!("p2")), "{answer}");
    assert!(!open.0.join("models/sack.skraw").exists());
    open.works("--as Claude edit begin End");
    editor.ends_well();
}

fn news(answer: &Value) -> String {
    answer["news"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join("\n")
}

#[test]
fn two_agents_work_over_mcp_and_one_is_overruled() {
    let open = Project::pile("mcp");
    let mut editor = open.editor(&json!([
        {"settle": 60}, {"scene": "pile"}, {"panel": "review"}, {"await": "Accept all"},
        {"check": {"element": "Accept Claude", "kind": "button", "inside": "Review"}},
        {"click": {"element": "Reject Codex", "kind": "button", "inside": "Review"}}, {"wait": 5},
        {"check": {"element": "Accept Codex", "kind": "button", "inside": "Review", "gone": true}},
        {"eval": {"code": "return world:find('box').pos.x", "is": 5}},
        {"await": "Claude: End"},
    ]));
    let [mut claude, mut codex] = ["Claude", "Codex"].map(|name| Agent::new(&open, name));
    assert_eq!(codex.reads()["objects"][0]["value"], json!([1, 0, 0]));
    assert_eq!(claude.puts(5, false).unwrap()["review"], "open");

    let error = codex.puts(6, false).unwrap_err();
    assert!(error.contains("changed_meanwhile: pos of box") && error.contains("Claude"), "{error}");
    let heard = codex.reads();
    assert_eq!(heard["objects"][0]["value"], json!([5, 0, 0]));
    assert_eq!(codex.puts(6, true).unwrap()["review"], "open");

    let now = || open.works("--as Claude object get box pos --scene pile")["objects"][0]["value"].clone();
    let read = claude.reads();
    assert!(news(&read).contains("Codex: box pos"), "{read}");
    editor.until("the refusal", || now() == json!([5, 0, 0]));
    let told = codex.reads();
    assert_eq!(told["objects"][0]["value"], json!([5, 0, 0]));
    assert!(news(&told).contains("box"), "{told}");

    open.works("--as Claude edit begin End");
    editor.ends_well();
}
