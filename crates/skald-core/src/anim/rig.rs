//! Skelette: welche Knochen Wirbelsäule, Arme, Beine und Stoffbahnen sind und wie sie in Ruhe liegen.
use super::{
    beast::{BeastDesc, Plan, Tree},
    side::{Helper, Springs},
};
use anyhow::{Context, Result, ensure};
use glam::{Quat, Vec3};
use skald_asset::Bone;
use skald_body::cloth::Net;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(super) struct Limb {
    pub a: usize,
    pub b: usize,
    pub c: usize,
    pub end: Option<usize>,
    pub la: f32,
    pub lb: f32,
}
/// Stoffbahnen: Spalten × Reihen von Knochen, z. B. `cape_0_0` … `cape_4_5`.
#[derive(Clone, Debug)]
pub(super) struct Sheet {
    /// `cape`, `skirt` …
    pub name: String,
    pub parent: usize,
    pub cols: usize,
    pub rows: usize,
    pub bones: Vec<usize>,
    pub closed: bool,
    pub net: Arc<Net>,
    /// Luft zwischen jedem Körperteil und diesem Stoff in Ruhe, negativ, wo er enger anliegt als der Teil dick ist
    pub snug: [f32; 10],
    /// Wie sehr jeder Punkt in Ruhe auf dem linken oder rechten Oberarm liegt. Leer, wo keiner es tut
    pub on_arm: Vec<[f32; 2]>,
}
#[derive(Clone, Debug)]
pub struct Rig {
    pub names: Vec<String>,
    pub parent: Vec<i32>,
    /// Ruhelage im Modell. Alle Knochen sind dort unverdreht.
    pub bind: Vec<Vec3>,
    pub(super) spine: [usize; 5],
    pub(super) clav: [usize; 2],
    pub(super) arm: [Limb; 2],
    pub(super) leg: [Limb; 2],
    pub(super) toe: [Option<usize>; 2],
    pub(super) sheets: Vec<Sheet>,
    /// Knochen, die starr an ihren Eltern hängen: Weder Pose noch Schritt noch Stoff bestimmen sie
    pub(super) loose: Vec<usize>,
    /// Die davon, die der Haltung folgen: Verdrehknochen, Wirbel, Finger
    pub(super) helpers: Vec<Helper>,
    /// Und die, die nachfedern (`[spring.…]`)
    pub(super) springs: Vec<Springs>,
    /// Knochen, die sich von selbst bewegen, und die starr an einem davon hängen, wenn Finger und Haare ruhen
    pub(super) core: Vec<usize>,
    pub(super) tips: Vec<(usize, usize)>,
    pub ankle: f32,
    /// Kein Mensch: Knochenketten statt Arme und Beine, der Körper folgt einer Linie (`e:body`)
    pub free: Option<Free>,
    /// Tier mit Beinen (`[beast]`)
    pub beast: Option<Arc<Plan>>,
}
/// Schlangen, Drachen, Fische: `body` ist die Wirbelsäule vom Hals zum Schwanz, `hair` weht von selbst mit.
#[derive(Clone, Debug, Default)]
pub struct Free {
    pub(super) body: Vec<usize>,
    pub(super) hair: Vec<Vec<usize>>,
}

/// Namen, Eltern und Ruhelage aller Knochen
struct Bones {
    names: Vec<String>,
    parent: Vec<i32>,
    bind: Vec<Vec3>,
}
impl Bones {
    fn new(bones: &[Bone]) -> Result<Self> {
        let mut bind = vec![Vec3::ZERO; bones.len()];
        for (i, b) in bones.iter().enumerate() {
            ensure!(b.parent < i as i32, "bone '{}': parents must come before their children", b.name);
            bind[i] = b.pos + if b.parent >= 0 { bind[b.parent as usize] } else { Vec3::ZERO };
        }
        Ok(Self {
            names: bones.iter().map(|b| b.name.clone()).collect(),
            parent: bones.iter().map(|b| b.parent).collect(),
            bind,
        })
    }
    fn find(&self, n: &str) -> Option<usize> {
        self.names.iter().position(|x| x == n)
    }
    fn need(&self, n: &str) -> Result<usize> {
        self.find(n).with_context(|| format!("the skeleton needs a bone called '{n}'"))
    }
    fn limb(&self, a: &str, b: &str, c: &str, e: &str) -> Result<Limb> {
        let (a, b, c) = (self.need(a)?, self.need(b)?, self.need(c)?);
        let long = |p: usize, q: usize| self.bind[p].distance(self.bind[q]);
        Ok(Limb { a, b, c, end: self.find(e), la: long(a, b), lb: long(b, c) })
    }
    /// Kette `name_0, name_1 …` oder `name_00, name_01 …`
    fn chain(&self, n: &str) -> Result<Vec<usize>> {
        let c: Vec<usize> = (0..)
            .map_while(|k| self.names.iter().position(|x| *x == format!("{n}_{k}") || *x == format!("{n}_{k:02}")))
            .collect();
        ensure!(c.len() > 1, "bone chain '{n}_0, {n}_1 …' is missing. Available: {:?}", self.names);
        Ok(c)
    }
    fn sheets(&self) -> Result<Vec<Sheet>> {
        let mut sheets = vec![];
        for (i, n) in self.names.iter().enumerate() {
            let Some(base) = n.strip_suffix("_0_0") else { continue };
            let cols = (0..).take_while(|c| self.find(&format!("{base}_{c}_0")).is_some()).count();
            let rows = (0..).take_while(|r| self.find(&format!("{base}_0_{r}")).is_some()).count();
            let mut bones = vec![];
            for c in 0..cols {
                for r in 0..rows {
                    bones.push(self.need(&format!("{base}_{c}_{r}"))?);
                }
            }
            let parent = self.parent[i].max(0) as usize;
            let net = Arc::new(Net::new(vec![Vec3::ZERO; 2], 1, 2, false));
            let (name, closed) = (base.to_string(), base.starts_with("skirt"));
            sheets.push(Sheet { name, parent, cols, rows, bones, closed, net, snug: [1.0; 10], on_arm: vec![] });
        }
        Ok(sheets)
    }
}

impl Rig {
    /// Skelett ohne Menschenform. Ketten heißen `name_0, name_1 …` oder `name_00, name_01 …`.
    pub fn creature(bones: &[Bone], body: &str, hair: &[String]) -> Result<Self> {
        let b = Bones::new(bones)?;
        let free = Free { body: b.chain(body)?, hair: hair.iter().map(|h| b.chain(h)).collect::<Result<_>>()? };
        Ok(Self { free: Some(free), ..Self::plain(b) }.done())
    }
    /// Skelett eines Tiers. Was Beine, Hals und Schwanz sind, findet der Plan selbst heraus.
    pub fn beast(bones: &[Bone], desc: &BeastDesc, hair: &[String]) -> Result<Self> {
        let b = Bones::new(bones)?;
        let hair = hair.iter().map(|h| b.chain(h)).collect::<Result<_>>()?;
        let plan = Plan::new(desc, &Tree { names: &b.names, parent: &b.parent, bind: &b.bind }, hair)?;
        Ok(Self { beast: Some(Arc::new(plan)), ..Self::plain(b) }.done())
    }
    /// Knochen ohne Rollen
    fn plain(b: Bones) -> Self {
        let limb = Limb { a: 0, b: 0, c: 0, end: None, la: 0.0, lb: 0.0 };
        Self {
            names: b.names,
            parent: b.parent,
            bind: b.bind,
            spine: [0; 5],
            clav: [0; 2],
            arm: [limb.clone(), limb.clone()],
            leg: [limb.clone(), limb],
            toe: [None; 2],
            sheets: vec![],
            loose: vec![],
            helpers: vec![],
            springs: vec![],
            core: vec![],
            tips: vec![],
            ankle: 0.0,
            free: None,
            beast: None,
        }
    }
    /// Menschliches Skelett
    pub fn new(bones: &[Bone]) -> Result<Self> {
        let b = Bones::new(bones)?;
        let sheets = b.sheets()?;
        Ok(Self {
            spine: [b.need("hips")?, b.need("spine")?, b.need("chest")?, b.need("neck")?, b.need("head")?],
            clav: [b.need("clav_l")?, b.need("clav_r")?],
            arm: [b.limb("arm_l", "fore_l", "hand_l", "fingers_l")?, b.limb("arm_r", "fore_r", "hand_r", "fingers_r")?],
            leg: [b.limb("leg_l", "shin_l", "foot_l", "")?, b.limb("leg_r", "shin_r", "foot_r", "")?],
            toe: [b.find("toe_l"), b.find("toe_r")],
            ankle: b.bind[b.need("foot_l")?].y,
            sheets,
            loose: vec![],
            helpers: vec![],
            springs: vec![],
            core: vec![],
            tips: vec![],
            names: b.names,
            parent: b.parent,
            bind: b.bind,
            free: None,
            beast: None,
        }
        .done())
    }
    /// Was sich ein für alle Mal ausrechnen lässt
    fn done(mut self) -> Self {
        self.loose = (0..self.bind.len()).filter(|b| !self.posed(*b)).collect();
        if self.human() {
            self.helpers = Helper::find(&self);
        }
        self.tips = Helper::tips(&self);
        self.core = (0..self.bind.len()).filter(|b| self.tips.binary_search_by_key(b, |t| t.0).is_err()).collect();
        if !self.sheets.is_empty() {
            let u = self.bind[self.spine[0]].y / 0.96;
            let body = super::cloth::body(&self, |b| (Quat::IDENTITY, self.bind[b]), u);
            self.sheets.iter_mut().for_each(|s| s.cut(&self.bind, &body));
        }
        self
    }
    /// Namen der Stoffbahnen
    pub fn cloths(&self) -> Vec<&String> {
        self.sheets.iter().map(|s| &s.name).collect()
    }
    /// Zwei Beine, zwei Arme, Namen wie bei einem Menschen
    pub fn human(&self) -> bool {
        self.free.is_none() && self.beast.is_none()
    }
    pub fn bone(&self, n: &str) -> Option<usize> {
        self.names.iter().position(|x| x == n)
    }
    /// Alles auf eine Figur von 1,80 m bezogen: Posen passen dadurch auch auf Riesen.
    pub fn unit(&self) -> f32 {
        if self.free.is_some() {
            return 1.0;
        }
        if let Some(b) = &self.beast {
            return b.h;
        }
        self.bind[self.spine[0]].y / 0.96
    }
    /// Striche von Gelenk zu Gelenk, ohne Stoff, Finger und Haare: So zeichnet der Editor den Umriss einer Haltung
    pub fn limbs(&self) -> Vec<(usize, usize)> {
        let cloth = |b: usize| self.sheets.iter().any(|s| s.bones.contains(&b));
        let shown = |b: usize| self.free.is_some() || self.posed(b) && !cloth(b);
        let above = |b: usize| usize::try_from(self.parent[b]).ok();
        let limb = |b: usize| Some((std::iter::successors(above(b), |p| above(*p)).find(|p| shown(*p))?, b));
        (0..self.bind.len()).filter(|b| shown(*b)).filter_map(limb).collect()
    }
    /// Bestimmen Pose, Schritt oder Stoff diesen Knochen? Alle anderen hängen starr an ihren Eltern.
    fn posed(&self, b: usize) -> bool {
        if let Some(p) = &self.beast {
            return p.poses(b);
        }
        let of = |l: &Limb| [Some(l.a), Some(l.b), Some(l.c), l.end].contains(&Some(b));
        self.spine.contains(&b)
            || self.clav.contains(&b)
            || self.arm.iter().chain(&self.leg).any(of)
            || self.toe.contains(&Some(b))
            || self.sheets.iter().any(|s| s.bones.contains(&b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::motion::Skeleton;

    #[test]
    fn an_outline_reaches_every_hand_and_foot() {
        let s = Skeleton::human();
        let bone =
            |i: usize| Bone { name: s.names[i].clone(), parent: s.parent[i], pos: s.offset[i], rot: Quat::IDENTITY };
        let r = Rig::new(&(0..s.len()).map(bone).collect::<Vec<_>>()).unwrap();
        let l = r.limbs();
        let above = |n: &str| l.iter().find(|x| x.1 == r.bone(n).unwrap()).map(|x| r.names[x.0].as_str());
        assert_eq!((above("hand_l"), above("shin_r"), above("hips")), (Some("fore_l"), Some("leg_r"), None));
    }
}
