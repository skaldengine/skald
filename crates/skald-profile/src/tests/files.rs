use super::{add, calm, play};
use crate::{Drawn, Frame, Garbage, Line, Memory, Recording, Search, short};

fn recorded() -> Recording {
    let mut t = play(60);
    let bad = Frame {
        lines: vec![Line { at: "scripts/yard.luau:12", function: "tick", ms: 30.0 }],
        searches: vec![Search { at: "scripts/yard.luau:12", call: "all", calls: 3, things: 9000, ms: 20.0 }],
        memory: Memory { textures: 1 << 20, models: 2, sounds: 3, scripts: 4, card: 5, program: 6 << 20 },
        drawn: Drawn { things: 1, copies: 2, clusters: 3, triangles: 4, lamps: 5 },
        garbage: Garbage { made: 7, freed: 8 },
        ..calm(33.0, 1.0, 1.0, 0.0)
    };
    add(&mut t, bad);
    let at = t.back(0).unwrap().at;
    t.event("loading", "oak", at + 0.01, 4.0, 9);
    t.judge(0).unwrap();
    Recording { game: "yard".into(), target_ms: 16.0, ..Recording::of(&t, 30) }
}
#[test]
fn a_recording_comes_back_as_it_was() {
    let r = recorded();
    let text = r.text().unwrap();
    let back = Recording::parse(&text).unwrap();
    assert_eq!((back.frames.len(), back.stutters.len()), (30, 1));
    assert_eq!(back.text().unwrap(), text);
    let (a, b) = (&r.frames[29], &back.frames[29]);
    assert_eq!((&a.lines, &a.searches, &a.events[0].what), (&b.lines, &b.searches, &b.events[0].what));
    assert_eq!((a.memory, a.drawn, a.garbage, a.nr), (b.memory, b.drawn, b.garbage, b.nr));
    assert_eq!(back.stutters[0].causes, r.stutters[0].causes);
}
#[test]
fn a_ten_second_recording_stays_small() {
    let mut t = play(600);
    let text = Recording::of(&t, 600).text().unwrap();
    assert!(text.len() < 200_000, "{} bytes", text.len());
    t.clear();
    assert!(Recording::of(&t, 600).frames.is_empty());
}
#[test]
fn foreign_and_newer_files_are_refused_in_plain_words() {
    let no = |t: &str| Recording::parse(t).unwrap_err().to_string();
    assert!(no("{}").contains("no recording") && no("hello").contains("no recording"));
    let new = recorded().text().unwrap().replacen("\"skald_profile\":1", "\"skald_profile\":99", 1);
    assert!(no(&new).contains("newer Skald"));
    let broken = recorded().text().unwrap().replacen("\"scene\":0", "\"scene\":7777", 1);
    assert!(no(&broken).contains("damaged"));
}
#[test]
fn the_answer_for_agents_is_short_and_names_line_and_help() {
    let v = short(&recorded());
    assert_eq!(v["stutters"][0]["causes"][0]["id"], "script-search");
    assert_eq!(v["stutters"][0]["causes"][0]["at"], "scripts/yard.luau:12");
    assert_eq!((v["frames"].as_u64(), v["stutter_count"].as_u64()), (Some(30), Some(1)));
    assert_eq!(v["memory"]["textures_mb"], 1.0);
    assert!(v.to_string().len() < 2500, "{}", v.to_string().len());
    assert!(short(&Recording::default())["always"].as_array().unwrap().is_empty());
}
