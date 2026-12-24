//! Bauplan eines Tiers: Knochen nach Rollen, Maße der Beine, Tempo der Gangarten. Entsteht einmal beim Laden.
use super::{
    desc::{BeastDesc, Kind, SeatDesc, WingsDesc},
    find::{Found, FoundLeg, Tree},
};
use anyhow::{Context, Result, ensure};
use glam::Vec3;

#[derive(Clone, Debug)]
pub struct Leg {
    pub girdle: Option<usize>,
    /// Knochen des Rumpfs, an dem es hängt
    pub hold: usize,
    /// Zwei oder drei Knochen, ohne Fuß
    pub bones: Vec<usize>,
    pub foot: usize,
    pub len: Vec<f32>,
    /// Achse, um die sich seine Gelenke beugen, in Ruhe
    pub hinge: Vec3,
    /// Wo die Sohle in Ruhe den Boden berührt
    pub home: Vec3,
    /// Reihe von vorne, 0 = vorderste
    pub row: usize,
    pub right: bool,
    /// Länge fast gestreckt und in Ruhe, Hüfte bis Fußgelenk. Ganz durchgedrückt wird kein Bein
    pub reach: f32,
    pub rest: f32,
}
#[derive(Clone, Debug)]
pub struct Plan {
    pub kind: Kind,
    /// Vom Becken zur Brust, dazu die Lage jedes Knochens: −0.5 hinten bis 0.5 vorne
    pub spine: Vec<usize>,
    pub along: Vec<f32>,
    pub neck: Vec<usize>,
    pub head: Option<usize>,
    pub jaw: Option<usize>,
    pub ears: Vec<usize>,
    pub tail: Vec<usize>,
    pub hair: Vec<Vec<usize>>,
    pub legs: Vec<Leg>,
    pub rows: usize,
    /// Mittlere Hüfthöhe: das Maß für Tempo, Schritte und Posen
    pub h: f32,
    /// z der vordersten und der hintersten Beinreihe
    pub ends: [f32; 2],
    /// Knochen, der beim Atmen weiter wird
    pub ribs: usize,
    /// m/s bei Größe 1, ab denen Trab, Kanter und Galopp beginnen
    pub paces: [f32; 3],
    pub flex: f32,
    pub carry: [f32; 2],
    pub tail_lift: f32,
    pub long: f32,
    pub seat: Option<(usize, SeatDesc)>,
    /// Enden der Zügel: links, rechts
    pub reins: Option<[usize; 2]>,
    /// Von der Sohle bis zum Wasserspiegel, wenn es schwimmt, Meter bei Größe 1. 0 = schwimmt nicht
    pub swim: f32,
    pub wings: Option<Span>,
    /// So weit vor und hinter der Hüfte kann ein Fuß stehen, ohne dass der Leib tief absinkt, in Hüfthöhen
    pub sweep: f32,
}

/// Flügel: je Seite die Knochen von der Schulter zur Spitze
#[derive(Clone, Debug)]
pub struct Span {
    pub sides: [Vec<usize>; 2],
    /// Grad, um die jeder am Boden gegen den davor klappt
    pub fold: Vec<f32>,
    /// Schläge je Sekunde bei Größe 1
    pub beat: f32,
}
impl Span {
    fn new(d: &WingsDesc, t: &Tree) -> Result<Self> {
        let bone = |n: &String| {
            let b = t.names.iter().position(|x| x == n);
            b.with_context(|| format!("[beast.wings] names bone '{n}', which does not exist"))
        };
        let side = |v: &Vec<String>| v.iter().map(bone).collect::<Result<Vec<_>>>();
        let sides = [side(&d.left)?, side(&d.right)?];
        // Die Spitze liegt jenseits des letzten Knochens
        let (a, b) = (t.bind[sides[0][0]], t.bind[*sides[0].last().unwrap()]);
        let long = (a.distance(b) * 1.4).max(0.1);
        Ok(Self { sides, fold: d.fold.clone(), beat: d.beat.unwrap_or(1.9 / long.sqrt()) })
    }
}

/// Ketten und Beine aus der Datei gehen vor, der Rest kommt aus dem Skelett
fn merge(d: &BeastDesc, t: &Tree) -> Result<Found> {
    let bone = |n: &String| {
        t.names.iter().position(|x| x == n).with_context(|| format!("[beast] names bone '{n}', which does not exist"))
    };
    let list = |v: &Vec<String>| v.iter().map(bone).collect::<Result<Vec<_>>>();
    let mut f = if d.legs.is_empty() || d.spine.is_empty() { t.find()? } else { Found::default() };
    if !d.legs.is_empty() {
        let leg = |l: &super::desc::LegDesc| -> Result<FoundLeg> {
            Ok(FoundLeg { girdle: l.girdle.as_ref().map(bone).transpose()?, bones: list(&l.bones)? })
        };
        f.legs = d.legs.iter().map(leg).collect::<Result<_>>()?;
    }
    for (from, to) in [(&d.spine, &mut f.spine), (&d.neck, &mut f.neck), (&d.ears, &mut f.ears), (&d.tail, &mut f.tail)]
    {
        if !from.is_empty() {
            *to = list(from)?;
        }
    }
    f.head = d.head.as_ref().map(bone).transpose()?.or(f.head);
    f.jaw = d.jaw.as_ref().map(bone).transpose()?.or(f.jaw);
    Ok(f)
}

/// Tempo der Gangarten: was in der Datei steht, sonst das übliche. Läge das nicht dazwischen, etwa bei einem Tier, das
/// erst spät trabt, rückt es im selben Verhältnis nach
fn ascending(own: [Option<f32>; 3], base: [f32; 3]) -> [f32; 3] {
    let mut v = [0, 1, 2].map(|k| own[k].unwrap_or(base[k]));
    if let [Some(a), None, Some(b)] = own
        && !(a < v[1] && v[1] < b)
    {
        v[1] = (a * b).sqrt();
    }
    for k in [1, 0] {
        if own[k].is_none() && v[k] >= v[k + 1] {
            v[k] = v[k + 1] * base[k] / base[k + 1];
        }
    }
    for k in [1, 2] {
        if own[k].is_none() && v[k] <= v[k - 1] {
            v[k] = v[k - 1] * base[k] / base[k - 1];
        }
    }
    v
}

impl Leg {
    fn new(l: &FoundLeg, t: &Tree) -> Result<Self> {
        ensure!(
            (3..=4).contains(&l.bones.len()),
            "[beast]: a leg needs 2 or 3 bones and a foot, got {}",
            l.bones.len()
        );
        let p: Vec<Vec3> = l.bones.iter().map(|b| t.bind[*b]).collect();
        let foot = *l.bones.last().unwrap();
        let (hip, end) = (p[0], *p.last().unwrap());
        // Ebene, in der das Bein geknickt ist. Vierbeiner beugen um die Querachse, Spinnen um die Tangente.
        let fold: Vec3 = p[1..p.len() - 1].iter().map(|k| (end - hip).cross(*k - hip)).map(|n| n * n.x.signum()).sum();
        let n = fold.normalize_or(Vec3::X);
        let hinge = if n.x.abs() > 0.8 { Vec3::X } else { n };
        let hold = t.parent[l.girdle.unwrap_or(l.bones[0])];
        ensure!(hold >= 0, "[beast]: leg bone '{}' has no parent", t.names[l.bones[0]]);
        let len: Vec<f32> = p.windows(2).map(|w| w[0].distance(w[1])).collect();
        Ok(Self {
            girdle: l.girdle,
            hold: hold as usize,
            bones: l.bones[..l.bones.len() - 1].to_vec(),
            foot,
            reach: (len[0] + len[1]) * 0.955 + len.get(2).copied().unwrap_or(0.0) * 0.998,
            rest: hip.distance(end),
            len,
            hinge,
            home: end.with_y(0.0),
            row: 0,
            right: end.x > 0.0,
        })
    }
}

impl Plan {
    pub fn new(d: &BeastDesc, t: &Tree, hair: Vec<Vec<usize>>) -> Result<Self> {
        d.check()?;
        let f = merge(d, t)?;
        ensure!(f.spine.len() > 1, "[beast]: the spine needs at least two bones, from the hips to the chest");
        let mut legs = f.legs.iter().map(|l| Leg::new(l, t)).collect::<Result<Vec<_>>>()?;
        // Reihen von vorne nach hinten
        legs.sort_by(|a, b| t.bind[a.bones[0]].z.total_cmp(&t.bind[b.bones[0]].z));
        let mut rows = 0;
        for k in (0..legs.len()).step_by(2) {
            let end = (k + 2).min(legs.len());
            legs[k..end].sort_by(|a, b| a.home.x.total_cmp(&b.home.x));
            legs[k..end].iter_mut().for_each(|l| l.row = rows);
            rows += 1;
        }
        let row_z = |r: usize| {
            let (z, n) = legs.iter().filter(|l| l.row == r).fold((0.0, 0.0), |a, l| (a.0 + l.home.z, a.1 + 1.0));
            z / n
        };
        let mut ends = [row_z(0), row_z(rows - 1)];
        let h = legs.iter().map(|l| t.bind[l.bones[0]].y).sum::<f32>() / legs.len() as f32;
        ensure!(h > 0.01, "[beast]: the legs are not above the ground (y = 0)");
        let (a, b) = (t.bind[f.spine[0]].z, t.bind[*f.spine.last().unwrap()].z);
        if ends[1] - ends[0] < 0.1 * h {
            // Zweibeiner: der Leib selbst gibt vorne und hinten vor
            let half = ((a - b).abs() * 0.5).max(0.1 * h);
            ends = [ends[0] - half, ends[1] + half];
        }
        let along = f.spine.iter().map(|s| ((a - t.bind[*s].z) / (a - b).max(1e-3) - 0.5).clamp(-0.5, 0.5)).collect();
        // Froude-Zahl: Tiere wechseln die Gangart alle beim selben Verhältnis von Tempo zu Beinlänge (Alexander)
        let u = (9.81 * h).sqrt();
        let base = match d.kind {
            Kind::Horse => [0.62, 1.35, 2.35],
            Kind::Cat => [0.75, 1.5, 2.2],
            _ => [0.70, 1.50, 2.30],
        };
        let paces = ascending([d.trot, d.canter, d.gallop], base.map(|b| b * u));
        let named = |n: &String| {
            let b = t.names.iter().position(|x| x == n);
            b.with_context(|| format!("[beast.seat] names bone '{n}', which does not exist"))
        };
        let seat = d.seat.as_ref().map(|s| named(&s.bone).map(|b| (b, s.clone()))).transpose()?;
        let reins = seat.as_ref().and_then(|(_, s)| s.reins.as_ref());
        let reins = reins.map(|[l, r]| -> Result<_> { Ok([named(l)?, named(r)?]) }).transpose()?;
        let sweep = legs.iter().map(|l| {
            let (hip, foot) = (t.bind[l.bones[0]], t.bind[l.foot]);
            let (y, off) = (hip.y - foot.y - 0.08 * h, (hip - foot).with_y(0.0).length());
            // Beine, die seitlich abstehen, schwingen quer dazu
            let off = if l.hinge == Vec3::X { off } else { 0.3 * off };
            (((l.reach * l.reach - y * y).max(0.0).sqrt() - off) / h).max(0.16)
        });
        let sweep = sweep.fold(f32::MAX, f32::min);
        let deep = match d.kind {
            Kind::Horse => 1.32,
            Kind::Dog | Kind::Cat => 1.2,
            Kind::Insect | Kind::Bird => 0.0,
        };
        let wings = d.wings.as_ref().map(|w| Span::new(w, t)).transpose()?;
        let ribs = f.spine[f.spine.len() - 1 - (f.spine.len() > 2) as usize];
        Ok(Self {
            kind: d.kind,
            along,
            neck: f.neck,
            head: f.head,
            jaw: f.jaw,
            ears: f.ears,
            tail: f.tail,
            hair,
            rows,
            h,
            ends,
            ribs,
            paces,
            flex: d.flex,
            carry: d.carry,
            tail_lift: d.tail_lift,
            long: if d.long > 0.0 { d.long } else { (ends[1] - ends[0]) * 0.5 },
            seat,
            reins,
            swim: d.swim.unwrap_or(deep) * h,
            wings,
            sweep,
            spine: f.spine,
            legs,
        })
    }
    /// Stellt der Gang diesen Knochen? Alle anderen hängen starr an ihren Eltern
    pub fn poses(&self, b: usize) -> bool {
        let lists = [&self.spine, &self.neck, &self.ears, &self.tail];
        lists.iter().any(|l| l.contains(&b))
            || self.hair.iter().any(|l| l.contains(&b))
            || self.legs.iter().any(|l| l.bones.contains(&b) || l.foot == b || l.girdle == Some(b))
            || self.wings.iter().flat_map(|w| &w.sides).any(|l| l.contains(&b))
            || [self.head, self.jaw].contains(&Some(b))
    }
    /// Mitte zwischen den Beinreihen in Ruhe, in Hüfthöhe
    pub fn middle(&self) -> Vec3 {
        Vec3::new(0.0, self.h, (self.ends[0] + self.ends[1]) * 0.5)
    }
    pub fn span(&self) -> f32 {
        self.ends[1] - self.ends[0]
    }
    /// −1 = an der hintersten Reihe, 1 = an der vordersten
    pub fn place(&self, z: f32) -> f32 {
        1.0 - 2.0 * (z - self.ends[0]) / self.span().max(1e-3)
    }
}

#[cfg(test)]
mod tests {
    use super::ascending;
    #[test]
    fn paces_that_are_missing_follow_those_that_are_given() {
        let base = [2.0, 4.0, 6.0];
        assert_eq!(ascending([None; 3], base), base);
        assert_eq!(ascending([Some(3.0), None, None], base), [3.0, 4.0, 6.0]);
        for own in
            [[Some(8.0), None, None], [None, None, Some(1.5)], [None, Some(9.0), None], [Some(5.0), None, Some(8.0)]]
        {
            let v = ascending(own, base);
            assert!(0.0 < v[0] && v[0] < v[1] && v[1] < v[2], "{own:?} {v:?}");
            assert!((0..3).all(|k| own[k].is_none_or(|o| o == v[k])), "{own:?} {v:?}");
        }
    }
}
