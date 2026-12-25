//! MCP über Standard-Ein- und Ausgabe: eine JSON-Nachricht je Zeile.
mod groups;
mod picture;
mod tools;

#[cfg(test)]
pub use groups::call as by_group;
#[cfg(test)]
pub use tools::list;

use anyhow::Result;
use serde_json::{Value, json};
use skald_core::files::Workspace;
use std::io::{BufRead, Write};

const INSTRUCTIONS: &str = "Skald is a game engine whose games are folders of text files. \
    Change a file of the game, then call 'change': it returns a comparison picture, errors and GPU cost. \
    'look' shows the picture, 'docs' explains scripts and file formats. \
    'object', 'component' and 'prefab' change scenes object by object: an address is a path such as car/lamp, car/*, \
    car/**, tag:tree, model:lamp or has:light. With dry they only say what would change, 'edit' takes steps back.";

pub fn serve(root: &Workspace, game: &str) -> Result<()> {
    let mut out = std::io::stdout();
    for l in std::io::stdin().lock().lines() {
        let Ok(j) = serde_json::from_str::<Value>(&l?) else { continue };
        // Benachrichtigungen haben keine id und bekommen keine Antwort
        let Some(id) = j.get("id").filter(|i| !i.is_null()) else { continue };
        let method = j["method"].as_str().unwrap_or("");
        let a = match answer(root, game, method, &j["params"]) {
            Some(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
            None => {
                let e = json!({"code": -32601, "message": format!("Unknown method '{method}'")});
                json!({"jsonrpc": "2.0", "id": id, "error": e})
            }
        };
        writeln!(out, "{a}")?;
        out.flush()?;
    }
    Ok(())
}
/// `None`: diese Methode gibt es nicht
fn answer(root: &Workspace, game: &str, method: &str, params: &Value) -> Option<Value> {
    Some(match method {
        "initialize" => json!({
            "protocolVersion": params["protocolVersion"].as_str().unwrap_or("2025-06-18"),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "skald", "version": env!("CARGO_PKG_VERSION")},
            "instructions": INSTRUCTIONS,
        }),
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools::list()}),
        "tools/call" => {
            let args = params["arguments"].as_object().cloned().unwrap_or_default();
            tools::call(root, game, params["name"].as_str().unwrap_or(""), args)
        }
        _ => return None,
    })
}
