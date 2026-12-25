use super::{
    Bench, TOKEN, archive, failed, from_studio, locked, package,
    server::{Server, Trick},
    studio,
    zips::zip,
};
use crate::{
    Code, Net, Registry,
    fail::Fail,
    fail::clean,
    login::{Host, Login},
    net::Ask,
};
use skald_packages::source::Registries;
use std::{collections::BTreeMap, sync::Mutex};

const LIST: &str = r#"{"format": 1, "packages": []}"#;
const PATH: &str = "/index.json";

fn sent(server: &Server, path: &str) -> Vec<Option<String>> {
    server.heard(path, "authorization")
}

fn bearer() -> Option<String> {
    Some(format!("Bearer {TOKEN}"))
}

#[test]
fn a_login_goes_to_the_host_of_its_list() {
    let (bench, server, other) = (Bench::new("own-host"), Server::start(), Server::start());
    server.put(PATH, LIST);
    let registry = studio(&server, Some(TOKEN));
    bench.loader().list(&registry).unwrap();
    assert_eq!(sent(&server, PATH), [bearer()]);
    for (version, from, token) in [("1.0.0", &server, bearer()), ("2.0.0", &other, None)] {
        let items = package("lanterns", version);
        let bytes = zip(&items);
        let archive = archive(&from.put("/a.zip", bytes.clone()), &bytes);
        let wanted = locked("lanterns", version, from_studio(), &items);
        bench.loader().from_list(&registry, &wanted, &archive).unwrap();
        assert_eq!(sent(from, "/a.zip"), [token]);
    }
}

#[test]
fn a_redirect_to_another_host_gets_no_login() {
    let (bench, server, other) = (Bench::new("redirect"), Server::start(), Server::start());
    server.lead(PATH, "/moved.json");
    server.lead("/moved.json", &format!("{}/there.json", other.url));
    other.lead("/there.json", &format!("{}/back.json", server.url));
    server.put("/back.json", LIST);
    bench.loader().list(&studio(&server, Some(TOKEN))).unwrap();
    assert_eq!((sent(&server, PATH), sent(&server, "/moved.json")), (vec![bearer()], vec![bearer()]));
    assert_eq!((sent(&other, "/there.json"), sent(&server, "/back.json")), (vec![None], vec![None]));
}

#[test]
fn another_name_of_the_same_computer_is_another_host() {
    let (bench, server) = (Bench::new("names-of-hosts"), Server::start());
    server.lead(PATH, &format!("http://localhost:{}/there.json", server.port));
    server.put("/there.json", LIST);
    bench.loader().list(&studio(&server, Some(TOKEN))).unwrap();
    assert_eq!(sent(&server, "/there.json"), [None]);
}

#[test]
fn a_login_fits_scheme_host_and_port() {
    let host = |url: &str| Host::of(url).unwrap();
    let login = Login::new("X", host("https://studio.example/a"), Some(TOKEN.into())).unwrap().unwrap();
    assert_eq!(login.header(&host("https://STUDIO.example:443/b")), bearer());
    for other in ["http://studio.example/a", "https://studio.example:8443/a", "https://studio.example.evil.net/a"] {
        assert_eq!(login.header(&host(other)), None, "{other}");
    }
    assert!(Host::of("https://studio.example@evil.net/a").is_none());
}

#[test]
fn only_safe_addresses_are_asked() {
    let server = Server::start();
    server.put(PATH, LIST);
    let ask = |net: &Net, url: &str| net.ask(&Ask { url, login: None, headers: &[], limit: None }).map(drop);
    let (real, own) = (Net::new(), format!("{}{PATH}", server.url));
    for url in [own.as_str(), "http://studio.example/", "file:///etc/passwd", "ftp://a/b", "x", ""] {
        assert_eq!(failed(ask(&real, url)).0, Code::Address, "{url}");
    }
    assert_eq!(server.asked(PATH), 0);
    let bench = Bench::new("unsafe-redirect");
    for to in ["http://studio.example/", "file:///etc/passwd", "gopher://a/"] {
        assert_eq!(failed(ask(&bench.net, &server.lead("/lead", to))).0, Code::Address, "{to}");
    }
    assert_eq!(failed(ask(&bench.net, &server.lead("/round", "/round"))).0, Code::Answer);
}

static LOG: Mutex<String> = Mutex::new(String::new());

struct Ear;

impl log::Log for Ear {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        LOG.lock().unwrap().push_str(&format!("{} {}\n", record.target(), record.args()));
    }
    fn flush(&self) {}
}

#[test]
fn a_login_is_in_no_message_no_log_and_no_file() {
    const SECRET: &str = "n0body-may-see-this";
    log::set_logger(&Ear).unwrap();
    log::set_max_level(log::LevelFilter::Trace);
    let (bench, server) = (Bench::new("secret"), Server::start());
    let registry = studio(&server, Some(SECRET));
    let mut said = format!("{registry:?}{:?}", registry.login);
    let mut ask = || {
        let answer = bench.loader().list(&registry);
        said += &format!("\n{answer:?} {}", answer.as_ref().err().map(ToString::to_string).unwrap_or_default());
        assert!(bench.place.files().iter().all(|f| !String::from_utf8_lossy(&f.1).contains(SECRET)));
    };
    ask();
    for status in [401, 403, 500, 418] {
        server.put(PATH, LIST);
        server.trick(PATH, Trick::Status(status), 1);
        ask();
    }
    server.put(PATH, format!(r#"{{"format": "Bearer {SECRET}"}}"#));
    ask();
    ask();
    server.put(PATH, format!(r#"{{"format": 1, "packages": [], "you": "{SECRET}"}}"#));
    ask();
    server.put(PATH, LIST);
    ask();
    server.lead(PATH, "/round");
    server.lead("/round", "/round");
    ask();
    assert!(said.lines().count() >= 10 && said.contains("418"), "{said}");
    assert!(!said.contains(SECRET), "{said}");
    let log = LOG.lock().unwrap();
    assert!(log.contains("ureq") && !log.contains(SECRET), "{log}");
    assert!(!bench.place.files().is_empty());
}

#[test]
fn a_login_in_an_address_is_refused_and_not_repeated() {
    let bench = Bench::new("in-address");
    let address = format!("https://mira:{TOKEN}@studio.example/index.json");
    let (code, text) = failed(Registry::with("studio", &address, None));
    assert_eq!((code, text.contains(TOKEN)), (Code::Address, false), "{text}");
    for address in [format!("https://mira:{TOKEN}@studio.example/x"), format!("ssh://git:{TOKEN}@studio.example/x")] {
        let (code, text) = failed(bench.git.check(&address));
        assert_eq!((code, text.contains(TOKEN)), (Code::Address, false), "{text}");
    }
    let shown = clean(format!("no answer from 'https://mira:{TOKEN}@studio.example/x?key={TOKEN}' \u{1b}[2J\u{202e}"));
    assert_eq!(shown, "no answer from 'https://studio.example/x ?[2J?");
}

fn lists(address: &str) -> Registries {
    BTreeMap::from([("studio".to_string(), address.to_string())]).try_into().unwrap()
}

fn find(user: &Registries, project: &Registries, token: Option<&str>) -> Registry {
    Registry::among("studio", user, project, token.map(Into::into)).unwrap()
}

#[test]
fn a_login_goes_only_to_an_address_from_the_settings_of_the_user() {
    let (none, own) = (Registries::default(), lists("https://studio.example/index.json"));
    for project in [&none, &own] {
        let registry = find(&own, project, Some(TOKEN));
        assert!(registry.login.is_some() && registry.warning().is_none());
    }
    for address in ["https://evil.example/index.json", "https://studio.example/other.json"] {
        for user in [&none, &own] {
            let registry = find(user, &lists(address), Some(TOKEN));
            let text = registry.warning().unwrap();
            assert!(registry.login.is_none() && format!("{registry:?}").contains(address));
            assert!(text.contains(address) && text.contains("SKALD_TOKEN_STUDIO") && !text.contains(TOKEN), "{text}");
            let said = registry.explain(Fail::new(Code::Login, "it is closed")).text;
            assert!(said.starts_with("it is closed. The login in SKALD_TOKEN_STUDIO is not sent"), "{said}");
            assert!(find(user, &lists(address), None).warning().is_none());
        }
    }
    let (code, text) = failed(Registry::among("studio", &none, &none, Some(TOKEN.into())));
    assert_eq!((code, text.contains("[registries]")), (Code::Address, true), "{text}");
    assert_eq!(Registry::find("skald", &none, &own).unwrap().name(), "skald");
}

#[test]
fn a_login_is_one_word() {
    for bad in ["two words", "line\r\nX-Other: 1", "ümlaut"] {
        let (code, text) = failed(Registry::with("studio", "https://studio.example/", Some(bad.into())));
        assert_eq!((code, text.contains(bad)), (Code::Login, false), "{text}");
    }
    assert!(Registry::with("studio", "https://studio.example/", Some(" ".into())).unwrap().login.is_none());
}
