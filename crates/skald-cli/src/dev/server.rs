use super::{link::info, lock::By};
use anyhow::Result;
use serde_json::{Map, Value, json};
use skald_edit::actions::Author;
use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
    time::{Duration, Instant},
};

pub struct Request {
    pub cmd: String,
    pub args: Map<String, Value>,
    pub by: Author,
    pub reply: Sender<Value>,
    pub since: Instant,
}

#[derive(Clone, Default)]
pub struct Open(Arc<AtomicUsize>);
impl Open {
    pub fn all_told(&self, most: Duration) {
        let end = Instant::now() + most;
        while self.0.load(Ordering::SeqCst) > 0 && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    fn one(&self) -> One {
        self.0.fetch_add(1, Ordering::SeqCst);
        One(self.0.clone())
    }
}
struct One(Arc<AtomicUsize>);
impl Drop for One {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

pub fn serve(root: &Path, game: &str, by: By) -> Result<(Receiver<Request>, Open)> {
    let l = TcpListener::bind(("127.0.0.1", 0))?;
    let port = l.local_addr()?.port();
    let token = token();
    let j = json!({"port": port, "token": token, "pid": std::process::id(), "game": game, "by": by.name()});
    std::fs::write(info(root), serde_json::to_vec(&j)?)?;
    let ((tx, rx), open) = (channel(), Open::default());
    let count = open.clone();
    std::thread::Builder::new().name("commands".into()).spawn(move || {
        for s in l.incoming().flatten() {
            let (tx, token, open) = (tx.clone(), token.clone(), count.clone());
            std::thread::spawn(move || talk(s, tx, &token, &open));
        }
    })?;
    Ok((rx, open))
}
fn token() -> String {
    let mut key = [0u8; 16];
    key.iter_mut()
        .for_each(|b| *b = std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), Instant::now()) as u8);
    key.iter().map(|b| format!("{b:02x}")).collect()
}
fn talk(s: TcpStream, tx: Sender<Request>, token: &str, open: &Open) -> Option<()> {
    let mut out = s.try_clone().ok()?;
    let mut r = BufReader::new(std::io::Read::take(s, 16 << 20));
    let mut line = String::new();
    while r.read_line(&mut line).ok()? > 0 {
        let _one = open.one();
        let j: Value = serde_json::from_str(&line).ok()?;
        if j["token"].as_str()? != token {
            return None;
        }
        let (reply, back) = channel();
        tx.send(Request {
            cmd: j["cmd"].as_str()?.into(),
            args: j["args"].as_object().cloned().unwrap_or_default(),
            by: serde_json::from_value(j["by"].clone()).unwrap_or_default(),
            reply,
            since: Instant::now(),
        })
        .ok()?;
        skald_editor::wake::now();
        let v = back.recv().unwrap_or(json!({"error": "The dev mode has ended"}));
        out.write_all(format!("{v}\n").as_bytes()).ok()?;
        line.clear();
    }
    None
}
