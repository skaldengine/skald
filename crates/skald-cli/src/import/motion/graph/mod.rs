//! `moves/<name>.toml` aus einer Bibliothek: Stehen, Gehen und Laufen in alle Richtungen, die es gibt. Dazu die
//! übrigen Aufnahmen als Clips, und die Figur gleichen Namens bewegt sich damit.
mod sort;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result};
use skald_asset::motion::Library;
use sort::{Kind, One, Stance, armed, sort};
use std::{collections::BTreeSet, fmt::Write, path::Path};

/// Solange diese Zeile oben steht, gehört die Datei dem Import und wird mit der Bibliothek neu geschrieben
const MINE: &str = "# Written by skald import. Delete this line to keep your own changes.";

/// `old`: Aufnahmen, die schon vorher in der Bibliothek waren
pub fn write(dir: &Path, library: &str, lib: &Library, old: &BTreeSet<String>) -> Result<()> {
    let all = sort(lib);
    let file = dir.join("moves").join(format!("{library}.toml"));
    let was = std::fs::read_to_string(&file).ok();
    if let Some(t) = text(library, &all)
        && was.as_ref().is_none_or(|w| w.starts_with(MINE))
    {
        std::fs::create_dir_all(dir.join("moves"))?;
        std::fs::write(&file, t)?;
        println!("  Moves      moves/{library}.toml: walking and standing with these motions");
        let own = dir.join("characters").join(format!("{library}.toml"));
        if was.is_none() && !attach(&own, library)? {
            println!("  Note: Switch it on with moves = \"{library}\" in characters/<name>.toml");
        }
    }
    clips(dir, library, lib, &all, old)
}
/// Der Figur die Fortbewegung geben, wenn sie noch keine hat. `false`: Es gibt keine Figur dieses Namens
fn attach(file: &Path, library: &str) -> Result<bool> {
    let Ok(t) = std::fs::read_to_string(file) else { return Ok(false) };
    if let Some(new) = with_moves(&t, library).with_context(|| file.display().to_string())? {
        std::fs::write(file, new)?;
        println!("  Character  characters/{library}.toml: moves = \"{library}\"");
    }
    Ok(true)
}
fn with_moves(text: &str, library: &str) -> Result<Option<String>> {
    let t: toml::Table = toml::from_str(text)?;
    if t.contains_key("moves") {
        return Ok(None);
    }
    // Vor der ersten Tabelle, am liebsten gleich hinter den Animationen
    let lines: Vec<&str> = text.lines().collect();
    let top = lines.iter().position(|l| l.trim_start().starts_with('[')).unwrap_or(lines.len());
    let key = |k: &str| {
        lines[..top].iter().position(|l| l.split_once('=').is_some_and(|(a, b)| a.trim() == k && !b.contains("\"\"\"")))
    };
    let at = key("anims").or(key("model")).map_or(0, |i| i + 1);
    let new = format!("moves = \"{library}\"          # moves/{library}.toml: recorded walking and running");
    let all = lines[..at].iter().chain([&new.as_str()]).chain(&lines[at..]).copied().collect::<Vec<_>>();
    Ok(Some(all.join("\n") + "\n"))
}
/// Was nicht zum Gehen gehört, wird ein Clip: `e:play("slash")`. Nur Neues, sonst käme Gelöschtes immer wieder
fn clips(dir: &Path, library: &str, lib: &Library, all: &[One], old: &BTreeSet<String>) -> Result<()> {
    let file = dir.join("anims").join(format!("{library}.toml"));
    let Ok(mut t) = std::fs::read_to_string(&file) else { return Ok(()) };
    let own: toml::Table = toml::from_str(&t).with_context(|| file.display().to_string())?;
    let mut names = vec![];
    for o in all.iter().filter(|o| o.kind == Kind::Other && !old.contains(&o.name)) {
        let name = clip_name(o, lib);
        if own.contains_key(&name) || names.contains(&name) {
            continue;
        }
        if !t.ends_with('\n') {
            t.push('\n');
        }
        write!(t, "[{name}]\nmotion = \"{library}/{}\"\n", o.name)?;
        names.push(name);
    }
    if !names.is_empty() {
        std::fs::write(&file, t)?;
        println!("  Clips      anims/{library}.toml: {}", names.join(", "));
    }
    Ok(())
}
/// `skald/move` spielt „jump“, „air“ und „land“ von selbst. Eine Aufnahme, in der die Figur wirklich hochspringt, darf
/// nicht „jump“ heißen, sonst spränge sie doppelt so hoch
fn clip_name(o: &One, lib: &Library) -> String {
    let t = &lib.takes[&o.name];
    match o.name.as_str() {
        "falling" | "falling_idle" | "fall_loop" | "fall_idle" | "jump_loop" | "in_air" if t.looped => "air".into(),
        "landing" | "jump_land" | "jump_end" | "falling_to_landing" => "land".into(),
        "jump" => {
            let mut p = Default::default();
            let mut high = |i: usize| {
                t.frame(i, 0.0, &mut p);
                p.root.y
            };
            let (first, top) = (high(0), (0..t.frames).map(&mut high).fold(f32::MIN, f32::max));
            if top - first > 0.2 { "jump_full".into() } else { "jump".into() }
        }
        n => n.into(),
    }
}

/// Alle Aufnahmen einer Haltung
struct Part<'a> {
    name: &'static str,
    stand: Option<&'a One>,
    rounds: Vec<&'a One>,
    ways: Vec<&'a One>,
}
impl<'a> Part<'a> {
    fn of(all: &'a [One], stance: Stance, name: &'static str) -> Self {
        let pick = |k: Kind| all.iter().filter(move |o| o.stance == stance && o.kind == k);
        // Der kürzeste Name meint das gewöhnliche Stehen: „idle“ vor „idle_look_around“
        let stand = pick(Kind::Stand).min_by_key(|o| (o.name.len(), o.name.clone()));
        Self { name, stand, rounds: pick(Kind::Round).collect(), ways: pick(Kind::Way).collect() }
    }
    /// Gibt es Schritte zur Seite oder nach hinten?
    fn sideways(&self) -> bool {
        self.rounds.iter().any(|o| o.side.abs() > 0.4 * o.speed() || o.ahead < -0.3 * o.speed())
    }
    /// Nur Runden in mehrere Richtungen mischt ein Mischraum am ruhigsten, alles andere findet die Suche
    fn blends(&self) -> bool {
        self.sideways() && self.ways.is_empty()
    }
    fn motions(&self) -> impl Iterator<Item = &'a One> {
        self.stand.into_iter().chain(self.rounds.clone()).chain(self.ways.clone())
    }
    /// Fehlt eine Seite, wird die andere gespiegelt
    fn one_sided(&self) -> bool {
        let both = |f: &dyn Fn(&One) -> f32, most: f32| {
            self.motions().any(|o| f(o) > most) && self.motions().any(|o| f(o) < -most)
        };
        let turns = self.motions().any(|o| o.turn.abs() > 0.5);
        if !self.sideways() && !turns {
            return !self.motions().any(|o| armed(&o.name));
        }
        self.sideways() && !both(&|o| o.side, 0.3) || turns && !both(&|o| o.turn, 0.5)
    }
    fn table(&self, lib: &str, out: &mut String) -> std::fmt::Result {
        let names: Vec<String> = self.motions().map(|o| format!("\"{lib}/{}\"", o.name)).collect();
        write!(out, "\n[match.{}]\nmotions = [\n  {},\n]\n", self.name, names.join(",\n  "))?;
        writeln!(out, "mirror = {}", self.one_sided())?;
        // Aus wenigen Runden müssen alle Tempi entstehen
        if self.ways.is_empty() { writeln!(out, "rate = [0.75, 1.35]") } else { Ok(()) }
    }
    fn space(&self, lib: &str, out: &mut String) -> std::fmt::Result {
        writeln!(out, "blend = {{ axes = [\"side\", \"ahead\"], motions = [")?;
        let mut taken: Vec<[f32; 2]> = vec![];
        let tenth = |x: f32| (x * 10.0).round() / 10.0 + 0.0;
        let mut put = |o: &One, at: [f32; 2], mirror: bool| {
            let at = at.map(tenth);
            if taken.iter().any(|t| (t[0] - at[0]).hypot(t[1] - at[1]) < 0.35) {
                return Ok(());
            }
            taken.push(at);
            let turned = if mirror { ", mirror = true" } else { "" };
            writeln!(out, "  {{ motion = \"{lib}/{}\", at = [{}, {}]{turned} }},", o.name, at[0], at[1])
        };
        self.stand.map_or(Ok(()), |o| put(o, [0.0, 0.0], false))?;
        self.rounds.iter().try_for_each(|o| put(o, [o.side, o.ahead], false))?;
        self.rounds.iter().filter(|o| o.side.abs() > 0.3).try_for_each(|o| put(o, [-o.side, o.ahead], true))?;
        writeln!(out, "] }}")
    }
}
fn text(lib: &str, all: &[One]) -> Option<String> {
    let parts = [(Stance::Free, "free"), (Stance::Guard, "guard"), (Stance::Crouch, "crouch")];
    let mut parts = parts.into_iter().map(|(s, n)| Part::of(all, s, n)).filter(|p| !p.rounds.is_empty());
    let main = parts.next()?;
    // Eine zweite Haltung braucht ihr eigenes Stehen, sonst liefe sie auf der Stelle
    let more: Vec<Part> = parts.filter(|p| p.stand.is_some()).collect();
    let mut t = String::new();
    compose(lib, &main, &more, &mut t).ok()?;
    let used = |o: &&One| [&main].into_iter().chain(&more).any(|p| p.motions().any(|m| m.name == o.name));
    let rest: Vec<&str> = all.iter().filter(|o| !used(o)).map(|o| o.name.as_str()).collect();
    if !rest.is_empty() {
        t += &format!("\n# Not used here:\n#   {}\n", rest.join("\n#   "));
    }
    Some(t)
}
fn compose(lib: &str, main: &Part, more: &[Part], t: &mut String) -> std::fmt::Result {
    writeln!(t, "{MINE}\n# How a character gets around with motions/{lib}.skmo. All keys: skald docs moves")?;
    writeln!(t, "start = \"{}\"", main.name)?;
    if !more.is_empty() {
        writeln!(t, "\n# Set from a script: e:param(\"{}\", 1)\n[param]", more[0].name)?;
        more.iter().try_for_each(|p| writeln!(t, "{} = 0", p.name))?;
    }
    for p in [main].into_iter().chain(more).filter(|p| !p.blends()) {
        p.table(lib, t)?;
    }
    let name = main.name;
    let into: Vec<String> =
        more.iter().map(|p| format!("  {{ state = \"{0}\", when = \"{0}\", fade = 0.3 }},\n", p.name)).collect();
    // Im Mischraum steht das Stehen in der Mitte, sonst ist es ein eigener Zustand
    let rests = main.stand.is_none() || !main.blends();
    let halt = "  { state = \"stand\", when = \"speed < 0.1 and want < 0.1 and time > 0.5 and turn < 5 and turn > -5\", \
                fade = 0.4 },\n";
    for p in [main].into_iter().chain(more) {
        writeln!(t, "\n[state.{}]", p.name)?;
        if p.blends() {
            p.space(lib, t)?
        } else {
            writeln!(t, "match = \"{}\"", p.name)?
        }
        if p.name == name {
            writeln!(t, "to = [\n{}{}]", into.concat(), if rests { halt } else { "" })?;
        } else {
            writeln!(t, "to = [{{ state = \"{name}\", when = \"not {}\", fade = 0.3 }}]", p.name)?;
        }
    }
    if !rests {
        return Ok(());
    }
    match main.stand {
        Some(o) => writeln!(t, "\n[state.stand]\nmotion = \"{lib}/{}\"", o.name)?,
        None => writeln!(
            t,
            "\n# There is no motion for standing, so the resting pose of the character is used\n[state.stand]\nrest = true"
        )?,
    }
    writeln!(
        t,
        "to = [\n{}  {{ state = \"{name}\", when = \"want > 0.1 or turn > 20 or turn < -20\", fade = 0.25 }},\n]",
        into.concat()
    )
}
