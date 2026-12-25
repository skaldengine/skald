//! Eine Zwischenszene als Zeitachse: wann welche Einstellung beginnt, wo die Schlüssel ihrer Spuren liegen.
use skald_core::scene::ShotDesc;
use skald_edit::{Project, ThingId, Value};

/// Was auf der Zeitachse gewählt ist: eine Einstellung, eine Spur oder ein Eintrag in einer ihrer Listen
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Pick {
    pub thing: ThingId,
    /// `key`, `line`, `sound`, …, leer = das Ganze
    pub list: &'static str,
    pub nr: usize,
}
impl Pick {
    pub fn whole(thing: ThingId) -> Self {
        Self { thing, list: "", nr: 0 }
    }
}
/// Listen in einer Einstellung, die eine eigene Zeile bekommen
pub const LISTS: [(&str, &str); 4] =
    [("line", "Lines"), ("sound", "Sounds"), ("face", "Faces"), ("focus_pull", "Focus")];

pub struct Shot {
    pub id: ThingId,
    pub name: String,
    pub start: f32,
    pub secs: f32,
    /// Schwarzblende danach, in der das Bild steht
    pub tail: f32,
    pub desc: Result<ShotDesc, String>,
    pub values: Value,
}
impl Shot {
    pub fn end(&self) -> f32 {
        self.start + self.secs + self.tail
    }
    pub fn list(&self, name: &str) -> &[Value] {
        self.values.get(name).and_then(|v| v.as_array()).map_or(&[], |v| v)
    }
    pub fn flies(&self) -> bool {
        !self.list("key").is_empty()
    }
    /// Fliegt vom Bild davor aus los, statt dort zu schneiden
    pub fn glides(&self) -> bool {
        let soft = self.values.get("blend").is_some() || self.values.get("cut").is_some_and(|c| c == false);
        soft && self.values.get("on").is_none() && self.list("key").first().is_some_and(|k| t(k) > 0.0)
    }
}
pub struct Track {
    pub id: ThingId,
    pub kind: String,
    pub who: String,
    /// Beginnt mit dieser Einstellung
    pub shot: Option<String>,
    pub start: f32,
    pub keys: Vec<Value>,
}
#[derive(Default)]
pub struct Cut {
    pub shots: Vec<Shot>,
    pub tracks: Vec<Track>,
    pub secs: f32,
}
pub fn t(v: &Value) -> f32 {
    v.get("t").and_then(|t| t.as_f64()).unwrap_or(0.0) as f32
}
pub fn text<'v>(v: &'v Value, key: &str) -> &'v str {
    v.get(key).and_then(|t| t.as_str()).unwrap_or_default()
}

impl Cut {
    pub fn read(p: &Project, file: &str) -> Self {
        let mut c = Self::default();
        let mut at = 0.0;
        for i in p.list(file).iter().filter(|i| i.key == "shot") {
            let v = p.values(i.id).cloned().unwrap_or_default();
            let n = |k: &str| v.get(k).and_then(|x| x.as_f64()).map(|x| x as f32);
            let last = v.get("key").and_then(|k| k.as_array()).and_then(|k| k.last()).map(t);
            // Bei Flügen endet die Einstellung mit dem letzten Punkt
            let secs = last.or(n("time")).unwrap_or(0.0).max(0.0);
            let desc = p.typed::<ShotDesc>(i.id).map_err(|e| format!("{e:#}"));
            let name = text(&v, "name").to_string();
            let tail = n("fade_out").unwrap_or(0.0).max(0.0);
            c.shots.push(Shot { id: i.id, name, start: at, secs, tail, desc, values: v });
            at = c.shots.last().unwrap().end();
        }
        for i in p.list(file).iter().filter(|i| i.key == "track") {
            let v = p.values(i.id).cloned().unwrap_or_default();
            let shot = Some(text(&v, "shot").to_string()).filter(|s| !s.is_empty());
            let first = c.shots.iter().find(|s| shot.as_ref() == Some(&s.name));
            let keys: Vec<Value> = v.get("key").and_then(|k| k.as_array()).cloned().unwrap_or_default();
            let start = first.map_or(0.0, |s| s.start);
            at = at.max(start + keys.last().map_or(0.0, t));
            c.tracks.push(Track {
                id: i.id,
                kind: text(&v, "kind").into(),
                who: text(&v, "who").into(),
                shot,
                start,
                keys,
            });
        }
        c.secs = at;
        c
    }
    /// Einstellung zur Zeit `t`, die letzte bleibt stehen
    pub fn at(&self, t: f32) -> Option<usize> {
        self.shots.iter().rposition(|s| s.start <= t).or(if self.shots.is_empty() { None } else { Some(0) })
    }
    pub fn shot(&self, id: ThingId) -> Option<&Shot> {
        self.shots.iter().find(|s| s.id == id)
    }
    pub fn track(&self, id: ThingId) -> Option<&Track> {
        self.tracks.iter().find(|s| s.id == id)
    }
    /// Beginn des Dings auf der ganzen Achse und die Zeiten einer seiner Listen
    pub fn times(&self, thing: ThingId, list: &str) -> (f32, Vec<f32>) {
        if let Some(s) = self.shot(thing) {
            return (s.start, s.list(list).iter().map(t).collect());
        }
        self.track(thing).map_or((0.0, vec![]), |x| (x.start, x.keys.iter().map(t).collect()))
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    pub fn project(text: &str) -> (tempdir::Dir, Project) {
        let d = tempdir::Dir::fresh();
        std::fs::create_dir_all(d.0.join("cutscenes")).unwrap();
        std::fs::write(d.0.join("cutscenes/a.toml"), text).unwrap();
        let mut p = Project::new(&d.0);
        p.open("cutscenes/a.toml").unwrap();
        (d, p)
    }
    /// Eigener Ordner für einen Test, der danach verschwindet
    pub mod tempdir {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        pub struct Dir(pub std::path::PathBuf);
        impl Dir {
            pub fn fresh() -> Self {
                let n = N.fetch_add(1, Ordering::Relaxed);
                Self(std::env::temp_dir().join(format!("skald_sequence_{}_{n}", std::process::id())))
            }
        }
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }
    const TWO: &str = "[[shot]]\nkey = [{ t = 0, pos = [0, 1, 0] }, { t = 4, pos = [4, 1, 0] }]\n\
        [[shot]]\nname = \"b\"\ntime = 2\nfade_out = 0.5\nfrom = [0, 1, 0]\nto = [0, 3, 0]\nlook = [0, 0, -5]\n\
        [[track]]\nkind = \"fade\"\nshot = \"b\"\nkey = [{ t = 1, value = 0 }]\n";
    #[test]
    fn shots_follow_each_other_and_tracks_start_with_theirs() {
        let (_d, p) = project(TWO);
        let c = Cut::read(&p, "cutscenes/a.toml");
        assert_eq!((c.shots[1].start, c.shots[1].end(), c.secs), (4.0, 6.5, 6.5));
        assert!(c.shots.iter().all(|s| s.desc.is_ok()));
        assert_eq!(c.tracks[0].start, 4.0);
        assert_eq!((c.at(3.9), c.at(4.0), c.at(99.0)), (Some(0), Some(1), Some(1)));
    }
    #[test]
    fn a_fade_below_zero_never_makes_the_time_line_negative() {
        let (_d, p) = project("[[shot]]\ntime = 1\nfade_out = -3\nfrom = [0, 1, 0]\nto = [0, 3, 0]\n");
        let c = Cut::read(&p, "cutscenes/a.toml");
        assert_eq!((c.shots[0].end(), c.secs), (1.0, 1.0));
    }
}
