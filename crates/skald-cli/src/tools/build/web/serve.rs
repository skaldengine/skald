use super::{BTreeMap, Path, PathBuf, Player, Result, Site, Workspace};
use anyhow::Context;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    process::Command,
    sync::{Mutex, PoisonError},
    time::{Duration, SystemTime},
};

const PORTS: std::ops::Range<u16> = 8470..8490;
const PATIENCE: Duration = Duration::from_secs(10);
const LONG: usize = 16 << 10;

type Files = BTreeMap<String, PathBuf>;
type When = Option<SystemTime>;

pub(super) struct Served<F> {
    make: F,
    port: u16,
    last: Mutex<(When, Files)>,
}
pub fn play(root: &Workspace, game: &str, program: Option<&Path>) -> Result<()> {
    let player = Player::find(&root.home, program)?;
    let files = Site::make(root, game, &player)?.files;
    let listener = PORTS.into_iter().find_map(|p| TcpListener::bind((Ipv4Addr::LOCALHOST, p)).ok());
    let listener = listener.with_context(|| {
        format!("All ports from {} to {} are taken. Close an older 'skald play --web'.", PORTS.start, PORTS.end - 1)
    })?;
    let port = listener.local_addr()?.port();
    let of = root.game(game);
    let make = |since: When| {
        let new = newest(&of);
        let files = if new > since { Some(Site::make(root, game, &player)?.files) } else { None };
        Ok((new, files))
    };
    let served = &Served::new((newest(&of), files), port, make);
    let at = format!("http://127.0.0.1:{port}/");
    println!("The game is at {at}, only for this computer. Load the page again after a change. Ctrl+C ends it.");
    show(&at);
    std::thread::scope(|s| {
        for one in listener.incoming().flatten() {
            s.spawn(move || served.answer(one).ok());
        }
    });
    Ok(())
}
fn newest(game: &Path) -> When {
    let own = skald_core::files::walk(game).into_iter().filter(|p| Workspace::is_source(game, p));
    own.filter_map(|p| std::fs::metadata(p).ok()?.modified().ok()).max()
}
fn show(at: &str) {
    let program = match std::env::consts::OS {
        "windows" => "explorer",
        "macos" => "open",
        _ => "xdg-open",
    };
    if let Ok(mut child) = Command::new(program).arg(at).spawn() {
        std::thread::spawn(move || child.wait());
    }
}
impl<F: Fn(When) -> Result<(When, Option<Files>)>> Served<F> {
    pub(super) fn new(last: (When, Files), port: u16, make: F) -> Self {
        Self { make, port, last: Mutex::new(last) }
    }
    fn answer(&self, mut s: TcpStream) -> std::io::Result<()> {
        s.set_read_timeout(Some(PATIENCE))?;
        s.set_write_timeout(Some(PATIENCE))?;
        let (mut asked, mut b) = (vec![], [0; 1024]);
        while !asked.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = s.read(&mut b)?;
            if n == 0 || asked.len() + n > LONG {
                return Ok(());
            }
            asked.extend_from_slice(&b[..n]);
        }
        s.write_all(&self.reply(&String::from_utf8_lossy(&asked)))
    }
    pub(super) fn reply(&self, asked: &str) -> Vec<u8> {
        let mut lines = asked.lines();
        let mut words = lines.next().unwrap_or_default().split(' ');
        let (how, what) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
        let mut host = lines.filter_map(|l| l.split_once(':')).filter(|l| l.0.eq_ignore_ascii_case("host"));
        let own = ["127.0.0.1", "localhost"].map(|n| format!("{n}:{}", self.port));
        let (state, kind, body) = if !host.next().is_some_and(|h| own.iter().any(|o| o == h.1.trim())) {
            ("403 Forbidden", "text/plain", b"This page is only for this computer.".to_vec())
        } else if !matches!(how, "GET" | "HEAD") {
            ("405 Method Not Allowed", "text/plain", b"Only GET works here.".to_vec())
        } else {
            self.find(what.split('?').next().unwrap_or_default())
        };
        let head = format!(
            "HTTP/1.1 {state}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\n\
             X-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
            body.len()
        );
        if how == "HEAD" { head.into() } else { [head.as_bytes(), &body].concat() }
    }
    fn find(&self, what: &str) -> (&'static str, &'static str, Vec<u8>) {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let name = if what == "/" { "index.html" } else { what.trim_start_matches('/') };
        if name == "index.html" {
            match (self.make)(last.0) {
                Ok((at, Some(files))) => *last = (at, files),
                Ok(_) => {}
                Err(e) => return ("500 Internal Server Error", "text/plain; charset=utf-8", format!("{e:#}").into()),
            }
        }
        let Some(b) = last.1.get(name).and_then(|p| std::fs::read(p).ok()) else {
            return ("404 Not Found", "text/plain", b"There is no such file.".to_vec());
        };
        ("200 OK", kind(name), b)
    }
}
fn kind(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or_default() {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::bail;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn only_the_files_of_the_page_and_only_for_this_computer() {
        let dir = std::env::temp_dir().join(format!("skald_web_serve_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = |n: &str, t: &str| {
            std::fs::write(dir.join(t), t).unwrap();
            (n.to_string(), dir.join(t))
        };
        let old = Files::from([file("index.html", "old"), file("a.js", "1")]);
        let new = Files::from([file("index.html", "new")]);
        let turn = AtomicU32::new(0);
        let make = |_: When| match turn.fetch_add(1, Ordering::Relaxed) {
            0 => Ok((None, None)),
            1 => Ok((None, Some(new.clone()))),
            _ => bail!("scenes/start.toml, line 3"),
        };
        let s = Served::new((None, old), 8470, make);
        let ask = |what: &str, host: &str| {
            String::from_utf8(s.reply(&format!("{what} HTTP/1.1\r\nHost: {host}\r\n\r\n"))).unwrap()
        };
        let own = "127.0.0.1:8470";
        assert!(ask("GET /a.js?x", own).starts_with("HTTP/1.1 200 OK\r\nContent-Type: text/javascript"));
        assert!(ask("GET /a.js", "evil.example:8470").contains(" 403 "));
        assert!(ask("GET /../serve.rs", own).contains(" 404 ") && ask("POST /", own).contains(" 405 "));
        assert!(ask("GET /", "localhost:8470").ends_with("\r\n\r\nold"));
        assert!(ask("GET /a.js", own).ends_with("\r\n\r\n1"));
        assert!(ask("GET /", own).ends_with("\r\n\r\nnew") && ask("GET /a.js", own).contains(" 404 "));
        assert!(ask("GET /", own).ends_with("scenes/start.toml, line 3"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
