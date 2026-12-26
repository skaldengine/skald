use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

const MOST: usize = 64 << 20;

pub fn read(from: &mut impl BufRead) -> Result<Option<Value>> {
    let mut size = None;
    loop {
        let mut line = String::new();
        if from.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            size = value.trim().parse::<usize>().ok();
        }
    }
    let size = size.context("a message without Content-Length")?;
    ensure!(size <= MOST, "a message of {size} bytes is too large");
    let mut body = vec![0; size];
    from.read_exact(&mut body)?;
    Ok(Some(serde_json::from_slice(&body)?))
}

pub struct Out<W> {
    to: W,
    count: u64,
}
impl<W: Write> Out<W> {
    pub fn new(to: W) -> Self {
        Self { to, count: 0 }
    }
    fn send(&mut self, mut v: Value) -> Result<()> {
        self.count += 1;
        v["seq"] = json!(self.count);
        let text = v.to_string();
        write!(self.to, "Content-Length: {}\r\n\r\n{text}", text.len())?;
        Ok(self.to.flush()?)
    }
    pub fn event(&mut self, name: &str, body: Value) -> Result<()> {
        self.send(json!({ "type": "event", "event": name, "body": body }))
    }
    pub fn answer(&mut self, to: &Value, r: Result<Value>) -> Result<()> {
        let mut v = json!({ "type": "response", "request_seq": to["seq"], "command": to["command"] });
        match r {
            Ok(body) => (v["success"], v["body"]) = (json!(true), body),
            Err(e) => {
                let text = format!("{e:#}");
                let whole = json!({ "id": 1, "format": "{text}", "variables": { "text": text }, "showUser": true });
                (v["success"], v["message"], v["body"]) = (json!(false), json!(text), json!({ "error": whole }));
            }
        }
        self.send(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_go_there_and_back() {
        let mut to = vec![];
        let mut o = Out::new(&mut to);
        o.event("output", json!({ "output": "Grüße\n" })).unwrap();
        o.answer(&json!({ "seq": 4, "command": "next" }), Err(anyhow::anyhow!("no"))).unwrap();
        let mut from = &to[..];
        let first = read(&mut from).unwrap().unwrap();
        assert_eq!((first["seq"].as_u64(), first["body"]["output"].as_str()), (Some(1), Some("Grüße\n")));
        let second = read(&mut from).unwrap().unwrap();
        assert_eq!((second["request_seq"].as_u64(), second["success"].as_bool()), (Some(4), Some(false)));
        assert_eq!(second["message"], "no");
        assert!(read(&mut from).unwrap().is_none());
        assert!(read(&mut &b"Other: 3\r\n\r\n"[..]).is_err());
    }
}
