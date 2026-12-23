//! Dinge als Schichten, Linien und Gegenden aufschreiben, jede mit einem Kommentar, woher sie kommt.
use super::{
    Stock,
    words::{Thing, What},
};
use glam::Vec2;
use std::fmt::Write;

fn grounds(g: &[String; 3]) -> String {
    format!(
        r#"
# What the ground is made of. More of it: "Ground" in docs/en/land.md
[[ground]]
name = "meadow"
material = {{ set = "{}", size = 2.5 }}
[[ground]]
name = "earth"
material = {{ set = "{}", size = 2.0 }}
where = {{ slope = [24, 40], noise = [30, 0.6] }}
[[ground]]
name = "rock"
material = {{ set = "{}", size = 6 }}
sides = true
where = {{ slope = [36, 90] }}"#,
        g[0], g[1], g[2]
    )
}

struct Paper<'a> {
    all: &'a [Thing],
    half: f32,
    out: String,
}
const NORTH: Vec2 = Vec2::new(0.0, -1.0);
/// Woher eine Linie kommt. "through the middle" sagt nur, wo sie vorbeikommt, aber keine Seite
fn source(t: &Thing, or: Vec2) -> Vec2 {
    t.from.or(t.at.filter(|d| *d != Vec2::ZERO)).unwrap_or(or)
}
/// Die Seite gegenüber. Die Mitte hat keine, von dort geht es nach `or`
fn across(d: Vec2, or: Vec2) -> Vec2 {
    if d == Vec2::ZERO { or } else { -d }
}
fn list(p: Vec2) -> String {
    format!("[{:.0}, {:.0}]", p.x, p.y)
}
impl Paper<'_> {
    fn has(&self, w: What) -> bool {
        self.all.iter().any(|t| t.what == w)
    }
    fn first(&self, w: What) -> Option<&Thing> {
        self.all.iter().find(|t| t.what == w)
    }
    /// Wo ein Ding liegt. Ohne Angabe je Art woanders, damit nicht alles in der Mitte steht
    fn spot(&self, thing: &Thing) -> Vec2 {
        let mut t = thing;
        // Dorf am Hügel, Hügel am See, See am Dorf: Das dreht sich im Kreis, also höchstens so viele Schritte wie Dinge
        for _ in 0..self.all.len() {
            if let Some(d) = t.at {
                return (d * self.half * 0.55).round();
            }
            let Some(on) = t.on.and_then(|w| self.first(w)).filter(|o| o.on != Some(t.what)) else { break };
            t = on;
        }
        let k = self.all.iter().position(|a| std::ptr::eq(a, t)).unwrap_or(0);
        (Vec2::from_angle(k as f32 * 2.4 + 0.7) * self.half * 0.3).round()
    }
    fn say(&mut self, text: &str) {
        let _ = writeln!(self.out, "{text}");
    }
    /// Nur in einer Himmelsrichtung, wenn der Satz eine nennt
    fn side(&self, t: &Thing) -> String {
        t.at.map_or(String::new(), |d| {
            format!(
                "where = {{ at = {}, radius = {:.0}, soft = {:.0} }}\n",
                list(d * self.half * 0.9),
                self.half * 0.75,
                self.half * 0.8
            )
        })
    }
    fn edge(&self, d: Vec2) -> Vec2 {
        self.border(d, 0.18)
    }
    /// Eine Stelle am Rand, um `aside` neben der Mitte: Wege kommen anderswo herein als das Wasser
    fn border(&self, d: Vec2, aside: f32) -> Vec2 {
        let m = d.abs().max_element().max(0.1);
        let side = d.perp() * self.half * aside;
        (d / m * self.half * 0.985 + side)
            .clamp(Vec2::splat(-self.half * 0.985), Vec2::splat(self.half * 0.985))
            .round()
    }
    fn shape(&mut self, t: &Thing) {
        let (h, k, at, side) = (self.half, t.size, self.spot(t), self.side(t));
        let big = (h / 1024.0).clamp(0.35, 2.0);
        let text = match t.what {
            What::Mountains => format!(
                "kind = \"mountains\"\nheight = {:.0}\nsize = {:.0}\n{side}",
                420.0 * k * big.sqrt() * big.sqrt(),
                h * 0.85
            ),
            What::Hills => {
                format!("kind = \"hills\"\nheight = {:.0}\nsize = {:.0}\n{side}", 55.0 * k, 260.0 + h * 0.15)
            }
            What::Plain | What::Meadow => {
                format!("kind = \"hills\"\nheight = {:.0}\nsize = {:.0}\n{side}", 9.0 * k, 420.0)
            }
            What::Peak => format!(
                "kind = \"peak\"\nat = {}\nradius = {:.0}\nheight = {:.0}\n",
                list(at),
                h * 0.6 * k.sqrt(),
                330.0 * k * big
            ),
            What::Plateau => format!(
                "kind = \"plateau\"\nat = {}\nradius = {:.0}\nheight = {:.0}\nsoft = {:.0}\n",
                list(at),
                h * 0.2 * k.sqrt() + 40.0,
                60.0 + 45.0 * k,
                h * 0.06 + 18.0
            ),
            What::Valley | What::Canyon => {
                let d = t.from.unwrap_or(NORTH);
                let (a, b) = (self.edge(d), self.edge(t.to.unwrap_or(across(d, -NORTH))));
                let (wide, deep, soft) =
                    if t.what == What::Canyon { (70.0 * k, 70.0 * k, 0.15) } else { (h * 0.35 * k, 55.0 * k, 0.9) };
                let mid = (a + b) * 0.5 + (b - a).perp() * 0.09;
                format!(
                    "kind = \"valley\"\nrows = \"\"\"\n{} {}\n{:.0} {:.0}\n{} {}\n\"\"\"\nwidth = {wide:.0}\ndepth = {deep:.0}\nsoft = {soft}\n",
                    a.x, a.y, mid.x, mid.y, b.x, b.y
                )
            }
            What::Cliff => {
                let d = Vec2::from_angle(0.4) * h * 0.32;
                let (a, b) = ((at - d).round(), (at + d).round());
                format!(
                    "kind = \"cliff\"\nrows = \"\"\"\n{} {}\n{:.0} {:.0}\n{} {}\n\"\"\"\nheight = {:.0}\nsoft = 6\n",
                    a.x,
                    a.y,
                    at.x + h * 0.04,
                    at.y - h * 0.07,
                    b.x,
                    b.y,
                    38.0 * k
                )
            }
            What::Terraces => format!("kind = \"terraces\"\nstep = {:.0}\n{side}", 11.0 * k),
            What::Island | What::Sea => {
                format!("kind = \"sea_floor\"\nwidth = {:.0}\ndepth = 35\n{}", h * 0.35, self.sea_side(t))
            }
            What::Desert => {
                format!("kind = \"hills\"\nheight = {:.0}\nsize = 120\noctaves = 3\nrough = 0.3\n{side}", 14.0 * k)
            }
            _ => return,
        };
        self.say(format!("\n[[layer]]                      # \"{}\"\n{text}", t.word).trim_end());
    }
    fn sea_side(&self, t: &Thing) -> String {
        if t.what == What::Island { String::new() } else { self.side(t) }
    }
    fn water(&mut self, t: &Thing, k: usize) {
        let name = if k == 0 { t.word.clone() } else { format!("{}{}", t.word, k + 1) };
        let text = if t.what == What::Lake {
            let r = self.half * 0.1 * t.size + 25.0;
            format!(
                "kind = \"lake\"\nname = \"{name}\"\nat = {}\nradius = {r:.0}\ndepth = {:.0}\n",
                list(self.spot(t)),
                5.0 + 4.0 * t.size
            )
        } else {
            let d = source(t, NORTH);
            let from = t.from_thing.and_then(|w| self.first(w)).map(|o| self.spot(o)).unwrap_or(self.edge(d) * 0.94);
            let to = match (t.to_thing.and_then(|w| self.first(w)), t.to) {
                (Some(o), _) => format!("to = {}\n", list(self.spot(o))),
                (None, Some(d)) => format!("to = {}\n", list(self.edge(d))),
                // Ein Meer nimmt ihn auf, wo er es findet. Sonst quer durchs Land, der nächste Rand wäre keine Reise
                _ if self.has(What::Sea) || self.has(What::Island) => String::new(),
                _ => format!("to = {}\n", list(self.edge(across(d, -NORTH)))),
            };
            format!(
                "kind = \"river\"\nname = \"{name}\"\nfrom = {}\n{to}width = [{:.0}, {:.0}]\ndepth = {:.1}\n",
                list(from.round()),
                3.0 * t.size,
                11.0 * t.size,
                1.2 * t.size.sqrt()
            )
        };
        self.say(format!("\n[[layer]]                      # \"{}\"\n{text}", t.word).trim_end());
    }
    fn way(&mut self, t: &Thing, k: usize) {
        let village = self.first(What::Village).map(|v| self.spot(v));
        let d = source(t, Vec2::X);
        let away = self.border(across(d, -Vec2::X), -0.18);
        let a = t.from_thing.and_then(|w| self.first(w)).map(|o| self.spot(o)).unwrap_or(self.border(d, -0.18));
        let b = match (t.to_thing.and_then(|w| self.first(w)), t.to) {
            (Some(o), _) => self.spot(o),
            (None, Some(d)) => self.border(d, -0.18),
            // "road from the village": Dort fängt sie schon an, also führt sie hinaus
            _ => village.filter(|v| *v != a).unwrap_or(away),
        };
        let bend = (b - a).perp() * if k.is_multiple_of(2) { 0.1 } else { -0.12 };
        let (p, q) = ((a.lerp(b, 0.35) + bend).round(), (a.lerp(b, 0.7) - bend * 0.6).round());
        let (kind, name) = (if t.what == What::Path { "path" } else { "road" }, &t.word);
        let name = if k == 0 { name.clone() } else { format!("{name}{}", k + 1) };
        self.say(&format!(
            "\n[[spline]]                     # \"{}\"\nname = \"{name}\"\nkind = \"{kind}\"\npaint = \"earth\"\nrows = \"\"\"\n{} \
             {}\n{} {}\n{} {}\n{} {}\n\"\"\"",
            t.word, a.x, a.y, p.x, p.y, q.x, q.y, b.x, b.y
        ));
    }
}
pub(super) fn write(sentence: &str, all: &[Thing], size: f32, seed: u32, stock: &Stock) -> String {
    let mut p = Paper { all, half: size * 0.5, out: String::new() };
    p.say(&format!("# {}", sentence.replace('\n', " ")));
    p.say(&format!("size = {size:.0}\nseed = {seed}\nbase = {}", if p.has(What::Island) { 14 } else { 30 }));
    if p.has(What::Island) || p.has(What::Sea) {
        p.say("sea = 0");
    }
    let raised = [What::Mountains, What::Hills, What::Plain, What::Peak, What::Meadow, What::Desert];
    // Was nur auf einer Seite liegt, lässt den Rest flach wie ein Brett
    if !all.iter().any(|t| raised.contains(&t.what) && t.at.is_none() && t.what != What::Peak) {
        p.say("\n[[layer]]                      # some ground to stand on\nkind = \"hills\"\nheight = 45\nsize = 480");
    }
    if let Some(t) = all.iter().find(|t| t.what == What::River) {
        let d = across(source(t, NORTH), -NORTH);
        let to = t.to.or(t.to_thing.and_then(|w| p.first(w)).and_then(|o| o.at)).unwrap_or(d);
        p.say(&format!(
            "\n[[layer]]                      # the way the water runs\nkind = \"tilt\"\nheight = {:.0}\nangle = {:.0}",
            14.0 + size * 0.012,
            to.x.atan2(-to.y).to_degrees().rem_euclid(360.0)
        ));
    }
    // Erst Berge, dann was in sie hineinschneidet, dann der Regen, dann das Wasser
    let first = |w: What| raised.contains(&w);
    all.iter().filter(|t| first(t.what)).for_each(|t| p.shape(t));
    all.iter().filter(|t| !first(t.what)).for_each(|t| p.shape(t));
    p.say("\n[[layer]]                      # rain, always a good idea\nkind = \"erosion\"");
    for (k, t) in all.iter().filter(|t| t.what == What::Lake).enumerate() {
        p.water(t, k);
    }
    for (k, t) in all.iter().filter(|t| t.what == What::River).enumerate() {
        p.water(t, k);
    }
    for (k, t) in all.iter().filter(|t| t.what == What::Village).enumerate() {
        let r = 55.0 * t.size.sqrt() + 15.0;
        p.say(&format!("\n[[layer]]                      # even ground for \"{}\"\nkind = \"plateau\"\nat = {}\nradius = {r:.0}\nsoft = 45\nstrength = 0.85", t.word, list(p.spot(t))));
        let _ = k;
    }
    p.say("\n[[layer]]                      # bumps under the feet\nkind = \"rough\"\nheight = 0.4\nsize = 7");
    let ways = |t: &&Thing| matches!(t.what, What::Road | What::Path);
    all.iter().filter(ways).enumerate().for_each(|(k, t)| p.way(t, k));
    p.say(&grounds(&stock.ground));
    for (k, t) in all.iter().filter(|t| matches!(t.what, What::Village | What::Swamp | What::Cave)).enumerate() {
        let name = if all[..].iter().filter(|o| o.word == t.word).count() > 1 {
            format!("{}{}", t.word, k + 1)
        } else {
            t.word.clone()
        };
        p.say(&format!(
            "\n[[region]]                     # \"{}\"\nname = \"{name}\"\nwhere = {{ at = {}, radius = {:.0}, soft = 40 }}",
            t.word,
            list(p.spot(t)),
            90.0 * t.size.sqrt()
        ));
    }
    for t in all.iter().filter(|t| t.what == What::Forest) {
        let at = t.at.map_or(String::new(), |d| {
            format!("at = {}, radius = {:.0}, soft = {:.0}, ", list(d * p.half * 0.7), p.half * 0.6, p.half * 0.2)
        });
        let text = format!("[[biome]]\nfile = \"forest\"\nwhere = {{ {at}slope = [0, 36] }}");
        if stock.forest {
            p.say(&format!("\n# \"{}\": what grows there is in biomes/forest.toml\n{text}", t.word));
        } else {
            let text = text.replace('\n', "\n# ");
            p.say(&format!(
                "\n# \"{}\": write biomes/forest.toml, see \"Biomes\" in docs/en/land.md, then remove the # below\n# {text}",
                t.word
            ));
        }
    }
    p.out
}
