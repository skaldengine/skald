//! Eine Seite und eine Datei über HTTP, mehr nicht. Verschlüsseln lässt man einen Webserver davor.
use anyhow::{Context, Result};
use skald_net::door::home;
use std::{
    io::{Read, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

const PAGE: &str = include_str!("page.html");
/// So viele Leitungen zugleich. Wer langsam fragt, hält sonst alle anderen auf
const MOST: usize = 64;
const EACH: usize = 8;
/// So lange hat jemand Zeit für seine Frage, und so lang darf sie sein
const PATIENCE: Duration = Duration::from_secs(5);
const LONG: usize = 8 << 10;

struct Shown {
    page: String,
    /// Die Liste als JSON
    list: Mutex<Arc<str>>,
    busy: Mutex<Vec<IpAddr>>,
}
impl Shown {
    fn busy(&self) -> MutexGuard<'_, Vec<IpAddr>> {
        self.busy.lock().unwrap_or_else(PoisonError::into_inner)
    }
    fn enter(&self, ip: IpAddr) -> bool {
        let mut all = self.busy();
        let free = all.len() < MOST && (near(ip) || all.iter().filter(|a| **a == ip).count() < EACH);
        if free {
            all.push(ip);
        }
        free
    }
    fn leave(&self, ip: IpAddr) {
        let mut all = self.busy();
        if let Some(k) = all.iter().position(|a| *a == ip) {
            all.swap_remove(k);
        }
    }
}
fn near(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(i) => i.is_loopback() || i.is_private(),
        IpAddr::V6(i) => i.is_loopback() || i.is_unique_local(),
    }
}
pub struct Web {
    pub at: SocketAddr,
    shown: Arc<Shown>,
}
impl Web {
    /// `at`: ein Anschluss wie `8080` oder eine Adresse wie `127.0.0.1:8080`
    pub fn open(at: &str, local: bool, title: &str) -> Result<Self> {
        let own = if local { Ipv4Addr::LOCALHOST } else { Ipv4Addr::UNSPECIFIED };
        let to = match at.parse::<u16>() {
            Ok(p) => SocketAddr::from((own, p)),
            Err(_) => {
                at.parse().with_context(|| format!("--web: '{at}' has to be a port such as 8080, or 127.0.0.1:8080"))?
            }
        };
        let l = TcpListener::bind(to).with_context(|| {
            format!("TCP port {} cannot be opened. Another program uses it, or it needs more rights", to.port())
        })?;
        let page = PAGE.replace("{title}", &escaped(title));
        let shown = Arc::new(Shown { page, list: Mutex::new(r#"{"games":[]}"#.into()), busy: Mutex::default() });
        let (at, all) = (l.local_addr()?, shown.clone());
        std::thread::Builder::new().name("web".into()).spawn(move || serve(&l, &all))?;
        Ok(Self { at, shown })
    }
    pub fn show(&self, list: String) {
        *self.shown.list.lock().unwrap_or_else(PoisonError::into_inner) = list.into();
    }
}
fn serve(l: &TcpListener, all: &Arc<Shown>) {
    for s in l.incoming() {
        let Ok(s) = s else {
            // Etwa keine freie Nummer für Dateien mehr: nicht im Kreis rasen
            std::thread::sleep(Duration::from_millis(50));
            continue;
        };
        let Some(from) = s.peer_addr().ok().map(|a| home(a.ip())).filter(|a| all.enter(*a)) else { continue };
        let own = all.clone();
        let work = move || {
            let _ = answer(s, &own);
            own.leave(from);
        };
        if std::thread::Builder::new().name("web answer".into()).spawn(work).is_err() {
            all.leave(from);
        }
    }
}
fn answer(mut s: TcpStream, all: &Shown) -> std::io::Result<()> {
    s.set_read_timeout(Some(PATIENCE))?;
    s.set_write_timeout(Some(PATIENCE))?;
    let (mut text, begin, mut b) = (vec![], Instant::now(), [0; 1024]);
    while !text.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = s.read(&mut b)?;
        if n == 0 || text.len() + n > LONG || begin.elapsed() > PATIENCE {
            return Ok(());
        }
        text.extend_from_slice(&b[..n]);
    }
    let list = || all.list.lock().unwrap_or_else(PoisonError::into_inner).clone();
    s.write_all(&reply(&String::from_utf8_lossy(&text), &all.page, list))
}
/// Die ganze Antwort auf eine Frage
fn reply(asked: &str, page: &str, list: impl Fn() -> Arc<str>) -> Vec<u8> {
    let mut words = asked.lines().next().unwrap_or_default().split(' ');
    let (how, what) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
    let what = what.split('?').next().unwrap_or_default();
    let (state, kind, body): (_, _, Arc<str>) = match (how, what) {
        ("GET" | "HEAD", "/" | "/index.html") => ("200 OK", "text/html", page.into()),
        // Auch die Seite eines Spiels anderswo darf sie zeigen
        ("GET" | "HEAD", "/games.json") => ("200 OK", "application/json", list()),
        ("GET" | "HEAD", _) => ("404 Not Found", "text/plain", "There is only / and /games.json here.\n".into()),
        _ => ("405 Method Not Allowed", "text/plain", "Only GET works here.\n".into()),
    };
    let rules = "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; \
                 base-uri 'none'; form-action 'none'";
    let head = format!(
        "HTTP/1.1 {state}\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: max-age=2\r\n\
         Access-Control-Allow-Origin: *\r\nContent-Security-Policy: {rules}\r\nX-Content-Type-Options: nosniff\r\n\
         Referrer-Policy: no-referrer\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let body = if how == "HEAD" { "" } else { &body[..] };
    [head.as_bytes(), body.as_bytes()].concat()
}
fn escaped(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ask(q: &str) -> String {
        String::from_utf8(reply(&format!("{q} HTTP/1.1\r\nHost: x\r\n\r\n"), "<p>", || "[1]".into())).unwrap()
    }
    #[test]
    fn only_two_things_are_there() {
        assert!(ask("GET /").starts_with("HTTP/1.1 200 OK") && ask("GET /").ends_with("\r\n\r\n<p>"));
        assert!(ask("GET /games.json?x=1").ends_with("\r\n\r\n[1]"));
        let head = ask("HEAD /games.json");
        assert!(head.contains("Content-Length: 3\r\n") && head.ends_with("\r\n\r\n"));
        assert!(ask("GET /../etc/passwd").contains(" 404 ") && ask("POST /").contains(" 405 "));
        assert_eq!(escaped("<a> & \"b\""), "&lt;a&gt; &amp; &quot;b&quot;");
    }
    #[test]
    fn nobody_keeps_the_page_from_others() {
        let s = Shown { page: String::new(), list: Mutex::new("".into()), busy: Mutex::default() };
        let [one, other, proxy] = ["203.0.113.7", "203.0.113.8", "127.0.0.1"].map(|a| a.parse().unwrap());
        assert_eq!((0..MOST).filter(|_| s.enter(one)).count(), EACH);
        assert!(s.enter(other));
        s.leave(one);
        assert!(s.enter(one) && !s.enter(one));
        assert_eq!((0..2 * MOST).filter(|_| s.enter(proxy)).count(), MOST - EACH - 1);
    }
    #[test]
    fn somebody_with_a_browser_gets_the_list() {
        let w = Web::open("0", true, "Games & more").unwrap();
        w.show(r#"{"games":[7]}"#.into());
        let ask = |q: &str| {
            let mut s = TcpStream::connect(w.at).unwrap();
            s.write_all(format!("GET {q} HTTP/1.1\r\n\r\n").as_bytes()).unwrap();
            let mut t = String::new();
            s.read_to_string(&mut t).unwrap();
            t
        };
        assert!(ask("/games.json").ends_with(r#"{"games":[7]}"#));
        assert!(ask("/").contains("<title>Games &amp; more</title>"));
        assert!(Web::open("nowhere", true, "").is_err());
    }
}
