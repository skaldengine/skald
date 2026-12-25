use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    time::Duration,
};

type Head = HashMap<String, String>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trick {
    CutAt(usize),
    Spoil,
    NoLength,
    IgnoreRange,
    WrongRange,
    Status(u16),
    Slow(Duration),
}

#[derive(Default)]
struct Inside {
    files: HashMap<String, Vec<u8>>,
    leads: HashMap<String, String>,
    closed: HashMap<String, String>,
    tricks: HashMap<String, Vec<(Trick, usize)>>,
    asked: Vec<(String, Head)>,
}

#[derive(Clone)]
pub struct Server {
    pub url: String,
    pub port: u16,
    inside: Arc<Mutex<Inside>>,
}

impl Server {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = Self { url: format!("http://127.0.0.1:{port}"), port, inside: Arc::default() };
        let inside = server.inside.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let inside = inside.clone();
                std::thread::spawn(move || drop(answer(stream, &inside)));
            }
        });
        server
    }
    pub fn put(&self, path: &str, bytes: impl Into<Vec<u8>>) -> String {
        self.inside.lock().unwrap().files.insert(path.into(), bytes.into());
        format!("{}{path}", self.url)
    }
    pub fn lead(&self, path: &str, to: &str) -> String {
        self.inside.lock().unwrap().leads.insert(path.into(), to.into());
        format!("{}{path}", self.url)
    }
    pub fn close(&self, path: &str, token: &str) {
        self.inside.lock().unwrap().closed.insert(path.into(), format!("Bearer {token}"));
    }
    pub fn trick(&self, path: &str, trick: Trick, times: usize) {
        self.inside.lock().unwrap().tricks.entry(path.into()).or_default().push((trick, times));
    }
    pub fn asked(&self, path: &str) -> usize {
        self.inside.lock().unwrap().asked.iter().filter(|a| a.0 == path).count()
    }
    pub fn heard(&self, path: &str, header: &str) -> Vec<Option<String>> {
        let inside = self.inside.lock().unwrap();
        inside.asked.iter().filter(|a| a.0 == path).map(|a| a.1.get(header).cloned()).collect()
    }
}

impl Inside {
    fn next(&mut self, path: &str) -> Option<Trick> {
        let all = self.tricks.get_mut(path)?;
        let (trick, times) = all.first_mut()?;
        let trick = *trick;
        *times = times.saturating_sub(1);
        if *times == 0 {
            all.remove(0);
        }
        Some(trick)
    }
}

fn answer(stream: TcpStream, inside: &Mutex<Inside>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let path = line.split_whitespace().nth(1).unwrap_or("/").split('?').next().unwrap_or("/").to_string();
    let mut head = Head::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            head.insert(name.trim().to_lowercase(), value.trim().to_string());
        }
    }
    let mut out = Out(stream);
    let (file, lead, closed, trick) = {
        let mut i = inside.lock().unwrap();
        i.asked.push((path.clone(), head.clone()));
        let trick = i.next(&path);
        (i.files.get(&path).cloned(), i.leads.get(&path).cloned(), i.closed.get(&path).cloned(), trick)
    };
    if closed.is_some_and(|token| head.get("authorization") != Some(&token)) {
        return out.say("401 Unauthorized", "WWW-Authenticate: Basic realm=\"studio\"\r\n", b"");
    }
    if let Some(to) = lead {
        return out.say("302 Found", &format!("Location: {to}\r\n"), b"");
    }
    let Some(file) = file else { return out.say("404 Not Found", "", b"{}") };
    out.file(file, trick, &head)
}

struct Out(TcpStream);

impl Out {
    fn say(&mut self, status: &str, head: &str, body: &[u8]) -> std::io::Result<()> {
        self.begin(status, &format!("{head}Content-Length: {}\r\n", body.len()))?;
        self.0.write_all(body)
    }
    fn begin(&mut self, status: &str, head: &str) -> std::io::Result<()> {
        write!(self.0, "HTTP/1.1 {status}\r\n{head}Connection: close\r\n\r\n")
    }
    fn file(&mut self, mut file: Vec<u8>, trick: Option<Trick>, asked: &Head) -> std::io::Result<()> {
        if let Some(Trick::Status(s)) = trick {
            return self.say(&format!("{s} Trouble"), "", b"trouble");
        }
        let etag = format!("\"{}\"", &crate::disk::hex(&Sha256::digest(&file))[..12]);
        if asked.get("if-none-match") == Some(&etag) {
            return self.say("304 Not Modified", "", b"");
        }
        let total = file.len();
        if trick == Some(Trick::Spoil) {
            file[total / 2] ^= 0xff;
        }
        let range = asked.get("range").filter(|_| trick != Some(Trick::IgnoreRange));
        let start = range.and_then(|r| r.strip_prefix("bytes=")?.trim_end_matches('-').parse::<usize>().ok());
        if start.is_some_and(|s| s >= total) {
            return self.say("416 Range Not Satisfiable", &format!("Content-Range: bytes */{total}\r\n"), b"");
        }
        let from = start.unwrap_or(0);
        let mut head = format!("ETag: {etag}\r\n");
        if trick != Some(Trick::NoLength) {
            head += &format!("Content-Length: {}\r\n", total - from);
        }
        if start.is_some() {
            let told = if trick == Some(Trick::WrongRange) { 0 } else { from };
            head += &format!("Content-Range: bytes {told}-{}/{total}\r\n", total - 1);
        }
        self.begin(if start.is_some() { "206 Partial Content" } else { "200 OK" }, &head)?;
        let body = &file[from..];
        match trick {
            Some(Trick::CutAt(n)) => self.0.write_all(&body[..n.min(body.len())]),
            Some(Trick::Slow(pause)) => {
                for part in body.chunks(body.len().div_ceil(20).max(1)) {
                    self.0.write_all(part)?;
                    self.0.flush()?;
                    std::thread::sleep(pause);
                }
                Ok(())
            }
            _ => self.0.write_all(body),
        }
    }
}
