//! Nimmt Befehle über eine Verbindung an, nur von diesem Rechner und nur mit dem Schlüssel aus `cache/dev.json`.
use super::{link::info, lock::By};
use anyhow::Result;
use serde_json::{Map, Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::mpsc::{Receiver, Sender, channel},
    time::Instant,
};

pub struct Request {
    pub cmd: String,
    pub args: Map<String, Value>,
    pub reply: Sender<Value>,
}

pub fn serve(root: &Path, game: &str, by: By) -> Result<Receiver<Request>> {
    let l = TcpListener::bind(("127.0.0.1", 0))?;
    let port = l.local_addr()?.port();
    let token = token();
    let j = json!({"port": port, "token": token, "pid": std::process::id(), "game": game, "by": by.name()});
    std::fs::write(info(root), serde_json::to_vec(&j)?)?;
    let (tx, rx) = channel();
    std::thread::Builder::new().name("commands".into()).spawn(move || {
        for s in l.incoming().flatten() {
            let (tx, token) = (tx.clone(), token.clone());
            std::thread::spawn(move || talk(s, tx, &token));
        }
    })?;
    Ok(rx)
}
fn token() -> String {
    let mut key = [0u8; 16];
    key.iter_mut()
        .for_each(|b| *b = std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), Instant::now()) as u8);
    key.iter().map(|b| format!("{b:02x}")).collect()
}
/// Eine Verbindung: je Zeile ein Befehl und eine Antwort
fn talk(s: TcpStream, tx: Sender<Request>, token: &str) -> Option<()> {
    let mut out = s.try_clone().ok()?;
    let mut r = BufReader::new(std::io::Read::take(s, 16 << 20));
    let mut line = String::new();
    while r.read_line(&mut line).ok()? > 0 {
        let j: Value = serde_json::from_str(&line).ok()?;
        // Falscher Schlüssel oder etwas anderes als unser Protokoll: sofort auflegen
        if j["token"].as_str()? != token {
            return None;
        }
        let (reply, back) = channel();
        tx.send(Request {
            cmd: j["cmd"].as_str()?.into(),
            args: j["args"].as_object().cloned().unwrap_or_default(),
            reply,
        })
        .ok()?;
        skald_editor::wake::now();
        let v = back.recv().unwrap_or(json!({"error": "The dev mode has ended"}));
        out.write_all(format!("{v}\n").as_bytes()).ok()?;
        line.clear();
    }
    None
}
