use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

const PAGE: &str = include_str!("../../../docs/en/game-by-commands.md");

struct Top(PathBuf);
impl Top {
    fn new(name: &str) -> Self {
        let top = std::env::temp_dir().join(format!("skald-walk-{}-{name}", std::process::id()));
        fs::remove_dir_all(&top).ok();
        fs::create_dir_all(&top).unwrap();
        Self(top)
    }
    fn command(&self, dir: &Path) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_skald"));
        c.current_dir(dir).env("SKALD_HOME", Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        c.env("APPDATA", self.0.join("user"));
        c
    }
}
impl Drop for Top {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}
fn commands() -> Vec<Vec<String>> {
    let page = PAGE.replace("\r\n", "\n");
    let (walk, _) = page.split_once("\n## See it\n").unwrap();
    let blocks = walk.split("```sh\n").skip(1).map(|b| b.split_once("\n```").unwrap().0);
    blocks.flat_map(words).collect()
}
fn words(block: &str) -> Vec<Vec<String>> {
    let (mut all, mut line, mut word, mut quoted, mut is_word) = (vec![], vec![], String::new(), false, false);
    for c in block.chars().chain(['\n']) {
        match c {
            '"' => (quoted, is_word) = (!quoted, true),
            ' ' | '\n' if !quoted => {
                if std::mem::take(&mut is_word) {
                    line.push(std::mem::take(&mut word));
                }
                if c == '\n' && !line.is_empty() {
                    all.push(std::mem::take(&mut line));
                }
            }
            c => {
                assert!(quoted || !";*$`'".contains(c), "a shell would not take this as it stands: {block}");
                assert!(!"$`".contains(c), "a shell would replace this: {block}");
                word.push(c);
                is_word = true;
            }
        }
    }
    all
}
fn is_made(game: &Path) {
    let text = |file: &str| fs::read_to_string(game.join(file)).unwrap();
    assert!(text("prefabs/lantern.toml").contains("near = 1.8"), "{}", text("prefabs/lantern.toml"));
    assert_eq!(text("scenes/garden.toml").matches("prefab = \"lantern\"").count(), 3);
    assert!(text("game.toml").contains("start = \"garden\""));
}

#[test]
fn the_page_makes_a_game_that_a_bot_wins() {
    let top = Top::new("line");
    let (mut dir, all) = (top.0.clone(), commands());
    assert!(all.len() > 20, "{all:?}");
    for line in &all {
        if line[0] == "cd" {
            dir.push(&line[1]);
            continue;
        }
        assert_eq!(line[0], "skald", "{line:?}");
        let out = top.command(&dir).args(&line[1..]).output().unwrap();
        let said = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
        assert!(out.status.success(), "{line:?}\n{said}");
        assert!(line[1] != "test" || said.contains("three lanterns burn"), "{said}");
    }
    is_made(&dir);
}

struct Agent {
    child: Child,
    to: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
}
impl Agent {
    fn new(top: &Top) -> Self {
        let mut c = top.command(&top.0);
        let mut child = c.arg("mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let (to, from) = (child.stdin.take(), BufReader::new(child.stdout.take().unwrap()));
        Self { child, to, from }
    }
    fn asks(&mut self, tool: &str, args: Value) -> Result<Value, String> {
        let params = json!({"name": tool, "arguments": args});
        let line = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": params});
        writeln!(self.to.as_mut().unwrap(), "{line}").unwrap();
        let mut said = String::new();
        self.from.read_line(&mut said).unwrap();
        let answer: Value = serde_json::from_str(&said).unwrap_or_else(|e| panic!("{e}: {said}"));
        let text = answer["result"]["content"][0]["text"].as_str().unwrap().to_string();
        if answer["result"]["isError"] == true {
            return Err(text);
        }
        Ok(serde_json::from_str(&text).unwrap_or(json!(text)))
    }
    fn does(&mut self, tool: &str, args: Value) -> Value {
        self.asks(tool, args.clone()).unwrap_or_else(|e| panic!("{tool} {args}: {e}"))
    }
}
impl Drop for Agent {
    fn drop(&mut self) {
        self.to.take();
        self.child.wait().ok();
    }
}
#[test]
fn an_agent_makes_a_game_over_mcp_without_a_shell() {
    let top = Top::new("mcp");
    let mut agent = Agent::new(&top);
    let error = agent.asks("object", json!({"do": "list"})).unwrap_err();
    assert!(error.contains("'new' begins a game"), "{error}");
    let help = agent.does("project", json!({"command": "new", "help": true}));
    assert!(help.as_str().unwrap().contains("--kind"), "{help}");
    let made = agent.does("project", json!({"command": "new", "args": ["mill", "--kind", "empty"]}));
    assert!(made["game"].as_str().unwrap().ends_with("mill"), "{made}");

    agent.does("scene", json!({"do": "new", "name": "yard"}));
    agent.does("data", json!({"do": "set", "file": "game.toml", "with": {"title": "Mill", "start": "yard"}}));
    let model = agent.does("stock", json!({"command": "model new", "args": ["sack", "--like", "sack", "--px", "256"]}));
    assert_eq!(model["model"], "sack");
    agent.does("object", json!({"do": "add", "name": "hero", "with": {"model": "sack", "pos": [0, 0, 1]}}));
    agent.does("component", json!({"do": "add", "what": "hero", "name": "spin", "with": {"speed": 20}}));
    agent.does(
        "data",
        json!({"do": "write", "file": "bots/turns.luau", "text": "-- scene: yard\n-- time: 5\n\
        local yaw = world:find('hero').yaw\nreturn function()\n    if time.now > 1 and world:find('hero').yaw ~= yaw \
        then pass('it turns') end\n    return {}\nend"}),
    );
    assert_eq!(agent.does("project", json!({"command": "package list"}))["packages"], json!([]));
    let error = agent.asks("stock", json!({"command": "model nwe"})).unwrap_err();
    assert!(error.contains("did you mean 'model new'"), "{error}");
    let checked = agent.does("check", json!({}));
    assert!(checked.as_str().unwrap().contains("Everything is fine"), "{checked}");
    let tested = agent.does("test", json!({"bot": "turns"}));
    assert!(tested.as_str().unwrap().contains("it turns"), "{tested}");

    agent.does("project", json!({"command": "new", "args": ["barn", "--kind", "empty"]}));
    assert!(agent.asks("object", json!({"do": "get", "what": "hero"})).is_err());
    agent.does("project", json!({"command": "open", "args": ["mill"]}));
    agent.does("object", json!({"do": "get", "what": "hero"}));
}
