pub struct Kind {
    pub name: &'static str,
    starts: &'static [&'static str],
    pub editor: bool,
}
const fn game(name: &'static str, starts: &'static [&'static str]) -> Kind {
    Kind { name, starts, editor: false }
}
pub const KINDS: [Kind; 18] = [
    game("light: rays cleared", &["flat_light_clear"]),
    game("light: rays to the walls", &["flat_light_cast"]),
    game("light: solid ground", &["flat_light_solid"]),
    game("light: lamps", &["flat_light_lamp"]),
    game("sprites", &["flat_paint"]),
    game("background", &["flat_paint_back"]),
    game("glow: collect", &["flat_glow_collect"]),
    game("glow: cascade", &["flat_glow_cascade"]),
    game("glow: pack and shrink", &["flat_glow_pack", "flat_glow_shrink"]),
    game("glow: add", &["flat_glow_add"]),
    game("mist and leaves", &["flat_air"]),
    game("sparks", &["flat_spark"]),
    game("water", &["flat_pool"]),
    game("bloom", &["flat_post_down", "flat_post_up"]),
    game("finish", &["flat_post_finish"]),
    game("texts and signs", &["ui_"]),
    game("to the screen", &["post_"]),
    Kind { name: "panels of the editor", starts: &["editor_"], editor: true },
];
pub fn kind_of(file: &str) -> Option<usize> {
    let fits = |k: &Kind| k.starts.iter().filter(|s| file.starts_with(**s)).map(|s| s.len()).max();
    let all = KINDS.iter().enumerate().filter_map(|(i, k)| Some((fits(k)?, i)));
    all.max().map(|(_, i)| i)
}

#[test]
fn a_shader_belongs_to_the_step_that_says_the_most_of_its_name() {
    let of = |n: &str| kind_of(n).map(|k| KINDS[k].name);
    assert_eq!(of("flat_paint_back_fs_12.spv"), Some("background"));
    assert_eq!((of("flat_paint_emit_fs_1.spv"), of("ui_vs_1.spv")), (Some("sprites"), Some("texts and signs")));
    assert_eq!(of("raster_vs_1.spv"), None);
}
