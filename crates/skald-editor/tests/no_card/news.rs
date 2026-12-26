use super::{
    Hand,
    objects::{panel, pick, street},
    together::{LAMP, SCENE, does},
};
use skald_edit::{
    Value,
    actions::{Args, Author, act},
    json,
};
use skald_editor::actions::ALL;

fn claude() -> Author {
    Author::agent("Claude")
}
fn run(h: &mut Hand, name: &str, args: Value) -> Result<Value, String> {
    let answer = act(ALL, &mut h.shell.ed, name, &Args::from(args)).map_err(|e| format!("{e:#}"))?;
    Ok(Value::Object(answer.more))
}
fn told(h: &mut Hand) -> Vec<String> {
    h.shell.ed.catch_up();
    h.shell.ed.review.news.tell(&claude())
}

#[test]
fn the_top_bar_names_who_changed_something() {
    let (_place, mut h) = street("top_bar", &[(SCENE, LAMP)]);
    let button = |h: &Hand| {
        let all = h.shell.elements();
        all.all("Claude", Some("button")).iter().find(|e| e.name == "Claude").map(|e| e.value.clone())
    };
    let lamp = pick(&mut h, "lamp");
    assert_eq!(button(&h), None);
    does(&mut h, &claude(), lamp, "light.power", json!(9));
    assert_eq!(button(&h), Some(Some("1".into())));
    h.shell.ed.run("review.pause");
    h.frames(4);
    assert_eq!(button(&h), Some(Some("paused".into())));
    assert!(h.shell.ed.review.news.may(&claude(), true).unwrap_err().to_string().contains("paused"));
    assert!(h.shell.ed.review.news.may(&claude(), false).is_ok());
    h.shell.ed.run("review.pause");
    h.shell.ed.run("review.keep");
    h.frames(4);
    assert_eq!(button(&h), None);
}
#[test]
fn an_agent_sees_what_the_human_selected_and_shows_something_else() {
    let two = format!("{LAMP}\n[[object]]\nname = \"bench\"\n");
    let (_place, mut h) = street("shows", &[(SCENE, &two)]);
    let lamp = pick(&mut h, "lamp");
    let state = run(&mut h, "editor.state", json!({})).unwrap();
    assert_eq!((&state["scene"], &state["selected"]), (&json!("street"), &json!(["lamp"])));
    assert_eq!((&state["review"], &state["playing"]), (&json!("after"), &json!("no")));

    h.shell.ed.catch_up();
    h.shell.ed.review.news.greet(&claude());
    assert_eq!(run(&mut h, "editor.show", json!({"what": "bench"})).unwrap()["shown"], json!(["bench"]));
    assert!(told(&mut h).is_empty());
    h.frames(4);
    assert!(!panel(&h, "Hierarchy").all("bench", Some("row")).is_empty());
    assert_ne!(h.shell.ed.select.primary(), Some(lamp));

    pick(&mut h, "lamp");
    assert_eq!(told(&mut h), ["human: selected lamp"]);
    h.shell.ed.review.news.typing = true;
    assert_eq!(run(&mut h, "editor.select", json!({"what": "bench"})).unwrap()["noted"], json!("bench"));
    assert_eq!(h.shell.ed.select.primary(), Some(lamp));
    h.shell.ed.review.news.typing = false;

    let wrong = |h: &mut Hand, name: &str, args: Value| run(h, name, args).unwrap_err();
    assert!(wrong(&mut h, "editor.select", json!({"what": "bank"})).contains("bank"));
    assert!(wrong(&mut h, "editor.select", json!({"what": "lamp", "scene": "other"})).contains("'street'"));
    for place in ["../secret.toml", "scripts/none.luau:3", ""] {
        assert!(wrong(&mut h, "editor.open", json!({"place": place})).contains("there is no file"), "{place}");
    }
    assert_eq!(run(&mut h, "editor.open", json!({"place": SCENE})).unwrap()["opened"], json!(SCENE));
}
#[test]
fn an_agent_hears_what_the_human_took_back() {
    let (_place, mut h) = street("took_back", &[(SCENE, LAMP)]);
    let lamp = pick(&mut h, "lamp");
    h.shell.ed.catch_up();
    h.shell.ed.review.news.greet(&claude());
    does(&mut h, &Author::human(), lamp, "pos", json!([2, 0, 0]));
    assert_eq!(told(&mut h), ["human: lamp pos [1,0,0] → [2,0,0]"]);
    h.key("Ctrl+Z");
    assert_eq!(told(&mut h), ["human: took back 'Set pos'"]);
    h.key("Ctrl+Y");
    assert_eq!(told(&mut h), ["human: did 'Set pos' again"]);
    h.shell.ed.run("review.off");
    h.frames(4);
    assert_eq!(told(&mut h), ["human: changes of agents now count at once, no review"]);
    does(&mut h, &claude(), lamp, "light.power", json!(9));
    assert!(told(&mut h).is_empty());
}
