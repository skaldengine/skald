//! `[spring.<name>]` für die Knochen, die eine Figur mitbringt und die lose hängen: Haare, Bänder, Taschen, Rock.
//! Erkannt werden sie am Namen, bei VRM steht es in der Datei.
use skald_asset::Bone;
use std::{collections::BTreeMap, fmt::Write};

/// Eine Art loser Dinge: Name des Eintrags, Wörter, Zeilen für die Datei
struct Sort {
    name: &'static str,
    words: &'static [&'static str],
    keys: &'static str,
}
/// Was zuerst passt, gilt: „ponytail“ ist kein Schwanz und „earring“ kein Ohr
const SORTS: [Sort; 6] = [
    Sort {
        name: "hair",
        words: &["hair", "pony", "braid", "bang", "fringe", "strand", "ahoge", "beard"],
        keys: "stiff = 0.5\ndamping = 0.35",
    },
    Sort {
        name: "straps",
        words: &["ribbon", "strap", "tassel", "rope", "scarf", "tie", "necklace", "earring", "feather"],
        keys: "stiff = 0.2\ndamping = 0.3\nair = 0.8",
    },
    Sort {
        name: "pouches",
        words: &["pouch", "bag", "bottle", "flask", "lantern", "holster", "scabbard", "quiver"],
        keys: "stiff = 0.5\ndamping = 0.55\nair = 0\nlimit = 30",
    },
    Sort {
        name: "skirt",
        words: &["skirt", "coat", "cloak", "cape", "robe", "tabard", "apron", "dress"],
        keys: "stiff = 0.45\ndamping = 0.5\nthick = 0.03\nlimit = 60",
    },
    Sort { name: "tail", words: &["tail"], keys: "stiff = 0.6\ngravity = 0.5" },
    Sort { name: "ears", words: &["ear", "ears"], keys: "stiff = 0.8\ndamping = 0.5\nlimit = 40" },
];
/// Knochen, von denen die Datei sagt, dass sie federn: Härte und Bremsung, beide 0..1
pub type Soft = BTreeMap<usize, [f32; 2]>;

/// Kurze Wörter nur als ganzes Stück des Namens: „tie“ steckt auch in „hood_tied_up“, „ear“ in „gear“
fn sort(name: &str) -> Option<usize> {
    let parts = || name.split('_').map(|p| p.trim_end_matches(|c: char| c.is_ascii_digit()));
    let says = |w: &&str| parts().any(|p| if w.len() < 4 { p == *w } else { p.contains(*w) });
    SORTS.iter().position(|s| s.words.iter().any(|w| says(w)))
}
/// Knochen des Körpers behalten ihren Namen ohne `x_`, siehe `human.rs`
fn body(b: &Bone) -> bool {
    !b.name.starts_with("x_")
}
/// Einträge für `characters/<name>.toml`, leer ohne lose Knochen
pub fn text(bones: &[Bone], soft: &Soft) -> String {
    // Hängt an einem losen Ding ein Teil des Körpers, ist es keins
    let mut holds = vec![false; bones.len()];
    for i in (0..bones.len()).rev() {
        holds[i] |= body(&bones[i]);
        if bones[i].parent >= 0 && holds[i] {
            holds[bones[i].parent as usize] = true;
        }
    }
    let more = SORTS.len();
    let mut kind: Vec<Option<usize>> = vec![None; bones.len()];
    let mut roots: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, b) in bones.iter().enumerate().filter(|(i, _)| !holds[*i]) {
        // Eltern stehen vor ihren Kindern. Was an etwas Losem hängt, schwingt mit ihm
        kind[i] = usize::try_from(b.parent).ok().and_then(|p| kind[p]);
        if kind[i].is_none() {
            kind[i] = sort(&b.name).or(soft.contains_key(&i).then_some(more));
            kind[i].iter().for_each(|k| roots.entry(*k).or_default().push(i));
        }
    }
    let mut out = String::new();
    for (k, all) in roots {
        let names: Vec<String> = all.iter().map(|i| format!("\"{}\"", bones[*i].name)).collect();
        let mean = |f: usize| all.iter().filter_map(|i| Some(soft.get(i)?[f])).sum::<f32>() / all.len() as f32;
        let (name, keys) = match SORTS.get(k) {
            Some(s) => (s.name, s.keys.to_string()),
            None => ("more", format!("stiff = {:.2}\ndamping = {:.2}", mean(0), mean(1))),
        };
        write!(out, "\n[spring.{name}]\nbones = [\n  {},\n]\n{keys}\n", names.join(",\n  ")).unwrap();
    }
    if out.is_empty() {
        out
    } else {
        format!("\n# These bones swing after the body: skald docs own-characters\n{}", &out[1..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Quat, Vec3};
    fn bones(all: &[(&str, i32)]) -> Vec<Bone> {
        let bone = |(n, p): &(&str, i32)| Bone { name: n.to_string(), parent: *p, pos: Vec3::Y, rot: Quat::IDENTITY };
        all.iter().map(bone).collect()
    }
    #[test]
    fn loose_things_are_found_by_name() {
        let b = bones(&[
            ("hips", -1),
            ("x_skirt_root", 0),
            ("spine", 1),
            ("head", 2),
            ("x_hair_l_01", 3),
            ("x_hair_ribbon", 4),
            ("x_gear", 0),
            ("x_pouch2", 0),
            ("x_j_bust1", 2),
        ]);
        let t: toml::Table = text(&b, &[(8, [0.6, 0.4])].into()).parse().unwrap();
        let s = t["spring"].as_table().unwrap();
        assert!(s.len() == 3 && !s.contains_key("skirt"), "a skirt that holds the body is none");
        let only = |n: &str| s[n]["bones"].as_array().unwrap().iter().filter_map(|b| b.as_str()).collect::<Vec<_>>();
        assert_eq!(only("hair"), ["x_hair_l_01"], "the ribbon swings with the hair it hangs on");
        assert_eq!((only("pouches"), only("more")), (vec!["x_pouch2"], vec!["x_j_bust1"]));
        assert!((s["more"]["stiff"].as_float().unwrap() - 0.6).abs() < 1e-3);
    }
    #[test]
    fn a_plain_body_needs_nothing() {
        assert_eq!(text(&bones(&[("hips", -1), ("x_twist", 0)]), &Soft::new()), "");
    }
}
