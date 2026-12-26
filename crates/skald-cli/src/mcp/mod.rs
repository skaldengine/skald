mod groups;
pub mod lines;
mod picture;
mod seat;
mod tools;

#[cfg(test)]
pub use groups::{call as by_group, old_editor};
#[cfg(test)]
pub use tools::list;

use anyhow::Result;
use seat::Seat;
use serde_json::{Value, json};
use std::{
    io::{BufRead, Write},
    path::Path,
};

const INSTRUCTIONS: &str = "Skald is a game engine whose games are folders of text files. \
    Change a file of the game, then call 'change': it returns a comparison picture, errors and GPU cost. \
    'look' shows the picture, 'docs' explains scripts and file formats. \
    'object', 'component' and 'prefab' change scenes object by object: an address is a path such as car/lamp, car/*, \
    car/**, tag:tree, model:lamp or has:light. With dry they only say what would change, 'edit' takes steps back. \
    'data' reads and writes every other text file of the game. 'project', 'stock' and 'measure' hold the commands of \
    the command line: package, build, model new, sound new, film and more. 'docs agents' walks through a small game.";

pub fn serve(home: &Path, at: &Path, named: Option<&str>) -> Result<()> {
    let mut seat = Seat::new(home, at, named);
    let mut out = std::io::stdout();
    for l in std::io::stdin().lock().lines() {
        let Ok(j) = serde_json::from_str::<Value>(&l?) else { continue };
        let Some(id) = j.get("id").filter(|i| !i.is_null()) else { continue };
        let method = j["method"].as_str().unwrap_or("");
        let a = match answer(&mut seat, method, &j["params"]) {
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
fn answer(seat: &mut Seat, method: &str, params: &Value) -> Option<Value> {
    Some(match method {
        "initialize" => {
            crate::acts::voice::greeted(params);
            json!({
                "protocolVersion": params["protocolVersion"].as_str().unwrap_or("2025-06-18"),
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "skald", "version": env!("CARGO_PKG_VERSION")},
                "instructions": INSTRUCTIONS,
            })
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools::list()}),
        "tools/call" => {
            let args = params["arguments"].as_object().cloned().unwrap_or_default();
            tools::call(seat, params["name"].as_str().unwrap_or(""), args)
        }
        _ => return None,
    })
}
