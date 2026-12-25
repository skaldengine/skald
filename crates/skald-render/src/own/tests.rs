use super::*;
use skald_gpu::Own;

const FROST: &str = "#define SHARP 4\n/// Ice\nstruct Values {\n    float3 rim = float3(.3, .7, 1); // glow of the edge\n    \
                     float melt; /* { */\n    bool wet = true;\n    Image cracks;\n};\n\
                     void surface(inout Surface s, Point p, Values v) { s.glow = v.rim * edge(p, SHARP); }\n\
                     float3 move(Point p, Values v) { return 0; }\n";

fn file(name: &str, text: &str) -> (ShaderFile, String) {
    let label = format!("shaders/{name}.slang");
    (ShaderFile { name: name.into(), path: name.into(), label, text: None, on: On::Both }, text.into())
}
fn own(all: Vec<(ShaderFile, String)>) -> Own {
    Shelf::read(all).own().unwrap()
}

#[test]
fn values_and_functions_are_found() {
    let s = Shelf::read(vec![file("frost", FROST)]);
    let (nr, f) = s.get("frost").unwrap();
    assert_eq!((nr, f.does.surface, f.does.moves, f.does.holes), (1, true, true, false));
    let names: Vec<_> = f.values.iter().map(|v| (v.name.as_str(), v.kind, v.default[0])).collect();
    let want = [("rim", Kind::Float(3), 0.3), ("melt", Kind::Float(1), 0.0), ("wet", Kind::Bool, 1.0)];
    assert_eq!(names[..3], want);
    assert_eq!(names[3].1, Kind::Image);
    assert_eq!(f.values[0].note, "glow of the edge");
    assert!(s.get("ice").unwrap_err().to_string().contains("shaders/ice.slang"));
}
#[test]
fn a_shader_for_particles_leaves_the_numbers_of_materials_alone() {
    let flash = "float4 particle(Particle p, Values v) { return 0; }";
    let s = Shelf::read(vec![file("flash", flash), file("wool", FROST), file("bark", FROST)]);
    let nr = |n: &str| s.get(n).unwrap().0;
    assert_eq!((nr("bark"), nr("wool"), nr("flash")), (1, 2, 3));
}
#[test]
fn a_game_without_3d_shaders_changes_nothing() {
    let o = own(vec![file("portal", "void effect(inout Look l) {}")]);
    assert!(o.made.is_empty() && o.twins.is_empty());
    assert_eq!(o.files.len(), 1);
}
#[test]
fn a_wrong_function_or_value_is_named_with_its_line() {
    let bad = |t: &str| format!("{:#}", Shelf::read(vec![file("x", t)]).sound().unwrap_err());
    assert!(bad("\nvoid surface(inout Surface s) {}").contains("line 2"));
    assert!(bad("struct Values {\n double a;\n};").contains("line 2"));
    assert!(bad("struct Values {\n float a = b;\n};").contains("plain numbers"));
    assert!(bad("void surface(Surface s, Point p, Values v) {}").contains("inout"));
    assert!(bad("struct Values {}\nbool hole(Point p, Values v) { return true; }").contains("empty"));
    let s = Shelf::read(vec![file("puls", "void surfaces(inout Surface s, Point p, Values v) {}")]);
    assert!(s.get("puls").unwrap_err().to_string().contains("spelling"));
}
#[test]
fn includes_keep_the_lines_of_their_files() {
    let user = "#include \"tools.slang\"\n#include \"noise.slang\"\nbool hole(Point p, Values v) { return tool(p); }\n";
    let o = own(vec![file("net", user), file("tools", "#pragma once\nbool tool(Point p) { return p.uv.x > .5; }\n")]);
    let t = &o.made["own_game.slang"];
    assert!(t.contains("#include \"noise.slang\"\n"));
    assert!(!t.contains("#include \"tools.slang\""));
    assert!(t.contains("#line 1 \"shaders/tools.slang\"\n\nbool tool"));
    assert!(t.contains("#line 2 \"shaders/net.slang\"\n\nbool hole"));
    assert!(t.contains("case 1: return own::s_net::hole"));
    assert!(o.twins.contains_key("geometry.slang:fs_cut") && !o.twins.contains_key("geometry.slang:cull_nodes"));
}
#[test]
fn values_from_a_file_have_to_fit() {
    let s = Shelf::read(vec![file("frost", FROST)]);
    let f = &s.shaders[0];
    let shade = |t: &str| -> Shade { serde_json::from_str(t).unwrap() };
    f.check(&shade(r#"{"rim": [1, 0, 0], "melt": 2, "wet": false, "cracks": "ice"}"#)).unwrap();
    assert!(f.check(&shade(r#"{"rim": [1, 0]}"#)).unwrap_err().to_string().contains("3 numbers"));
    assert!(f.check(&shade(r#"{"rime": 1}"#)).unwrap_err().to_string().contains("rim, melt"));
    assert_eq!(f.sets(&shade(r#"{"cracks": "ice"}"#)).count(), 1);
}
#[test]
fn a_picture_of_a_step_is_no_texture_set_of_a_material() {
    let user = "struct Values {\n    Image cracks;\n    Picture soft;\n};\n\
                void surface(inout Surface s, Point p, Values v) { s.glow = v.soft.at(p.uv).rgb; }\n";
    let s = Shelf::read(vec![file("pane", user)]);
    let m = r#"{"a": {"set": "slate"}, "shader": "pane", "values": {"cracks": "ice", "soft": "blurred"}}"#;
    let m: crate::res::MaterialDesc = serde_json::from_str(m).unwrap();
    assert!(m.has_names());
    assert_eq!(m.every_set(&s).collect::<Vec<_>>(), ["slate", "ice"]);
}
#[test]
fn particles_and_ribbons_need_no_step_for_materials() {
    let user = "float4 particle(Particle p, Values v) { return p.color; }\nfloat4 ribbon(int a) { return a; }\n";
    let s = Shelf::read(vec![file("ember", user)]);
    let o = s.own().unwrap();
    assert_eq!(o.twins.keys().collect::<Vec<_>>(), ["effects.slang:fx_fs", "effects.slang:fx_vs"]);
    assert!(o.made["own_game.slang"].contains("case 1: return own::s_ember::particle"));
    assert!(o.made["own_check.slang"].contains("own_seen"));
    s.fits(Hook::Particle, "ember", &Shade::new()).unwrap();
    assert!(s.fits(Hook::Ribbon, "ember", &Shade::new()).unwrap_err().to_string().contains("float4 ribbon"));
    assert!(s.fits(Hook::Ribbon, "", &Shade::new()).is_ok());
}
#[test]
fn a_veil_takes_a_surface_but_no_hole() {
    let s = Shelf::read(vec![
        file("shield", "void surface(inout Surface s, Point p, Values v) { s.opacity = 1; }\n"),
        file("net", "bool hole(Point p, Values v) { return true; }\n"),
    ]);
    let mat = |t: &str| vec![("m".to_string(), serde_json::from_str::<crate::res::MaterialDesc>(t).unwrap())];
    s.check(&mat(r#"{"veil": {}, "shader": "shield"}"#)).unwrap();
    assert!(s.check(&mat(r#"{"veil": {}, "shader": "net"}"#)).unwrap_err().to_string().contains("s.opacity"));
    assert!(s.check(&mat(r#"{"glass": {}, "shader": "shield"}"#)).unwrap_err().to_string().contains("glass"));
}
#[test]
fn the_ground_takes_a_surface_and_says_why_nothing_else() {
    let s = Shelf::read(vec![
        file("moss", "void surface(inout Surface s, Point p, Values v) { s.color.g = 1; }\n"),
        file("wave", "float3 move(Point p, Values v) { return 0; }\n"),
    ]);
    let mat = |t: &str, ground: bool| {
        let d = serde_json::from_str::<crate::res::MaterialDesc>(t).unwrap();
        vec![("m".to_string(), crate::res::MaterialDesc { ground, ..d })]
    };
    s.check(&mat(r#"{"shader": "moss"}"#, true)).unwrap();
    s.check(&mat(r#"{"special": "terrain", "shader": "moss"}"#, false)).unwrap();
    let why = |t: &str, ground: bool| s.check(&mat(t, ground)).unwrap_err().to_string();
    assert!(why(r#"{"shader": "wave", "reach": 0.1}"#, true).contains("feet and wheels"));
    assert!(why(r#"{"special": "skin", "shader": "moss"}"#, false).contains("skin"));
    assert!(why(r#"{"special": "paint", "shader": "moss"}"#, false).contains("clear coat"));
    assert!(s.own().unwrap().made["own_land.slang"].contains("resolve_land_own"));
}
#[test]
fn a_decal_has_a_function_of_its_own() {
    let s = Shelf::read(vec![
        file("rune", "void decal(inout Surface s, Point p, Values v) { s.glow = p.age; }\n"),
        file("moss", "void surface(inout Surface s, Point p, Values v) { s.color.g = 1; }\n"),
        file("flat", "void decal(float2 at) {}\n"),
    ]);
    assert_eq!(s.shaders.len(), 2);
    let mat = |t: &str| vec![("m".to_string(), serde_json::from_str::<crate::res::MaterialDesc>(t).unwrap())];
    s.check(&mat(r#"{"decal": {}, "shader": "rune"}"#)).unwrap();
    let why = |t: &str| s.check(&mat(t)).unwrap_err().to_string();
    assert!(why(r#"{"decal": {}, "shader": "moss"}"#).contains("void decal"));
    assert!(why(r#"{"shader": "rune"}"#).contains("void surface"));
    let o = s.own().unwrap();
    assert!(o.made["own_game.slang"].contains("own::s_rune::decal(s, p"));
    assert!(o.made["own_stuck.slang"].starts_with("#define OWN_DECALS\n#include \"geometry.slang\""));
    assert!(o.made["own_land.slang"].contains("#define OWN_DECALS"));
    // Ohne so eine Funktion weiß niemand etwas davon
    let o = own(vec![file("moss", "void surface(inout Surface s, Point p, Values v) {}\n")]);
    assert!(!o.made.contains_key("own_stuck.slang") && !o.made["own_land.slang"].contains("OWN_DECALS"));
}
#[test]
fn water_costs_the_rest_of_the_picture_nothing() {
    let s = Shelf::read(vec![
        file("lava", "void water(inout Water w, Point p, Values v) { w.glow = 1; }\n"),
        file("flat", "void water(inout float4 c, float2 at) {}\n"),
    ]);
    assert_eq!(s.shaders.len(), 1);
    let o = s.own().unwrap();
    assert_eq!(o.twins.keys().collect::<Vec<_>>(), ["water.slang:shade_water"]);
    let text = &o.made["own_water.slang"];
    assert!(text.starts_with("#define OWN_WATER\n") && !text.contains("#define OWN\n"));
    assert!(o.made["own_game.slang"].contains("case 1: own::s_lava::water(w, p"));
    assert!(o.made["own_check.slang"].contains("own_water_of"));
    s.fits(Hook::Water, "lava", &Shade::new()).unwrap();
    // Wer nur Materialien hat, sieht sie im Spiegel des Wassers, mehr nicht
    let o = own(vec![file("moss", "void surface(inout Surface s, Point p, Values v) {}\n")]);
    assert!(o.made["own_water.slang"].starts_with("#define OWN\n") && !o.made["own_game.slang"].contains("own_pool"));
    let e = Shelf::read(vec![file("sea", "void water(Water w, Point p, Values v) {}\n")]).sound().unwrap_err();
    assert!(format!("{e:#}").contains("the water stays as it was"));
}
#[test]
fn a_step_with_memory_finds_its_grid_by_name() {
    let s = Shelf::read(vec![
        file("ripple", "float4 cell(Cell c, Values v) { return c.old; }\n"),
        file("pond", "struct Values {\n    Grid ripples;\n};\nvoid surface(inout Surface s, Point p, Values v) {}\n"),
    ]);
    let o = s.own().unwrap();
    assert!(o.made["own_cells.slang"].contains("cell_step(id.x)"));
    let game = &o.made["own_game.slang"];
    assert!(game.contains("case 2: return own::s_ripple::cell") && game.contains("v.ripples.data = f->grids"));
    s.fits(Hook::Cell, "ripple", &Shade::new()).unwrap();
    let given: Shade = serde_json::from_str(r#"{"ripples": "ripples"}"#).unwrap();
    assert!(s.shaders[0].check(&given).unwrap_err().to_string().contains("[[compute]]"));
    assert!(s.shaders[0].every(&Shade::new()).is_empty());
    let step = |t: &str| ComputeDesc::check_all(&[serde_json::from_str(t).unwrap()]);
    step(r#"{"name": "a", "shader": "ripple", "size": [64, 64, 16]}"#).unwrap();
    assert!(step(r#"{"name": "a b", "shader": "ripple"}"#).is_err());
    assert!(step(r#"{"name": "a", "shader": "ripple", "size": [4096, 4096]}"#).is_err());
}
#[test]
fn a_step_can_draw_what_it_moves() {
    let move_it = "float4 cell(Cell c, Values v) { return c.old; }\n";
    let s = Shelf::read(vec![
        file("flock", &format!("{move_it}void speck(inout Speck s, Values v) {{ s.pos = s.row().xyz; }}\n")),
        file("ripple", move_it),
    ]);
    let o = s.own().unwrap();
    let text = &o.made["own_specks.slang"];
    assert!(text.contains("speck_corner(n)") && !text.contains("OWN_SPECK_LOOK"));
    assert!(o.made["own_game.slang"].contains("case 1: own::s_flock::speck(p"));
    assert!(o.made["own_check.slang"].contains("own_speck_of"));
    let step = |t: &str| -> ComputeDesc { serde_json::from_str(t).unwrap() };
    let good = step(r#"{"name": "a", "shader": "flock", "size": [500, 2], "specks": 500}"#);
    ComputeDesc::check_all(std::slice::from_ref(&good)).unwrap();
    good.fits(&s).unwrap();
    let more = step(r#"{"name": "a", "shader": "flock", "size": [500, 2], "specks": 501}"#);
    assert!(ComputeDesc::check_all(&[more]).unwrap_err().to_string().contains("[501, 2]"));
    let none = step(r#"{"name": "a", "shader": "ripple", "size": [500, 2], "specks": 5}"#);
    assert!(none.fits(&s).unwrap_err().to_string().contains("void speck"));
    // Hat ein Shader auch `particle`, zeichnet die Funktion seine Teilchen
    let look = "float4 particle(Particle p, Values v) { return p.color; }\n";
    let o = own(vec![file("flock", &format!("{move_it}void speck(inout Speck s, Values v) {{}}\n{look}"))]);
    assert!(o.made["own_specks.slang"].starts_with("#define OWN_SPECK_LOOK\n"));
    let e = Shelf::read(vec![file("x", "void speck(Speck s, Values v) {}\n")]).sound().unwrap_err();
    assert!(e.to_string().contains("the speck stays as it was"));
}
#[test]
fn a_shader_over_the_picture_is_compiled_on_its_own() {
    let s = Shelf::read(vec![file("ink", "float3 screen(Pixel p, Values v) { return p.at(p.uv); }\n")]);
    let o = s.own().unwrap();
    assert!(o.twins.is_empty() && o.made.contains_key("own_screens.slang"));
    assert!(o.made["own_check.slang"].contains("own_screen_of") && !o.made["own_check.slang"].contains("own_cell_of"));
    s.fits(Hook::Screen, "ink", &Shade::new()).unwrap();
    let all = |t: &str| ScreenDesc::check_all(&serde_json::from_str::<Vec<ScreenDesc>>(t).unwrap());
    all(r#"[{"shader": "ink"}, {"shader": "ink", "name": "wound", "at": "before"}]"#).unwrap();
    all(r#"[{"shader": "ink", "at": "solid"}]"#).unwrap();
    // Was dort zu sehen ist, fragt die Funktion selbst, und die Prüfung belegt alles, was sie dafür braucht
    assert!(o.made["own_check.slang"].contains("q.things = nullptr"));
    assert!(all(r#"[{"shader": "ink"}, {"shader": "ink"}]"#).is_err());
}
#[test]
fn a_game_can_light_its_scenes_itself() {
    let s = Shelf::read(vec![
        file("drawn", "float3 light(Lit l, Values v) { return l.color * l.around; }\n"),
        file("lamp", "float3 light(float2 at) { return 1; }\n"),
    ]);
    assert_eq!(s.shaders.len(), 1);
    let o = s.own().unwrap();
    // Eine zweite Fassung daneben: Ohne so eine Zeile in der Szene läuft die der Engine
    assert!(o.twins.is_empty());
    assert!(o.made["own_composite.slang"].starts_with("#define OWN_LIGHT\n#include \"composite.slang\""));
    assert!(o.made["own_game.slang"].contains("case 1: return own::s_drawn::light(p"));
    assert!(o.made["own_check.slang"].contains("own_light_of"));
    let d: Vec<ScreenDesc> = serde_json::from_str(r#"[{"shader": "drawn", "at": "light"}]"#).unwrap();
    ScreenDesc::check_all(&d).unwrap();
    s.fits(d[0].hook(), "drawn", &Shade::new()).unwrap();
    let e = s.fits(ScreenAt::After.hook(), "drawn", &Shade::new()).unwrap_err();
    assert!(e.to_string().contains("float3 screen"));
}
#[test]
fn one_file_can_hold_several_variants() {
    let user = "#pragma variant mossy MOSS\n#pragma variant ruined HOLES STEPS=4\nstruct Values {\n    float a = 1;\n\
                #if MOSS\n    float moss = .5;\n#endif\n};\nvoid surface(inout Surface s, Point p, Values v) {}\n\
                #ifdef HOLES\nbool hole(Point p, Values v) { return p.uv.x * STEPS > 1; }\n#endif\n";
    let s = Shelf::read(vec![file("brick", user), file("net", "bool hole(Point p, Values v) { return true; }\n")]);
    s.sound().unwrap();
    let names: Vec<_> = s.shaders.iter().map(|s| (s.name.as_str(), s.values.len(), s.does.holes)).collect();
    assert_eq!(names, [("brick", 1, false), ("brick:mossy", 2, false), ("brick:ruined", 1, true), ("net", 0, true)]);
    let o = s.own().unwrap();
    let game = &o.made["own_game.slang"];
    assert!(!game.contains("#pragma variant") && game.contains("#define STEPS 4\n") && game.contains("#undef STEPS\n"));
    assert!(game.contains("case 2: own::v5_brick_mossy::surface(s, p"));
    assert!(game.contains("case 3: return own::v5_brick_ruined::hole"));
    // Jede ist ein Shader wie jeder andere, mit ihren eigenen Werten
    let mat = |t: &str| vec![("m".to_string(), serde_json::from_str::<crate::res::MaterialDesc>(t).unwrap())];
    s.check(&mat(r#"{"shader": "brick:mossy", "values": {"moss": 1}}"#)).unwrap();
    assert!(s.check(&mat(r#"{"shader": "brick", "values": {"moss": 1}}"#)).is_err());
    let why = s.get("brick:wet").unwrap_err().to_string();
    assert!(why.contains("brick:mossy, brick:ruined") && why.contains("shaders/brick.slang"), "{why}");
    // Ist die Datei kaputt, sind es alle
    let bad = Shelf::read(vec![file("brick", &user.replace("float a = 1", "double a"))]);
    assert!(bad.is_broken("brick") && bad.is_broken("brick:mossy") && !bad.is_broken("net"));
    assert!(bad.sound().unwrap_err().to_string().contains("line 4"));
}
#[test]
fn a_broken_shader_steps_aside_until_it_is_right() {
    let broken = "struct Values {\n double a;\n};\nvoid surface(inout Surface s, Point p, Values v) {}\n";
    let all = |pulse: &str| Shelf::read(vec![file("frost", FROST), file("pulse", pulse)]);
    let bad = all(broken);
    assert!(bad.find("frost").is_some() && bad.find("pulse").is_none() && bad.is_broken("pulse"));
    let why = bad.sound().unwrap_err().to_string();
    assert!(why.starts_with("shaders/pulse.slang: line 2"), "{why}");
    // Wer ihn nennt, hat nichts falsch gemacht und bekommt das Aussehen der Engine
    let mat = |t: &str| vec![("m".to_string(), serde_json::from_str::<crate::res::MaterialDesc>(t).unwrap())];
    let stock = bad.fit_all(&mat(r#"{"shader": "pulse", "values": {"a": 1}}"#)).unwrap();
    assert!(stock[0].is_none());
    bad.fits(Hook::Water, "pulse", &Shade::new()).unwrap();
    assert!(bad.own().unwrap().made["own_game.slang"].contains("s_frost"));
    // Was nie lief, hält andere nicht auf. Was lief, bleibt, bis es wieder stimmt
    let good = all("void surface(inout Surface s, Point p, Values v) {}\n");
    assert!(bad.newly(&bad).is_ok() && good.newly(&bad).is_ok() && bad.newly(&good).is_err());
    assert!(good != bad && good.sound().is_ok() && good.find("pulse").is_some());
}
#[test]
fn rays_know_about_moved_points_only_where_a_shader_moves_them() {
    let moss = || file("moss", "void surface(inout Surface s, Point p, Values v) {}\n");
    let still = own(vec![moss()]);
    assert!(!still.made["own_rt.slang"].contains("OWN_MOVES"));
    let o = own(vec![moss(), file("wave", "float3 move(Point p, Values v) { return 0; }\n")]);
    assert!(o.made["own_rt.slang"].contains("#define OWN_MOVES\n"));
}
