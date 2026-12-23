//! Namen für Aufnahmen. Viele Programme schreiben überall dasselbe hinein, dann sagt der Name der Datei mehr.
use super::super::slug;

/// Teile, die nur vom Programm kommen: "Armature|mixamo.com|Layer0"
const NOISE: [&str; 20] = [
    "armature",
    "mixamo_com",
    "layer0",
    "baselayer",
    "base_layer",
    "animlayer",
    "take",
    "take_001",
    "take001",
    "default_take",
    "unreal_take",
    "action",
    "armatureaction",
    "armature_action",
    "animation",
    "anim",
    "scene",
    "root",
    "skeleton",
    "clip",
];
/// Brauchbare, verschiedene Namen für alle Aufnahmen einer Datei. `file`: wofür nichts übrig bleibt
pub fn titles(all: &[String], file: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for n in all {
        let own = n
            .split(|c| c == '|' || c == ':')
            .map(slug)
            .filter(|p| !p.is_empty() && !NOISE.contains(&p.as_str()))
            .next_back();
        let own = own.unwrap_or(file.into());
        let numbered = |k: usize| if k == 1 { own.clone() } else { format!("{own}_{k}") };
        let free = (1..).map(numbered).find(|n| !out.contains(n)).unwrap();
        out.push(free);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn programs_do_not_name_motions() {
        let of = |v: &[&str]| titles(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>(), "jump");
        assert_eq!(of(&["mixamo.com"]), ["jump"]);
        assert_eq!(of(&["Armature|mixamo.com|Layer0", "Take 001"]), ["jump", "jump_2"]);
        assert_eq!(of(&["Armature|Walk Fast", "Walk Fast", "Idle|BaseLayer"]), ["walk_fast", "walk_fast_2", "idle"]);
        assert_eq!(of(&["motion_0"]), ["motion_0"]);
    }
}
