//! Was ein Server ohne Bild auf seine Ausgabe schreibt und von seiner Eingabe liest, und die Datei von `--keep`.
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};
use skald_core::{files, net::Net, script::Game};
use skald_net::secret::unspell_key;
use std::{
    collections::BTreeMap,
    io::{BufRead, ErrorKind},
    path::Path,
    sync::mpsc::{Receiver, channel},
    time::Duration,
};

pub(super) fn say(v: Value) {
    println!("{v}");
}
/// Zeilen von der Eingabe, ohne auf sie zu warten
pub(super) fn console() -> Receiver<String> {
    let (tx, rx) = channel();
    let read = move || {
        let (mut from, mut b) = (std::io::stdin().lock(), vec![]);
        loop {
            match from.read_until(b'\n', &mut b) {
                Ok(0) => return,
                Ok(_) => {}
                // Die Eingabe eines Dienstes kann eine sein, die nicht wartet
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
                Err(_) => return,
            }
            let line = String::from_utf8_lossy(&b).trim_end().to_string();
            b.clear();
            if tx.send(line).is_err() {
                return;
            }
        }
    };
    let _ = std::thread::Builder::new().name("console".into()).spawn(read);
    rx
}
/// `store` vom letzten Mal. Eine beschädigte Datei ist ein Fehler, sonst wäre nach dem ersten Schreiben alles weg
pub(super) fn kept(p: &Path) -> Result<Map<String, Value>> {
    match std::fs::read(p) {
        Ok(b) => serde_json::from_slice(&b)
            .with_context(|| format!("{} is damaged. Repair it, or give --keep another file", p.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Map::new()),
        Err(e) => Err(e).with_context(|| format!("{} cannot be read", p.display())),
    }
}
/// `store` schreiben, wenn sich etwas geändert hat: erst daneben, dann an seinen Platz
pub(super) fn keep(g: &Game, p: Option<&Path>) -> Result<()> {
    let Some(p) = p else { return Ok(()) };
    let mut w = g.world.borrow_mut();
    if !w.store_dirty {
        return Ok(());
    }
    let tmp = p.with_extension("tmp");
    let all = serde_json::to_vec_pretty(&w.store)?;
    std::fs::write(&tmp, all)
        .and_then(|_| files::replace(&tmp, p))
        .with_context(|| format!("{} cannot be written", p.display()))?;
    w.store_dirty = false;
    Ok(())
}
pub(super) fn stats(all: &[(&str, f64)]) -> Value {
    Value::Object(all.iter().map(|(k, v)| (k.to_string(), json!((v * 1000.0).round() / 1000.0))).collect())
}
/// Der Code des Raums, sobald der Vermittler ihn hat
pub(super) fn room(n: &mut Net, old: &mut Option<String>) {
    let code = n.room_code();
    if code.is_some() && code != *old {
        say(json!({ "event": "room", "join": code }));
        *old = code;
    }
}
/// Wer kam, wer ging
pub(super) fn people(n: &Net, there: &mut BTreeMap<u32, (usize, String)>) {
    let now: BTreeMap<_, _> = n.crowd().map(|(k, p)| (p.serial, (k + 1, p.name.clone()))).collect();
    for (_, (k, name)) in now.iter().filter(|p| !there.contains_key(p.0)) {
        say(json!({ "event": if n.is_watcher(k - 1) { "watch" } else { "join" }, "player": k, "name": name }));
    }
    for (_, (k, name)) in there.iter().filter(|p| !now.contains_key(p.0)) {
        say(json!({ "event": if n.is_watcher(k - 1) { "unwatch" } else { "leave" }, "player": k, "name": name }));
    }
    *there = now;
}
/// Schlüssel für Eintrittskarten aus einer Datei
pub fn key(p: &Path) -> Result<skald_net::secret::Key> {
    let t = std::fs::read_to_string(p).with_context(|| {
        format!("{} cannot be read. 'skald net token --new-key {}' makes a key", p.display(), p.display())
    })?;
    let k = unspell_key(t.trim());
    ensure!(k.is_some(), "{} does not contain a key from 'skald net token --new-key'", p.display());
    k.context("key")
}
