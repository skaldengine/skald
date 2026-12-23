//! Allein ist es dasselbe Spiel, und dieselbe Leitung ergibt jedes Mal dasselbe.
use super::{Member, Party, hilfe, opts, run, say, world};

#[test]
fn alone_it_is_the_same_game() {
    let a = world("netz_allein");
    let mut g = skald_core::script::Game::new(&a, "s", Default::default()).unwrap();
    hilfe::run(&mut g, &a, 5);
    assert_eq!(
        g.eval("return net.server, net.online, net.me.id, #net.players, net.me.figure.net.health").unwrap(),
        "true false 1 1 100"
    );
    g.eval("net.send('throw', v3(0, 1, 0)); net.send('cheer', 'yes', net.me)").unwrap();
    hilfe::run(&mut g, &a, 2);
    assert_eq!(g.eval("return balls(), net.state.score, log[#log]").unwrap(), "2 1 score 0 1");
    // Einer, den das Skript lenkt, und er geht mit seiner Figur
    g.eval("robo = net.add_bot('Robo')").unwrap();
    hilfe::run(&mut g, &a, 2);
    assert_eq!(g.eval("return robo.bot, #world:all('player'), robo.figure.net.owner == robo").unwrap(), "true 2 true");
    g.eval("net.kick(robo)").unwrap();
    hilfe::run(&mut g, &a, 3);
    assert_eq!(g.eval("return #world:all('player'), #net.players").unwrap(), "1 1");
}
#[test]
fn it_is_the_same_every_time() {
    let a = world("netz_immer");
    let play = || {
        let mut p = Party::new(&a, &opts(3, 0.1, 90, true)).unwrap();
        run(&mut p, &a, 6.0);
        let mut r = p.report();
        r["server_step_ms"].take();
        let at = |m: &mut Member| {
            say(m, "local s = ''; for _, e in world:all('player') do s ..= tostring(e.pos) end return s")
        };
        (r.to_string(), at(&mut p.host), at(&mut p.guests[1]))
    };
    assert_eq!(play(), play());
}
