//! `[spring.<name>]` für die Knochen, die eine Figur mitbringt und die lose hängen: Haare, Bänder, Taschen, Rock.
//! Erkannt werden sie am Namen, bei VRM steht es mit allen Werten in der Datei.
use super::{looks::free, material::num, slug};
use skald_asset::Bone;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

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
/// Was eine Datei über einen losen Knochen sagt, Werte wie in `[spring]`
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Loose {
    /// Wie sein Urheber ihn nennt, oft leer
    pub name: String,
    pub stiff: f32,
    pub damping: f32,
    pub gravity: Option<f32>,
    pub thick: Option<f32>,
}
impl Loose {
    /// Zeilen für die Datei. Was sie nicht nennen, kommt aus `usual`
    fn keys(&self, usual: &str) -> String {
        let mut t = format!("stiff = {:.2}\ndamping = {:.2}", self.stiff, self.damping);
        self.gravity.iter().for_each(|v| write!(t, "\ngravity = {v:.1}").unwrap());
        self.thick.iter().for_each(|v| write!(t, "\nthick = {}", num(*v)).unwrap());
        let key = |l: &str| format!("{} = ", l.split(" = ").next().unwrap_or_default());
        let more: Vec<&str> = usual.lines().filter(|l| !t.contains(&key(l))).collect();
        more.iter().fold(t, |t, l| t + "\n" + *l)
    }
}
/// Knochen, von denen die Datei sagt, dass sie federn
pub type Soft = BTreeMap<usize, Loose>;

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
    let mut loose = vec![false; bones.len()];
    // Was gleich heißt und gleich schwingt, steht in einem Eintrag
    let mut roots: BTreeMap<(usize, String, String), Vec<usize>> = BTreeMap::new();
    for (i, b) in bones.iter().enumerate().filter(|(i, _)| !holds[*i]) {
        // Eltern stehen vor ihren Kindern. Was an etwas Losem hängt, schwingt mit ihm
        loose[i] = usize::try_from(b.parent).is_ok_and(|p| loose[p]);
        let (sort, says) = (sort(&b.name), soft.get(&i));
        if loose[i] || sort.is_none() && says.is_none() {
            continue;
        }
        loose[i] = true;
        let (name, usual) = sort.map_or(("", ""), |k| (SORTS[k].name, SORTS[k].keys));
        let own = says.map(|s| slug(&s.name)).filter(|n| !n.is_empty());
        let name = if name.is_empty() { own.unwrap_or_else(|| "more".into()) } else { name.into() };
        let keys = says.map_or_else(|| usual.into(), |s| s.keys(usual));
        roots.entry((sort.unwrap_or(SORTS.len()), name, keys)).or_default().push(i);
    }
    let (mut out, mut taken) = (String::new(), BTreeSet::new());
    for ((_, name, keys), all) in roots {
        let names: Vec<String> = all.iter().map(|i| format!("\"{}\"", bones[*i].name)).collect();
        let name = free(name, &mut taken);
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
        let t: toml::Table =
            text(&b, &[(8, Loose { stiff: 0.6, damping: 0.4, ..Default::default() })].into()).parse().unwrap();
        let s = t["spring"].as_table().unwrap();
        assert!(s.len() == 3 && !s.contains_key("skirt"), "a skirt that holds the body is none");
        let only = |n: &str| s[n]["bones"].as_array().unwrap().iter().filter_map(|b| b.as_str()).collect::<Vec<_>>();
        assert_eq!(only("hair"), ["x_hair_l_01"], "the ribbon swings with the hair it hangs on");
        assert_eq!((only("pouches"), only("more")), (vec!["x_pouch2"], vec!["x_j_bust1"]));
        assert!((s["more"]["stiff"].as_float().unwrap() - 0.6).abs() < 1e-3);
    }
    #[test]
    fn what_the_file_says_goes_before_what_is_usual() {
        let b = bones(&[("head", -1), ("x_hair_1", 0), ("x_hair_2", 0), ("x_hair_3", 0), ("x_a", 0), ("x_skirt", 0)]);
        let of = |stiff, name: &str| Loose { name: name.into(), stiff, damping: 0.4, thick: Some(0.02), gravity: None };
        let soft = [(1, of(0.5, "")), (2, of(0.5, "")), (3, of(0.8, "")), (4, of(0.3, "Bust")), (5, of(0.5, "Rock"))];
        let t: toml::Table = text(&b, &soft.into()).parse().unwrap();
        let s = t["spring"].as_table().unwrap();
        let mut names: Vec<&str> = s.keys().map(String::as_str).collect();
        names.sort_unstable();
        assert_eq!(names, ["bust", "hair", "hair_2", "skirt"]);
        assert_eq!(s["hair"]["bones"].as_array().unwrap().len(), 2, "equal ones share a section");
        // Was die Datei nicht nennt, bleibt wie bei einem Rock üblich
        let skirt = &s["skirt"];
        assert!((skirt["thick"].as_float().unwrap() - 0.02).abs() < 1e-6 && skirt["limit"].as_integer() == Some(60));
    }
    #[test]
    fn a_plain_body_needs_nothing() {
        assert_eq!(text(&bones(&[("hips", -1), ("x_twist", 0)]), &Soft::new()), "");
    }
}
