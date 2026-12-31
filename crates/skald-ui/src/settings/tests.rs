use super::*;
use crate::input::Device::{Keys, Pad};
use skald_render::Quality;

#[test]
fn presets_mean_what_the_renderer_means() {
    let mut s = Settings::builtin();
    for p in PRESETS {
        s.set("graphics.preset", p.into()).unwrap();
        assert_eq!(s.quality(), Quality::preset(p).unwrap(), "{p}");
        assert_eq!(s.get("graphics.preset"), p.into());
    }
    assert!(s.set("graphics.preset", "extreme".into()).unwrap_err().contains("low, medium"));
}
#[test]
fn single_values_make_a_custom_preset() {
    let mut s = Settings::builtin();
    s.set("graphics.preset", "low".into()).unwrap();
    s.set("graphics.water", "ultra".into()).unwrap();
    assert_eq!(s.get("graphics.preset"), "custom".into());
    assert_eq!(s.quality().water, skald_render::Level::Ultra);
    s.set("graphics.water", "low".into()).unwrap();
    assert_eq!(s.get("graphics.preset"), "low".into());
    s.set("graphics.reflections", "off".into()).unwrap();
    assert_eq!(s.quality().reflections, skald_render::Rays::Off);
    s.reset("graphics");
    assert_eq!((s.get("graphics.preset"), s.saved.values.len()), ("low".into(), 0));
}
#[test]
fn a_game_says_what_its_qualities_mean() {
    let mut s = Settings::of_text("", "[presets.high]\n'graphics.indirect' = 'medium'").unwrap();
    assert_eq!(s.get("graphics.preset"), "high".into());
    assert_eq!(s.quality().indirect, Quality::preset("medium").unwrap().indirect);
    s.set("graphics.preset", "ultra".into()).unwrap();
    assert_eq!(s.quality(), Quality::preset("ultra").unwrap());
    let bad = |t: &str| format!("{:#}", Settings::of_text("", t).unwrap_err());
    assert!(bad("[presets.best]\n'graphics.indirect' = 'low'").contains("no quality 'best'"));
    assert!(bad("[presets.low]\n'picture.gamma' = 1").contains("[defaults]"));
}
#[test]
fn values_snap_and_mistakes_are_named() {
    let mut s = Settings::builtin();
    s.set("picture.gamma", 1.234f64.into()).unwrap();
    assert_eq!(s.get("picture.gamma"), 1.25f64.into());
    s.set("sound.master", 900.into()).unwrap();
    assert_eq!(s.get("sound.master"), 100.into());
    assert!(s.set("sound.master", "loud".into()).unwrap_err().contains("0 to 100"));
    assert!(s.set("sound.nothing", true.into()).unwrap_err().contains("sound.nothing"));
    assert!(s.set("display.vsync", true.into()).is_ok());
}
#[test]
fn pictures_without_a_player_stay_plain() {
    let mut s = Settings::builtin();
    assert_eq!(s.look(true), skald_render::Look::default());
    assert!(s.look(false).motion_blur > 0.0);
    s.set("picture.motion_blur", 60.into()).unwrap();
    assert_eq!(s.look(true).motion_blur, 0.6);
}
#[test]
fn what_somebody_names_counts_also_if_it_is_the_default() {
    let mut s = Settings::of_text("", "[defaults]\n'picture.motion_blur' = 50").unwrap();
    s.set("picture.motion_blur", 50.into()).unwrap();
    assert_eq!((s.look(true).motion_blur, s.look(false).motion_blur), (0.0, 0.5));
    s.insist("picture.motion_blur", 51.into()).unwrap();
    assert_eq!((s.look(true).motion_blur, s.chosen("picture.motion_blur")), (0.5, true));
    assert!(!s.text().unwrap().contains("motion_blur"), "a better default still reaches the player");
    s.reset("picture");
    assert_eq!((s.look(true).motion_blur, s.saved.is_empty()), (0.0, true));

    s.insist("graphics.shadows", "high".into()).unwrap();
    assert_eq!(s.get("graphics.preset"), "high".into());
    s.guess("low");
    assert_eq!((s.get("graphics.shadows"), s.get("graphics.preset")), ("high".into(), "custom".into()));
    assert!(s.text().unwrap().contains("shadows = \"high\""));
    s.set("graphics.preset", "medium".into()).unwrap();
    assert_eq!((s.get("graphics.preset"), s.saved.named.len()), ("medium".into(), 0));
    s.insist("graphics.preset", "medium".into()).unwrap();
    s.insist("graphics.preset", "custom".into()).unwrap();
    assert_eq!((s.get("graphics.preset"), s.saved.named.len()), ("medium".into(), 0));
}
#[test]
fn the_language_a_game_begins_with_can_be_chosen_again() {
    for first in ["de", "fr"] {
        let text = format!("languages = ['de', 'fr']\n[defaults]\n'game.language' = '{first}'");
        let mut s = Settings::of_text("", &text).unwrap();
        assert_eq!(s.language(), first);
        s.set("game.language", first.into()).unwrap();
        assert_eq!(s.language(), first);
    }
}
#[test]
fn file_round_trip() {
    let mut s = Settings::builtin();
    s.set("graphics.preset", "medium".into()).unwrap();
    s.set("graphics.water", "ultra".into()).unwrap();
    s.set("picture.gamma", 1.1f64.into()).unwrap();
    s.set("display.vsync", "off".into()).unwrap();
    s.bind("dodge", Keys, 0, "KeyC").unwrap();
    let mut b = Settings::builtin();
    assert_eq!(b.take(&s.text().unwrap()), Vec::<String>::new());
    assert_eq!(b.saved, s.saved);
}
#[test]
fn a_file_with_lines_nobody_knows_is_kept_as_it_was() {
    let d = std::env::temp_dir().join(format!("skald_settings_{}", std::process::id()));
    let (p, text) = (d.join("settings.toml"), "[graphics]\npreset = 'low'\n[sound]\nfrom_a_newer_version = 3\n");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(&p, text).unwrap();
    let mut s = Settings::builtin();
    assert_eq!(s.read(&p).len(), 2);
    s.write(&p).unwrap();
    assert!(s.read(&p).is_empty());
    assert_eq!(std::fs::read_to_string(d.join("settings.kept")).unwrap(), text);
    std::fs::remove_dir_all(&d).unwrap();
}
#[test]
fn the_first_start_is_over_once_and_for_all() {
    let mut d = Desk::default();
    d.settings = Settings::builtin();
    assert!(!d.fresh());
    d.player = true;
    assert!(d.fresh());
    d.settings.saved.welcomed = true;
    let mut b = Settings::builtin();
    assert_eq!(b.take(&d.settings.text().unwrap()), Vec::<String>::new());
    b.reset("");
    d.settings = b;
    assert!(!d.fresh());
}
#[test]
fn a_broken_file_never_stops_the_start() {
    let mut s = Settings::builtin();
    let bad = s.take(
        "[graphics]\npreset = 'low'\nwater = 'soup'\nfog = [1]\n[sound]\nmaster = 40\nold = 3\n\
         [keys]\ndodge = ['KeyÖ']\nfly = ['KeyF']\nheal = ['KeyX']\n",
    );
    assert_eq!((bad.len(), s.get("sound.master"), s.get("graphics.preset")), (5, 40.into(), "low".into()), "{bad:?}");
    assert_eq!(s.bound(s.actions.get("heal").unwrap(), Keys), ["KeyX"]);
    let bad = s.take("[graphics]\npreset = \"low\"\n[sound]\nmaster = 30\nmusic = \"");
    assert_eq!((bad.len(), s.get("sound.master"), s.get("graphics.preset")), (1, 30.into(), "low".into()));
    assert_eq!(s.take("\0\u{1}garbage").len(), 1);
    assert!(s.saved.is_empty());
}
#[test]
fn rebinding() {
    let mut s = Settings::builtin();
    s.bind("dodge", Keys, 0, "KeyF").unwrap();
    assert_eq!(s.clashes("dodge", Keys, "KeyF"), [Clash { action: "block".into(), slot: 0 }]);
    let dodge = s.actions.get("dodge").unwrap().clone();
    assert_eq!(s.bound(&dodge, Keys), ["KeyF", "MouseBack"]);
    s.bind("dodge", Keys, 0, "MouseBack").unwrap();
    assert_eq!(s.bound(&dodge, Keys), ["MouseBack"]);
    s.unbind("dodge", Keys, 0).unwrap();
    assert!(s.bound(&dodge, Keys).is_empty());
    s.reset_binds("dodge", Keys);
    assert!(s.saved.binds.is_empty());
    assert!(s.clashes("jump", Pad, "South").is_empty() && s.clashes("dodge", Keys, "Space").is_empty());
    assert!(s.bind("menu_ok", Keys, 0, "KeyF").is_err() && s.bind("dodge", Pad, 0, "KeyF").is_err());
}
#[test]
fn groups_that_never_meet_share_keys() {
    let game = |alone: &str| {
        let mut s = Settings::builtin();
        let text = format!(
            "[[group]]\nname = 'car'\n{alone}\n[[action]]\nname = 'horn'\ngroup = 'car'\nkeys = ['KeyG']\n\
             [[action]]\nname = 'gear'\ngroup = 'car'\nkeys = ['KeyP']"
        );
        s.actions = Actions::with(&text).unwrap().into();
        s.clashes("dodge", Keys, "KeyG").len() + 10 * s.clashes("gear", Keys, "KeyG").len()
    };
    assert_eq!((game("alone = true"), game("")), (10, 11));
}
#[test]
fn a_game_has_its_own_options() {
    let mut s = Settings::builtin();
    let mut c = Catalog::builtin();
    c.add(
        "languages = ['de']\nhide = ['picture.hdr']\nuse = ['access.aim_assist']\n[defaults]\n'sound.music' = 60\n\
         [[group]]\nname = 'game'\nlabel = 'Klamm'\n[[option]]\nkey = 'game.blood'\nlabel = 'Blood'\ndefault = true",
    )
    .unwrap();
    assert!(c.hidden.contains(&"picture.hdr".into()) && !c.hidden.contains(&"access.aim_assist".into()));
    s.catalog = c.clone().into();
    assert_eq!((s.get("sound.music"), s.get("game.blood"), s.language()), (60.into(), true.into(), "de"));
    for bad in ["hide = ['x.y']", "[[option]]\nkey = 'nogroup.x'", "[[option]]\nkey = 'game.x'\ncolour = 1"] {
        assert!(c.clone().add(bad).is_err(), "{bad}");
    }
}
#[test]
fn every_option_is_explained_in_both_languages() {
    for o in &Catalog::builtin().list {
        assert!(!o.label.get("de").is_empty() && !o.help.get("de").is_empty(), "{}", o.key);
        assert!(o.default != Val::Text(String::new()), "{}", o.key);
    }
}
#[test]
fn sticks_have_a_round_dead_middle() {
    let z = Settings::builtin().sticks()[0];
    let p = |x, y| z.apply(glam::Vec2::new(x, y));
    assert_eq!((p(0.1, 0.1), p(1.0, 0.0).x), (glam::Vec2::ZERO, 1.0));
    assert!((p(0.56, 0.0).x - 0.5).abs() < 1e-5);
}
#[test]
fn a_quality_to_begin_with_can_be_taken_back() {
    let mut s = Settings::builtin();
    s.set("graphics.shadows", "low".into()).unwrap();
    s.begin_with("ultra");
    assert_eq!((s.get("graphics.preset"), s.get("graphics.shadows")), ("ultra".into(), "high".into()));
    s.begin_with("");
    assert!(s.saved.is_empty() && s.base() == "high" && !s.chosen("graphics.preset"));
}
#[test]
fn a_guessed_quality_counts_until_somebody_chooses_and_is_never_written() {
    let mut s = Settings::builtin();
    s.set("graphics.shadows", "low".into()).unwrap();
    s.guess("medium");
    assert!(s.base() == "medium" && s.is_open() && !s.chosen("graphics.preset"));
    let t = s.text().unwrap();
    assert!(!t.contains("preset") && !t.contains("guess") && t.contains("shadows"), "{t}");
    s.set("graphics.preset", "medium".into()).unwrap();
    assert!(s.chosen("graphics.preset") && s.text().unwrap().contains("preset = \"medium\""));
}
#[test]
fn a_game_can_settle_the_quality_itself() {
    let of = |t: &str| Settings::of_text("", t).unwrap();
    assert!(of("[defaults]\n\"graphics.preset\" = \"high\"").catalog.settled);
    assert!(!of("[defaults]\n\"picture.motion_blur\" = 30").catalog.settled);
}
