//! Der zweite Teil der Datei: was auf dem Boden liegt, was dort wächst und wie die Gegenden heißen.
use super::{
    Stock,
    words::What,
    write::{Paper, list},
};

/// Fehlt dem Spiel die Textur, liegt dort bis dahin eine glatte Farbe
fn material(set: &str, size: f32, tint: [f32; 3]) -> String {
    if set.is_empty() {
        format!("{{ set = \"\", tint = {tint:?}, rough = 0.95 }}")
    } else {
        format!("{{ set = \"{set}\", size = {size:.1} }}")
    }
}
impl Paper<'_> {
    pub(super) fn grounds(&mut self, g: &[String; 3]) {
        self.say(&format!(
            r#"
# What the ground is made of. More of it: "Ground" in `skald docs land`
[[ground]]
name = "meadow"
material = {}
[[ground]]
name = "earth"
material = {}
where = {{ slope = [24, 40], noise = [30, 0.6] }}
[[ground]]
name = "rock"
material = {}
sides = true
where = {{ slope = [36, 90] }}"#,
            material(&g[0], 2.5, [0.16, 0.22, 0.07]),
            material(&g[1], 2.0, [0.22, 0.15, 0.09]),
            material(&g[2], 6.0, [0.27, 0.26, 0.25])
        ));
    }
    /// Orte mit Namen, für Schilder, Wetter und Klang
    pub(super) fn regions(&mut self) {
        let all = self.all;
        let named = |w: What| matches!(w, What::Village | What::Swamp | What::Cave);
        for (k, t) in all.iter().filter(|t| named(t.what)).enumerate() {
            let twice = all.iter().filter(|o| o.word == t.word).count() > 1;
            let name = if twice { format!("{}{}", t.word, k + 1) } else { t.word.clone() };
            self.say(&format!(
                "\n[[region]]                     # \"{}\"\nname = \"{name}\"\nwhere = {{ at = {}, radius = {:.0}, soft = 40 }}",
                t.word,
                list(self.spot(t)),
                90.0 * t.size.sqrt()
            ));
        }
    }
    pub(super) fn growth(&mut self, stock: &Stock) {
        let all = self.all;
        if stock.meadow && !self.has(What::Desert) {
            self.say("\n# The grass of the meadow is in biomes/meadow.toml\n[[biome]]\nfile = \"meadow\"");
        }
        for t in all.iter().filter(|t| t.what == What::Forest) {
            let at = t.at.map_or(String::new(), |d| {
                let (r, soft) = (self.half * 0.6, self.half * 0.2);
                format!("at = {}, radius = {r:.0}, soft = {soft:.0}, ", list(d * self.half * 0.7))
            });
            let text = format!("[[biome]]\nfile = \"forest\"\nwhere = {{ {at}slope = [0, 36] }}");
            if stock.forest {
                self.say(&format!("\n# \"{}\": what grows there is in biomes/forest.toml\n{text}", t.word));
            } else {
                let text = text.replace('\n', "\n# ");
                self.say(&format!(
                    "\n# \"{}\": write biomes/forest.toml, see \"Biomes\" in `skald docs land`, then remove the # below\n\
                     # {text}",
                    t.word
                ));
            }
        }
    }
    /// Zwischen den Häusern steht kein Wald. Ein Strich nimmt bis zu gut der Hälfte seines Halbmessers alles weg
    pub(super) fn clearings(&mut self, stock: &Stock) {
        if !stock.forest || !self.has(What::Forest) {
            return;
        }
        let all = self.all;
        for t in all.iter().filter(|t| t.what == What::Village) {
            let p = self.spot(t);
            self.say(&format!(
                "\n[[layer]]                      # no trees in the middle of \"{}\": x, z, radius, amount\nkind = \"strokes\"\nmode \
                 = \"plants\"\nrows = \"\"\"\n{} {} {:.0} 0\n\"\"\"",
                t.word,
                p.x,
                p.y,
                110.0 * t.size.sqrt()
            ));
        }
    }
}
