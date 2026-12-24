//! Prüfen, ob alles zusammenpasst: Namen zeigen auf Blöcke, die es gibt, Zahlen liegen im Möglichen.
use super::{BlocksDesc, BuildDesc, ShapeDesc};
use crate::cell::EDGE;
use anyhow::{Context, Result, ensure};

/// Höher und tiefer als so viele Blöcke ist kein Bauwerk, und nicht breiter
pub const BUILD: usize = 32;
/// Größer ist keine Krone und kein Stamm höher
pub const CROWN: i32 = 6;
pub const TALL: i32 = 24;

impl BlocksDesc {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(
            self.height % EDGE == 0 && (EDGE..=8 * EDGE).contains(&self.height),
            "height is {}, it has to be a multiple of {EDGE} between {EDGE} and {}",
            self.height,
            8 * EDGE
        );
        ensure!(self.sea < self.height, "sea is {}, above the top of the world at {}", self.sea, self.height);
        ensure!(
            self.sea <= 0 || !self.water.is_empty(),
            "sea is set but water names no block: write water = \"water\""
        );
        ensure!((32.0..=4096.0).contains(&self.far), "far is {}, allowed is 32 to 4096 metres", self.far);
        ensure!((16.0..=512.0).contains(&self.near), "near is {}, allowed is 16 to 512 metres", self.near);
        ensure!(self.region >= 32.0, "region is {}, it has to be at least 32 metres", self.region);
        ensure!((0.0..=20.0).contains(&self.flow), "flow is {}, allowed is 0 to 20 times a second", self.flow);
        ensure!(self.block.len() < 1023, "there are {} blocks, 1022 is the most", self.block.len());
        ensure!(!self.block.is_empty(), "there is no block. Add [block.stone] with a material");
        ensure!(!self.biome.is_empty(), "there is no [[biome]]. Add one with name, top and under");
        for (n, b) in &self.block {
            let at = || format!("[block.{n}]");
            ensure!(n != "air" && n != "none", "{}: this name is taken, choose another one", at());
            ensure!(b.drop.is_empty() || b.drop == "none" || !b.drop.contains(' '), "{}: drop is no name", at());
            ensure!(!b.falls || b.shape == ShapeDesc::Cube, "{}: only a block with shape = \"cube\" can fall", at());
        }
        self.known("rock", &self.rock)?;
        self.known("bed", &self.bed)?;
        self.known("water", &self.water)?;
        let wet = self.block.get(&self.water).is_none_or(|b| b.shape == ShapeDesc::Liquid);
        ensure!(wet, "water = \"{}\": this block needs shape = \"liquid\"", self.water);
        for b in &self.biome {
            let at = format!("[[biome]] '{}'", b.name);
            for (k, n) in [("top", &b.top), ("under", &b.under), ("shore", &b.shore), ("far", &b.far)] {
                self.known(&format!("{at}, {k}"), n)?;
            }
            ensure!(b.wide >= 8.0, "{at}: wide is {}, it has to be at least 8 metres", b.wide);
            for t in &b.tree {
                ensure!(self.tree.contains_key(&t.kind), "{at}: there is no [tree.{}]", t.kind);
            }
            for p in &b.plant {
                self.known(&format!("{at}, plant"), &p.block)?;
            }
        }
        for o in &self.ore {
            let at = format!("[[ore]] '{}'", o.block);
            ensure!(!o.block.is_empty(), "[[ore]]: block is missing");
            self.known(&at, &o.block)?;
            self.known(&format!("{at}, in"), &o.within)?;
            ensure!((1..=64).contains(&o.size), "{at}: size is {}, allowed is 1 to 64", o.size);
            ensure!((0.0..=16.0).contains(&o.nests), "{at}: nests is {}, allowed is 0 to 16", o.nests);
        }
        for (n, t) in &self.tree {
            self.known(&format!("[tree.{n}], log"), &t.log)?;
            self.known(&format!("[tree.{n}], leaves"), &t.leaves)?;
            ensure!((0..=CROWN).contains(&t.crown), "[tree.{n}]: crown is {}, allowed is 0 to {CROWN}", t.crown);
            let [a, b] = t.tall;
            ensure!(a >= 1 && a <= b && b <= TALL, "[tree.{n}]: tall needs two numbers from 1 to {TALL}, small first");
        }
        let c = &self.cave;
        let fine = (0.0..=1.0).contains(&c.tunnels) && (0.0..=1.0).contains(&c.halls) && c.wide >= 8.0;
        ensure!(fine, "[cave]: tunnels and halls go from 0 to 1, wide is at least 8 metres");
        self.build.iter().try_for_each(|b| self.build(b).with_context(|| format!("[[build]] '{}'", b.name)))
    }
    /// Ein leerer Name ist erlaubt: Dann gilt die Vorgabe
    fn known(&self, at: &str, n: &str) -> Result<()> {
        ensure!(
            n.is_empty() || self.block.contains_key(n),
            "{at}: there is no [block.{n}]. Available: {}",
            self.block.keys().cloned().collect::<Vec<_>>().join(", ")
        );
        Ok(())
    }
    fn build(&self, b: &BuildDesc) -> Result<()> {
        ensure!(!b.layers.is_empty() && b.layers.len() <= BUILD, "layers needs 1 to {BUILD} pictures, one per layer");
        ensure!(b.every >= 48.0, "every is {}, it has to be at least 48 metres", b.every);
        for n in &b.biome {
            ensure!(self.biome.iter().any(|x| x.name == *n), "there is no [[biome]] '{n}'");
        }
        self.known("foot", &b.foot)?;
        for (k, n) in &b.key {
            ensure!(k.chars().count() == 1, "key '{k}' has to be a single character");
            ensure!(k != "." && k != " ", "key '{k}' is taken: a dot keeps what is there, a space makes air");
            self.known("key", n)?;
        }
        for (y, l) in b.layers.iter().enumerate() {
            let rows: Vec<&str> = rows(l).collect();
            ensure!(rows.len() <= BUILD, "layer {y} has {} rows, {BUILD} is the most", rows.len());
            for r in rows {
                ensure!(r.chars().count() <= BUILD, "layer {y}: a row is longer than {BUILD}");
                for c in r.chars().filter(|c| *c != '.' && *c != ' ') {
                    ensure!(b.key.contains_key(&c.to_string()), "layer {y} uses '{c}', which is missing in key");
                }
            }
        }
        Ok(())
    }
}
/// Zeilen einer Schicht. Die erste nach `"""` ist leer und zählt nicht
pub fn rows(layer: &str) -> impl Iterator<Item = &str> {
    layer.strip_prefix('\n').unwrap_or(layer).lines()
}
