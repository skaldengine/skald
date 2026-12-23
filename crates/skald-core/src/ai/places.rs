//! Kann man an einem Platz stehen, und kommt man von dort zu den anderen? Für `skald check`: Startplätze, Zonen und
//! Fahnen einer Partie, dazu `[[nav.spot]]`.
use super::Nav;
use glam::Vec3;
use skald_nav::Spot;

/// So weit, zur Seite und in der Höhe, wird nach einem freien Platz gesucht
const FAR: [f32; 2] = [12.0, 4.0];

#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub pos: Vec3,
    /// Ein Kasten, in dem irgendwo Platz sein muss. Null: genau hier
    pub size: Vec3,
    /// Wer hier ankommt, steht irgendwo in diesem Umkreis
    pub radius: f32,
    /// Leute stehen in diesem Abstand darum herum statt darauf
    pub ring: f32,
    /// So weit, zur Seite und in der Höhe, darf er neben dem Netz liegen
    pub slack: [f32; 2],
}
impl Default for Place {
    fn default() -> Self {
        Self { pos: Vec3::ZERO, size: Vec3::ZERO, radius: 0.0, ring: 0.0, slack: [0.3, 0.7] }
    }
}
/// Was an einem Platz nicht stimmt
#[derive(Clone, Debug)]
pub struct Doubt {
    pub what: String,
    /// Der nächste freie, wenn der Platz selbst das Falsche ist
    pub free: Option<Vec3>,
}
/// Netz und Stelle darauf
type On = (usize, Spot);

fn around(p: Vec3, r: f32) -> impl Iterator<Item = Vec3> {
    (0..8).map(move |k| p + glam::Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_4) * Vec3::Z * r)
}

impl Nav {
    /// Zu jedem Platz, was nicht stimmt. `together`: Alle müssen voneinander aus zu erreichen sein
    pub fn doubt(&self, all: &[Place], together: bool) -> Vec<Option<Doubt>> {
        let at: Vec<Vec<On>> = all.iter().map(|p| self.stands(p)).collect();
        // Wohin die meisten kommen, dort wird gespielt
        let reached = |a: &On| at.iter().filter(|b| b.iter().any(|b| self.joins(a, b))).count();
        let main = at.iter().flatten().max_by_key(|a| reached(a)).copied().filter(|_| together);
        let good = |s: &On| main.is_none_or(|m| self.joins(&m, s));
        let one = |(p, at): (&Place, &Vec<On>)| {
            if at.is_empty() {
                return Some(Doubt { what: self.why(p), free: self.free(p.pos, main) });
            }
            if !at.iter().any(good) {
                let what = "nobody gets from there to the other places".into();
                return Some(Doubt { what, free: self.free(p.pos, main) });
            }
            // Wie `spawns.pick`: Der gewürfelte Ort rückt auf die nächste Stelle des Netzes
            let safe = |r: f32| around(p.pos, r).all(|q| self.spot(0, q).is_none_or(|s| good(&(0, s))));
            if main.is_none() || p.radius <= 0.0 || safe(p.radius) {
                return None;
            }
            let fits = [0.75, 0.5, 0.25].map(|k| p.radius * k).into_iter().find(|r| safe(*r)).unwrap_or(0.0);
            let what = format!(
                "within its radius of {} m lies ground from where nobody gets to the other places. radius = {fits:.1} fits",
                p.radius
            );
            Some(Doubt { what, free: None })
        };
        all.iter().zip(&at).map(one).collect()
    }
    fn joins(&self, a: &On, b: &On) -> bool {
        a.0 == b.0 && self.nets[a.0].mesh.joined(a.1, b.1)
    }
    /// Alle Stellen, an denen dort jemand stehen kann
    fn stands(&self, p: &Place) -> Vec<On> {
        let grid = |k: i32| Vec3::new((k % 5 - 2) as f32 * p.size.x, 0.0, (k / 5 - 2) as f32 * p.size.z) * 0.22;
        let tries: Vec<Vec3> = if p.size != Vec3::ZERO {
            (0..25).map(|k| p.pos + grid(k)).collect()
        } else if p.ring > 0.0 {
            around(p.pos, p.ring).collect()
        } else {
            vec![p.pos]
        };
        let [wide, high] = [p.slack[0], p.slack[1].max(p.size.y)];
        let on = |(k, n): (usize, &super::Net)| -> Vec<On> {
            tries.iter().filter_map(|q| n.mesh.nearest(*q, wide, high)).map(|s| (k, s)).collect()
        };
        self.nets.iter().enumerate().map(on).find(|v| !v.is_empty()).unwrap_or_default()
    }
    fn why(&self, p: &Place) -> String {
        if p.size != Vec3::ZERO {
            return "nobody can stand anywhere in it".into();
        }
        let up = self.nets[0].mesh.nearest(p.pos, p.slack[0], FAR[1]).map_or(0.0, |s| p.pos.y - s.at.y);
        if up > 0.0 {
            return format!("it hangs {up:.1} m above the ground");
        }
        "nobody can stand there: it lies in something solid, under the ground or where there is no ground".into()
    }
    /// Die nächste Stelle, an der man stehen kann. `main`: und von der man dorthin kommt
    fn free(&self, p: Vec3, main: Option<On>) -> Option<Vec3> {
        let k = main.map_or(0, |m| m.0);
        let mesh = &self.nets[k].mesh;
        let good = |s: &Spot| main.is_none_or(|m| self.joins(&m, &(k, *s)));
        if let Some(s) = mesh.nearest(p, FAR[0], FAR[1]).filter(good) {
            return Some(s.at);
        }
        // Ganz in der Nähe liegt nur Abgeschnittenes: in Ringen nach außen
        (1..=(FAR[0] * 2.0) as i32).find_map(|r| {
            let r = r as f32 * 0.5;
            let turn = |i: i32| glam::Quat::from_rotation_y(i as f32 * std::f32::consts::TAU / 24.0) * Vec3::Z * r;
            let near = (0..24).filter_map(|i| mesh.nearest(p + turn(i), 0.5, FAR[1])).filter(good);
            near.map(|s| s.at).min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
        })
    }
}
