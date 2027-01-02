use super::{
    rigs::{Slide, dog, file, person},
    *,
};
use crate::import::run;
use skald_core::files::Workspace;
use std::path::PathBuf;

const SNARL: Slide = Slide { bone: "lip_l", by: Vec3::new(0.0, 0.05, 0.0) };
const BOT: &str = r#"-- scene: start
-- time: 6
local dog = world:find("dog")
local low, wide, played = 99, 0, false
return function()
    if time.now > 0.5 and not played then
        played = true
        dog:play("snarl")
    end
    if not played then return {} end
    low = math.min(low, vector.magnitude(dog:bone("lip_l") - dog:bone("head")))
    wide = math.max(wide, vector.magnitude(dog:bone("lip_l") - dog:bone("lip_r")))
    if time.now > 2.5 then
        local good = math.abs(low - LOW) < 0.002 and math.abs(wide - WIDE) < 0.002
        if good then pass("the lip slides") end
        fail(string.format("%.4f instead of LOW and %.4f instead of WIDE", low, wide))
    end
    return {}
end
"#;

fn say(i: &Import) -> String {
    i.notes.iter().cloned().collect::<Vec<_>>().join("\n")
}
#[test]
fn helper_bones_near_the_ground_leave_a_dog_a_dog() {
    let roles = |helpers: bool| {
        let i = load(&file(&dog(helpers), None), &opts()).unwrap();
        let b = i.beast.as_ref().unwrap_or_else(|| panic!("not seen as an animal: {}", say(&i)));
        assert!(!i.human && b.legs() == 4 && b.kind == "dog" && b.turn == 180.0, "{b:?}");
        b.roles()
    };
    assert_eq!(roles(true), roles(false));
    assert!(roles(true).starts_with("4 legs (upperarm_l … fingers_l, "), "{}", roles(true));
    let mut plain = dog(true);
    plain.iter_mut().enumerate().for_each(|(k, b)| b.0 = format!("bone{k}"));
    assert_eq!(load(&file(&plain, None), &opts()).unwrap().beast.map(|b| b.legs()), Some(4));
}
#[test]
fn a_human_with_helper_bones_stays_human() {
    for coat in [false, true] {
        let i = load(&file(&person(coat), None), &opts()).unwrap();
        assert!(i.human && i.beast.is_none(), "{}", say(&i));
        let told = say(&i);
        assert!(told.contains("arms upperarm_l … hand_l, upperarm_r … hand_r, legs thigh_l … foot_l"), "{told}");
        assert!(told.contains("--beast"), "{told}");
    }
}
#[test]
fn one_can_say_what_it_is() {
    let (animal, human) = (Opts { beast: true, ..opts() }, Opts { human: true, ..opts() });
    let i = load(&file(&dog(true), None), &human).unwrap();
    assert!(i.human && i.beast.is_none());
    let i = load(&file(&person(false), None), &animal).unwrap();
    assert!(!i.human && i.beast.is_some());
    let e = load(&file(&dog(true)[..3].to_vec(), None), &animal).map(drop).unwrap_err().to_string();
    assert!(e.contains("--beast") && e.contains("no legs found"), "{e}");
    let mut plain = dog(true);
    plain.iter_mut().enumerate().for_each(|(k, b)| b.0 = format!("bone{k}"));
    let e = load(&file(&plain, None), &human).map(drop).unwrap_err().to_string();
    assert!(e.contains("--human") && e.contains("--bones"), "{e}");
}
fn yard(name: &str) -> (PathBuf, Workspace, String) {
    let at = std::env::temp_dir().join(format!("skald-import-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&at).ok();
    std::fs::create_dir_all(&at).unwrap();
    let home = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    crate::new::create(home, &at, "probe", "empty").unwrap();
    let (root, game) = Workspace::of(home, &at.join("probe"));
    (at, root, game)
}
#[test]
fn a_lip_slides_in_the_game_as_it_does_in_the_file() {
    for (k, scale) in [None, Some(2.0)].into_iter().enumerate() {
        let (at, root, game) = yard(&format!("lip-{k}"));
        let dir = root.game(&game);
        std::fs::write(at.join("dog.glb"), file(&dog(true), Some(SNARL))).unwrap();
        run(&root, &game, &Opts { file: at.join("dog.glb"), scale, ..opts() }).unwrap();
        let text = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
        assert!(text("characters/dog.toml").contains("[beast]"));
        assert!(text("anims/dog.toml").contains("motion = \"dog/snarl\""), "{}", text("anims/dog.toml"));
        let scene = text("scenes/start.toml") + "\n[[object]]\nname = \"dog\"\ncharacter = \"dog\"\npos = [3, 0, 0]\n";
        std::fs::write(dir.join("scenes/start.toml"), scene).unwrap();
        let by = scale.unwrap_or(1.0);
        let long = |v: Vec3| format!("{:.4}", v.length() * by);
        let (low, wide) = (long(Vec3::new(0.04, -0.02, 0.15)), long(Vec3::new(0.08, 0.05, 0.0)));
        let bot = BOT.replace("LOW", &low).replace("WIDE", &wide);
        std::fs::write(dir.join("bots/lip.luau"), bot).unwrap();
        let only = crate::tools::TestOpts { bot: Some("lip"), jobs: Some(1), ..Default::default() };
        let bots = crate::tools::test(&root, &game, only, |_| {}).unwrap();
        assert!(bots.len() == 1 && bots[0].ok, "{}", bots[0].line());
        std::fs::remove_dir_all(at).ok();
    }
}
