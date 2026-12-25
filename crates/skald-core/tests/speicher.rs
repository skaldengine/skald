//! `store`: Was ein Skript an gelesenen Tabellen ändert, bleibt, ohne dass es sie noch einmal zuweist.
mod hilfe;

use hilfe::{game, run};
use skald_core::{assets::Assets, script::Game};
use std::time::Duration;

fn world(name: &str, script: &str) -> (Assets, Game) {
    let files = [
        ("scenes/s.toml", "[[entity]]\nname = \"tor\"\npos = [0, 1, 0]\nlight = {}\n"),
        ("scripts/s.luau", script),
        ("scenes/t.toml", ""),
        ("scripts/t.luau", ""),
    ];
    let a = game(&format!("speicher_{name}"), &files);
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (a, g)
}
/// Eine Zahl aus dem Stand in der Welt, nicht aus dem Skript
fn number(g: &Game, path: &str) -> Option<f64> {
    let w = g.world.borrow();
    let mut parts = path.split('.');
    let first = w.store.get(parts.next()?)?;
    let end = parts.try_fold(first, |v, k| match k.parse::<usize>() {
        Ok(i) => v.get(i),
        Err(_) => v.get(k),
    })?;
    end.as_f64()
}
#[test]
fn nested_changes_are_kept() {
    let (a, mut g) = world(
        "tief",
        "store.run = { number = 1, cards = { 7 }, foe = { hp = 30 } }
        function tick() store.run.number += 1; store.run.foe.hp -= 1 end",
    );
    run(&mut g, &a, 3);
    assert_eq!((number(&g, "run.number"), number(&g, "run.foe.hp")), (Some(4.0), Some(27.0)));
    g.eval("table.insert(store.run.cards, 9); store.run.foe.hp = nil").unwrap();
    assert_eq!((number(&g, "run.cards.1"), number(&g, "run.foe.hp")), (Some(9.0), None));
}
#[test]
fn a_table_somebody_holds_stays_alive() {
    let (a, mut g) = world("halten", "store.run = { cards = { 1 } }; cards = store.run.cards; run = store.run");
    run(&mut g, &a, 5);
    g.world.borrow_mut().store_dirty = false;
    run(&mut g, &a, 5);
    assert!(!g.world.borrow().store_dirty, "nothing changed, so there is nothing to write");
    g.eval("go(function() wait(0.1); table.insert(cards, 2) end)").unwrap();
    run(&mut g, &a, 12);
    assert_eq!(number(&g, "run.cards.1"), Some(2.0));
    // Gelesen, geändert, zugewiesen: Es ist noch dieselbe Tabelle
    g.eval("run.gold = 5; store.run = run; run.gold = 6").unwrap();
    assert_eq!(number(&g, "run.gold"), Some(6.0));
    assert_eq!(g.eval("return store.run == run").unwrap(), "true");
}
#[test]
fn assigning_copies() {
    let (a, mut g) = world("kopie", "D = { hp = 5, at = v3(1, 2, 3) }; store.hero = D");
    g.eval("store.hero.hp -= 1; D.hp = 100").unwrap();
    run(&mut g, &a, 1);
    assert_eq!(number(&g, "hero.hp"), Some(4.0));
    // Ein Ort ist schon vor dem Laden, was er danach wäre
    assert_eq!(g.eval("return D.hp, store.hero.at[2]").unwrap(), "100 2");
    g.eval("store.hero = nil").unwrap();
    run(&mut g, &a, 1);
    assert_eq!(g.eval("return store.hero == nil").unwrap(), "true");
}
#[test]
fn what_cannot_be_kept_is_named() {
    let (a, mut g) = world("falsch", "store.run = { gold = 5 }");
    g.eval("store.run.foe = { who = world:find('tor') }").unwrap();
    g.eval("store.best = { hits = {} }; store.best.hits[7] = 1").unwrap();
    run(&mut g, &a, 2);
    let log = g.world.borrow().log.join("\n");
    assert!(log.contains("store.run.foe.who is a userdata") && log.contains("is lost"), "{log}");
    assert!(log.contains("store.best.hits has keys"), "{log}");
    assert_eq!((number(&g, "run.gold"), g.eval("return store.run.foe").unwrap()), (Some(5.0), "nil".into()));
    // Eine Zuweisung sagt es sofort
    assert!(g.eval("store.run = { who = world:find('tor') }").is_err());
}
#[test]
fn a_store_nested_too_deep_is_refused_before_it_is_saved() {
    let chain = "local function chain(n) local t = {}; for _ = 2, n do t = { t } end; return t end ";
    let (a, mut g) = world("nested", "store.run = { gold = 5 }");
    g.eval(&format!("{chain} store.list = chain(100)")).unwrap();
    for n in [101, 100_000] {
        let e = g.eval(&format!("{chain} store.list = chain({n})")).unwrap_err().to_string();
        assert!(e.contains("store.list is nested more than 100 tables deep"), "{e}");
    }
    let e = g.eval("local t = {}; t.a = t; t.b = t; store.list = t").unwrap_err().to_string();
    assert!(e.contains("store.list contains itself"), "{e}");
    g.eval(&format!("{chain} store.run.list = chain(100_000)")).unwrap();
    run(&mut g, &a, 2);
    let log = g.world.borrow().log.join("\n");
    assert!(log.contains("store.run is nested more than 100 tables deep") && log.contains("is lost"), "{log}");
    assert_eq!((number(&g, "run.gold"), g.eval("return store.run.list").unwrap()), (Some(5.0), "nil".into()));
    let text = serde_json::to_string(&g.world.borrow().store).unwrap();
    serde_json::from_str::<serde_json::Value>(&text).unwrap();
}
#[test]
fn saving_and_leaving_take_the_last_change_along() {
    let (a, mut g) = world("gehen", "store.run = { gold = 1 }");
    let code = "store.run.gold = 2; _saves.write('one'); local _, s = _saves.read('one'); return s.run.gold";
    assert_eq!(g.eval(code).unwrap(), "2");
    g.eval("go(function() wait(0); store.run.gold = 3; world:load('t') end)").unwrap();
    run(&mut g, &a, 3);
    assert_eq!((&g.world.borrow().scene_name[..], number(&g, "run.gold")), ("t", Some(3.0)));
}
#[test]
fn going_back_in_time_finds_the_same_store() {
    let (a, mut g) = world(
        "zeit",
        "store.run = { n = 0, list = {} }
        function tick()
            store.run.n += rand()
            if #store.run.list < 9 then table.insert(store.run.list, store.run.n) end
        end",
    );
    run(&mut g, &a, 6);
    let then = g.world.borrow().store.clone();
    run(&mut g, &a, 6);
    let back = g.resimulate(&a, 6, Duration::MAX).unwrap();
    assert_eq!(back.world.borrow().store, then);
}
#[test]
fn what_a_script_made_below_a_parent_hangs_there_after_loading() {
    let (a, mut g) = world("baum", "");
    g.eval(
        "for _, n in { 'leaf', 'twig' } do world:spawn({ name = n, pos = v3(3, 0, 0), save = true }) end
        world:spawn({ name = 'ghost', pos = v3(5, 0, 0) })
        world:spawn({ name = 'flag', pos = v3(5, 2, 0), save = true })",
    )
    .unwrap();
    {
        let mut w = g.world.borrow_mut();
        for (child, up) in [("leaf", "twig"), ("twig", "tor"), ("flag", "ghost")] {
            let (child, up) = (w.find(child), w.find(up));
            w.hang_in_place(child.unwrap(), up).unwrap();
        }
    }
    g.eval("world:find('tor').pos += UP").unwrap();
    run(&mut g, &a, 2);
    let look = |g: &Game| {
        let w = g.world.borrow();
        ["tor", "twig", "leaf", "flag"].map(|n| {
            let e = w.get(w.find(n).unwrap()).unwrap();
            let up = e.parent().and_then(|up| w.get(up)).map(|e| e.name.clone());
            (up, (e.pos * 100.0).round().as_ivec3().to_array())
        })
    };
    let mut then = look(&g);
    assert_eq!((then[1].0.as_deref(), then[2].0.as_deref()), (Some("tor"), Some("twig")));
    assert_eq!((then[2].1, then[3].1), ([300, 100, 0], [500, 200, 0]));
    then[3].0 = None;
    for _ in 0..2 {
        let store = g.world.borrow_mut().kept(true);
        g = Game::new(&a, "s", store).unwrap();
        assert!(g.world.borrow().find("ghost").is_none());
        assert_eq!(look(&g), then);
        run(&mut g, &a, 2);
        assert_eq!(look(&g), then);
    }
}
