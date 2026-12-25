use super::{Assets, NET, Party, SCENE, SCRIPT, opts, run, say, stadt::SIM, world_of, zurueck};
use skald_net::{
    bits::{Reader, Writer},
    conn::{Conn, TALK},
    door::{Guest, News, Phase, Wish},
    line::{Dice, Line, Quality, Time},
};
use std::net::SocketAddr;

struct Caller {
    door: Guest,
    line: Box<dyn Line>,
    heard: Vec<(bool, Vec<u8>)>,
}
impl Caller {
    fn new(p: &Party, nr: u8) -> Self {
        let mut n = p.guests[1].game.net.as_ref().unwrap().borrow_mut();
        let of = n.role.follow().map(|f| f.door.wish.clone());
        let of = of.or_else(|| Some(n.round()?.guest()?.wish.clone())).expect("the second guest has no server");
        let wish = Wish { name: "Caller".into(), known: vec![], own: None, heir: None, ..of };
        let at = SocketAddr::from(([10, 0, 2, nr], 5000));
        Self { door: Guest::new(wish, p.now), line: Box::new(p.air.wire(at)), heard: vec![] }
    }
    fn hear(&mut self, now: Time) {
        self.door.pump(&mut *self.line, now);
        for n in std::mem::take(&mut self.door.news) {
            match n {
                News::Letter { data, .. } => self.heard.push((true, data)),
                News::Card { data, .. } => self.heard.push((false, data)),
                _ => {}
            }
        }
    }
    fn epoch(&self) -> Option<u8> {
        self.heard.iter().rev().filter(|h| h.0).find_map(|h| {
            let mut r = Reader::new(&h.1);
            if !matches!(r.get(5), Ok(1 | 7)) {
                return None;
            }
            r.long().ok()?;
            Some(r.get(8).ok()? as u8)
        })
    }
    fn send(&mut self, sure: bool, data: Vec<u8>) {
        self.door.conn().into_iter().for_each(|c| put(c, sure, &data));
    }
    fn flush(&mut self, now: Time) {
        self.door.flush(&mut *self.line, now);
    }
}
fn put(c: &mut Conn, sure: bool, data: &[u8]) {
    if sure {
        c.write(TALK, data);
    } else {
        c.card(None, data.to_vec());
    }
}
fn tell_first(p: &mut Party, sure: bool, data: &[u8]) {
    let mut n = p.host.game.net.as_ref().unwrap().borrow_mut();
    if let Some(s) = n.role.serve() {
        s.door.conn(0).into_iter().for_each(|c| put(c, sure, data));
    } else if let Some(h) = n.round().and_then(|r| r.host()) {
        h.conn(0).into_iter().for_each(|c| put(c, sure, data));
    }
}
fn ready(epoch: u8) -> Vec<u8> {
    let mut w = Writer::new();
    w.put(5, 5);
    w.put(epoch as u32, 8);
    w.done()
}
fn hi(p: &Party) -> Vec<u8> {
    let n = p.host.game.net.as_ref().unwrap().borrow();
    let mut w = Writer::new();
    w.put(6, 5);
    w.small(n.rules.messages.iter().position(|m| m.name == "hi").unwrap() as u32);
    w.put(0, 32);
    w.done()
}
fn asks() -> Vec<Vec<u8>> {
    use skald_sim::share::Wish;
    let hut = Wish::Build { kind: "hut".into(), at: [10.0, 8.0], yaw: 0.0 };
    let all = [hut, Wish::Undo, Wish::Again, Wish::News, Wish::Speed(2.0)];
    let letter = |b: Vec<u8>| {
        let mut w = Writer::new();
        w.put(0, 5);
        w.blob(&b);
        w.done()
    };
    all.iter().flat_map(|w| w.pack().unwrap()).map(letter).collect()
}
fn mixed(d: &mut Dice, real: &[Vec<u8>]) -> Vec<u8> {
    let some = |d: &mut Dice| real.get(d.below(real.len() as u32) as usize).cloned().unwrap_or_default();
    let mut b = some(d);
    match d.below(5) {
        0 => b = (0..1 + d.below(300)).map(|_| d.next() as u8).collect(),
        1 => {
            let other = some(d);
            b.truncate(d.below(b.len() as u32 + 1) as usize);
            b.extend_from_slice(&other[d.below(other.len() as u32 + 1) as usize..]);
        }
        2 => b.truncate(d.below(b.len() as u32 + 1) as usize),
        3 => {
            for _ in 0..1 + d.below(4) {
                let k = d.below(b.len() as u32) as usize;
                let bit = 1 << d.below(8);
                b.iter_mut().skip(k).take(1).for_each(|v| *v ^= bit);
            }
        }
        _ => {}
    }
    b
}
fn game(name: &str, net: &str, script: &str, sim: Option<&str>) -> Assets {
    let net = format!("{net}[message.hi]\nfrom = \"client\"\n");
    let script = format!("{script}net.on(\"hi\", function(p) table.insert(log, \"hi \" .. p.name) end)\n");
    let scene = format!("{}{SCENE}", if sim.is_some() { "sim = \"dorf\"\n" } else { "" });
    let files = [
        ("net.toml", &net[..]),
        ("scenes/s.toml", &scene[..]),
        ("scenes/zwei.toml", &scene[..]),
        ("scripts/s.luau", &script[..]),
        ("scripts/zwei.luau", &script[..]),
        ("sims/dorf.toml", sim.unwrap_or(SIM)),
    ];
    world_of(name, &files)
}
fn games(name: &str) -> [Assets; 3] {
    let together = format!("[share]\nway = \"together\"\n{SIM}");
    let net = format!("hand_over = true\n{NET}");
    [
        game(&format!("{name}_a"), &net, SCRIPT, Some(SIM)),
        game(&format!("{name}_b"), &net, SCRIPT, Some(&together)),
        game(&format!("{name}_c"), zurueck::NET, zurueck::SCRIPT, None),
    ]
}
fn plays_on(a: &Assets, p: &mut Party, who: usize) {
    run(p, a, 1.0);
    let name = say(&mut p.guests[who], "net.send('hi') return net.me.name");
    run(p, a, 1.0);
    let log = say(&mut p.host, "return table.concat(log, ', ')");
    assert!(log.contains(&format!("hi {name}")), "{log}");
}
fn change_scene(p: &mut Party) {
    say(&mut p.host, "world:load(if world.scene == 'zwei' then 's' else 'zwei')");
}

#[test]
fn messages_count_only_once_the_seat_is_ready() {
    let a = game("netz_letters", NET, SCRIPT, None);
    let mut p = Party::new(&a, &opts(2, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 1.0);
    let epoch = p.host.game.net.as_ref().unwrap().borrow_mut().role.serve().unwrap().epoch;
    let (mut c, mut told) = (Caller::new(&p, 1), false);
    p.air.set(SocketAddr::from(([10, 0, 2, 1], 5000)), Quality::default());
    for _ in 0..120 {
        c.hear(p.now);
        if c.door.phase == Phase::Entering && !std::mem::replace(&mut told, true) {
            c.flush(p.now);
            let hi = hi(&p);
            c.send(true, hi.clone());
            c.send(true, ready(epoch));
            c.send(true, hi);
        }
        c.flush(p.now);
        p.step(&a).unwrap();
    }
    assert!(told && matches!(c.door.phase, Phase::In(_)), "{:?}", c.door.phase);
    let log = say(&mut p.host, "return table.concat(log, ', ')");
    assert!(log.ends_with("join Caller, hi Caller"), "{log}");
    plays_on(&a, &mut p, 1);
}
#[test]
fn a_host_reads_letters_of_any_kind() {
    for (k, a) in games("netz_letters_host").iter().enumerate() {
        let mut p = Party::new(a, &opts(2, 0.0, 30, false)).unwrap();
        run(&mut p, a, 1.0);
        let mut d = Dice(40 + k as u64);
        let mut real = asks();
        real.extend([hi(&p), ready(0), ready(1), ready(2)]);
        for nr in 0..16_u8 {
            let (mut c, mut told) = (Caller::new(&p, nr + 1), None);
            for step in 0..40 {
                c.hear(p.now);
                let inside = matches!(c.door.phase, Phase::In(_));
                let epoch = c.epoch().filter(|e| nr % 4 > 1 && Some(*e) != told);
                if let Some(e) = epoch {
                    c.send(true, ready(e));
                    told = Some(e);
                }
                if nr % 4 == 0 || (inside && nr % 4 == 1) || (told.is_some() && step > 10) {
                    for _ in 0..2 {
                        let sure = d.chance(0.2);
                        c.send(sure, mixed(&mut d, &real));
                    }
                }
                if nr % 4 == 3 && step == 20 {
                    change_scene(&mut p);
                }
                c.flush(p.now);
                p.step(a).unwrap();
            }
            real.extend(c.heard.drain(..).take(8).map(|h| h.1));
            c.door.leave(&mut *c.line, p.now);
            run(&mut p, a, 0.1);
        }
        assert_eq!(p.lost(), None);
        plays_on(a, &mut p, 0);
        plays_on(a, &mut p, 1);
    }
}
#[test]
fn a_guest_reads_letters_of_any_kind() {
    for (k, a) in games("netz_letters_guest").iter().enumerate() {
        for seed in 0..3 {
            let mut p = Party::new(a, &opts(2, 0.0, 30, false)).unwrap();
            let mut d = Dice(70 + k as u64 * 10 + seed);
            let (mut c, mut told) = (Caller::new(&p, 1), None);
            for step in 0..240 {
                c.hear(p.now);
                let epoch = c.epoch().filter(|e| Some(*e) != told);
                if let Some(e) = epoch {
                    c.send(true, ready(e));
                    told = Some(e);
                }
                c.flush(p.now);
                if step == 100 || step == 180 {
                    change_scene(&mut p);
                }
                if step > 40 && !c.heard.is_empty() {
                    let real = &c.heard[d.below(c.heard.len() as u32) as usize];
                    let (sure, near) = (real.0, [real.1.clone(), c.heard[0].1.clone()]);
                    tell_first(&mut p, sure, &mixed(&mut d, &near));
                }
                if let Err(e) = p.step(a) {
                    assert!(format!("{e:#}").starts_with("player 1"), "{e:#}");
                }
            }
            c.door.leave(&mut *c.line, p.now);
            p.guests.remove(0);
            plays_on(a, &mut p, 0);
        }
    }
}
