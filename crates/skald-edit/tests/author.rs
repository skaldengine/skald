use serde_json::json;
use skald_edit::actions::{Agents, Author, Fate, Review, Who};

#[test]
fn an_author_is_written_with_only_what_is_known() {
    assert_eq!(json!(Author::human()), json!({"kind": "human"}));
    let claude = Author::agent(" Claude ").within("Make the market warmer");
    let text = json!({"kind": "agent", "name": "Claude", "task": "Make the market warmer"});
    assert_eq!(json!(claude), text);
    assert_eq!(serde_json::from_value::<Author>(text).unwrap(), claude);
    assert_eq!(serde_json::from_value::<Author>(json!({"kind": "file"})).unwrap(), Author::file());
    let all = [Author::human(), claude, Author::agent(""), Author::file(), Author::game()];
    let titles: Vec<&str> = all.iter().map(Author::title).collect();
    assert_eq!(titles, ["You", "Claude", "An agent", "Another program", "The game"]);
    assert_eq!(Author::game().kind, Who::Game);
}

#[test]
fn whoever_chose_nothing_reviews_afterwards() {
    let none: Agents = toml::from_str("").unwrap();
    assert_eq!(none, Agents::default());
    assert_eq!((none.review, none.ask_before_large_delete, none.large_delete), (Review::After, true, 20));
    let off: Agents = toml::from_str("review = \"off\"\n").unwrap();
    assert_eq!((off.review, off.ask_before_large_delete), (Review::Off, true));
    assert_eq!(json!(Review::ALL), json!(["after", "ask", "off"]));
    assert!(toml::from_str::<Agents>("review = \"maybe\"\n").is_err());
}

#[test]
fn a_large_deletion_waits_in_all_three_ways() {
    let way = |review| Agents { review, ..Agents::default() };
    let plain = Review::ALL.map(|r| way(r).fate(20, 0));
    assert_eq!(plain, [Fate::Open, Fate::Waiting, Fate::None]);
    for r in Review::ALL {
        assert_eq!((way(r).fate(21, 0), way(r).fate(0, 1)), (Fate::Waiting, Fate::Waiting));
    }
    let bold = Agents { ask_before_large_delete: false, ..way(Review::Off) };
    assert_eq!(bold.fate(400, 3), Fate::None);
    assert_eq!(json!([Fate::Open, Fate::Waiting, Fate::None]), json!(["open", "waiting", "none"]));
}
