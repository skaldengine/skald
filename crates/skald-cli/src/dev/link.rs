use super::By;
use crate::acts;
use anyhow::{Context, Result};
use serde_json::{Map, Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub(super) fn info(root: &Path) -> PathBuf {
    root.join("cache/dev.json")
}
pub fn connect(root: &Path) -> Option<(TcpStream, String)> {
    let j: Value = serde_json::from_slice(&std::fs::read(info(root)).ok()?).ok()?;
    let port = j["port"].as_u64()? as u16;
    if j["pid"].as_u64().is_some_and(|p| !super::lock::alive(p as u32)) {
        return None;
    }
    let s = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(400)).ok()?;
    Some((s, j["token"].as_str()?.to_string()))
}

pub fn runs(root: &Path, game: &str) -> bool {
    told(root).is_some_and(|j| j["game"] == game) && connect(root).is_some()
}
pub fn edits(root: &Path, game: &str) -> bool {
    told(root).is_some_and(|j| j["by"] == By::Editor.name()) && runs(root, game)
}
fn told(root: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(info(root)).ok()?).ok()
}

pub struct Line {
    to: TcpStream,
    from: BufReader<TcpStream>,
    token: String,
}
impl Line {
    pub fn open(root: &Path) -> Option<Self> {
        let (to, token) = connect(root)?;
        Some(Self { from: BufReader::new(to.try_clone().ok()?), to, token })
    }
    pub fn ask(&mut self, cmd: &str, args: &Map<String, Value>) -> std::io::Result<Result<Value>> {
        let text = json!({"token": self.token, "cmd": cmd, "args": args, "by": acts::voice::author()});
        self.to.write_all(format!("{text}\n").as_bytes())?;
        let mut l = String::new();
        self.from.read_line(&mut l)?;
        let mut v: Value = serde_json::from_str(&l)?;
        Ok(match v.get("error") {
            Some(e) => Err(anyhow::anyhow!("{}", e.as_str().unwrap_or("unknown error"))),
            None => Ok(v["ok"].take()),
        })
    }
}
pub fn ask(root: &Path, cmd: &str, args: Map<String, Value>) -> Result<Value> {
    let mut l = Line::open(root)
        .context("The dev mode is not running. Start it with 'skald dev' (window) or 'skald dev --headless'.")?;
    l.ask(cmd, &args).context("The dev mode did not answer")?
}
pub fn ensure(root: &Path, game: &str) -> Result<()> {
    begin(root, game, &["--headless"])
}
pub fn begin(root: &Path, game: &str, how: &[&str]) -> Result<()> {
    if connect(root).is_some() {
        return Ok(());
    }
    let dir = root.join("cache/dev");
    std::fs::create_dir_all(&dir)?;
    let log = std::fs::File::create(dir.join("log.txt"))?;
    let mut c = std::process::Command::new(std::env::current_exe()?);
    c.args(["--game", game, "dev"])
        .args(how)
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut c, 0);
    let mut child = c.spawn()?;
    let t = Instant::now();
    while connect(root).is_none() {
        if child.try_wait()?.is_some() || t.elapsed() > Duration::from_secs(60) {
            anyhow::bail!(
                "The dev mode did not start:\n{}",
                std::fs::read_to_string(dir.join("log.txt")).unwrap_or_default()
            );
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}
