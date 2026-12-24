use super::*;
fn start(s: &str) -> Result<Asked, String> {
    parse("./server", s.split_whitespace().map(String::from))
}
fn host(s: &str) -> Opts {
    match start(s) {
        Ok(Asked::Host(o)) => *o,
        other => panic!("{s}: {other:?}"),
    }
}
#[test]
fn a_server_is_told_how_to_run() {
    assert_eq!(host(""), Opts::default());
    let o = host("--world /srv/w --players=60 --port 7000 --name Home --room --relay r.example");
    assert_eq!((o.world, o.players, o.port), (Some("/srv/w".into()), Some(60), Some(7000)));
    assert_eq!((&o.name[..], o.room, o.relay.as_deref()), ("Home", true, Some("r.example")));
    assert_eq!(host("--name a --name b").name, "b");
    assert_eq!(start("--version"), Ok(Asked::Version));
}
#[test]
fn a_mistake_is_named() {
    for (s, bad) in [
        ("--plyers 3", "--plyers"),
        ("--players 0", "'0'"),
        ("--players many", "'many'"),
        ("--port 70000", "'70000'"),
        ("--name", "--name"),
        ("--room=yes", "--room"),
        ("--world w --keep s", "--keep"),
        ("--relay r.example", "--room"),
        ("--settings nowhere.toml", "nowhere.toml"),
        ("relay --web 80", "--web"),
    ] {
        assert!(start(s).unwrap_err().contains(bad), "{s}: {:?}", start(s));
    }
}
#[test]
fn a_file_counts_less_than_what_is_said() {
    let p = std::env::temp_dir().join(format!("skald_words_{}.toml", std::process::id()));
    std::fs::write(&p, "name = 'File'\nplayers = 8\nkeep = 's.json'\npassword = 'x'\n").unwrap();
    let words = ["--settings", p.to_str().unwrap(), "--name", "Said", "--world", "w"].map(String::from);
    let Ok(Asked::Host(o)) = parse("s", words.into_iter()) else { panic!() };
    assert_eq!((&o.name[..], o.players, &o.password[..]), ("Said", Some(8), "x"));
    assert_eq!((o.keep, o.world), (None, Some("w".into())));
    std::fs::remove_file(p).unwrap();
}
#[test]
fn the_other_two_have_words_of_their_own() {
    assert_eq!(start("relay --rooms 5"), Ok(Asked::Relay(RelayOpts { rooms: 5, ..Default::default() })));
    let Ok(Asked::List(o)) = start("directory --web 8080 --only a=A --only b") else { panic!() };
    assert_eq!((o.web.as_deref(), &o.games[..]), (Some("8080"), &["a=A".to_string(), "b".into()][..]));
    for (s, has) in [("--help", "--world FOLDER"), ("relay -h", "--room-rate KB"), ("directory --help", "--web PORT")] {
        let Ok(Asked::Help(t)) = start(s) else { panic!("{s}") };
        assert!(t.contains(has) && t.contains("Usage: ./server"), "{t}");
    }
}
