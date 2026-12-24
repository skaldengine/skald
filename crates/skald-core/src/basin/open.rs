//! Das offene Meer einer Szene: Seegang aus dem Wind, der Grund darunter und das Kielwasser der Boote. Es gibt höchstens
//! eines, alle Gewässer mit dem Schlüssel `sea` zeigen seine Wellen.
use super::{Pool, Pools, Surface};
use crate::assets::Height;
use glam::{Vec2, Vec3};
use skald_render::{Sea, SeaDesc, SeaShelf, SeaView, Trail, sea_ground};
use std::sync::{Arc, Mutex};

/// So lange sieht man, wo ein Boot fuhr, in Sekunden
const LAST: f32 = 32.0;
/// Punkte je Spur und Spuren je Bild
const POINTS: usize = 32;
const TRAILS: usize = 4;
/// Langsamer zieht nichts ein Kielwasser, m/s
const SLOW: f32 = 0.6;
/// So tief gilt ein Meer, unter dem nichts ist
const DEEP: f32 = 1e4;

/// Ein Boot in Fahrt: Nummer, Ort des Hecks, Geschwindigkeit und Breite
pub struct Wake {
    pub id: u32,
    pub at: Vec2,
    pub speed: f32,
    pub wide: f32,
}
struct Track {
    id: u32,
    wide: f32,
    /// Ort und Fahrt in diesem Bild. `None`: Es fährt nicht mehr
    head: Option<[f32; 3]>,
    /// x, z, Fahrt und Zeit, das Neueste zuerst
    points: Vec<[f32; 4]>,
}
pub struct Open {
    pub sea: Sea,
    tracks: Vec<Track>,
    /// Grund um die Kamera und das Gelände, aus dem er kommt
    shelf: Mutex<Option<(Arc<Height>, SeaShelf)>>,
}
/// Wassertiefe bis zum Grund, an derselben Stelle so tief wie für die Karte
fn deep(ground: Option<&Height>, level: f32, p: Vec2) -> f32 {
    ground.map_or(DEEP, |h| level - sea_ground(p, |q| bed(h, q)))
}
/// Grund an einer Stelle des Rasters, für Spiel und Karte derselbe
fn bed(h: &Height, p: Vec2) -> f32 {
    h.under_sea(p.x, p.y).max(-DEEP)
}

impl Open {
    fn new(d: SeaDesc) -> Self {
        Self { sea: Sea::new(d), tracks: vec![], shelf: Mutex::default() }
    }
    /// Seegang zu einem ruhigen Spiegel dazu
    pub fn lift(&self, ground: Option<&Height>, p: Vec2, s: Surface) -> Surface {
        let (y, v, up) = self.sea.at(p, |q| deep(ground, s.y, q));
        let slope = s.normal / s.normal.y.max(0.1) + up / up.y.max(0.1);
        Surface { y: s.y + y, flow: s.flow + v, normal: Vec3::new(slope.x, 1.0, slope.z).normalize(), ..s }
    }
    /// Für das Bild, von `eye` aus gesehen
    fn view(&self, ground: Option<&Arc<Height>>, eye: Vec2, now: f32) -> SeaView {
        let shelf = ground.filter(|h| !h.is_none()).map(|h| self.shelf(h, eye));
        let mut near: Vec<_> = self.tracks.iter().filter_map(|t| t.trail(now)).collect();
        let far = |t: &Trail| t.points.first().map_or(0.0, |p| Vec2::new(p[0], p[1]).distance_squared(eye));
        near.sort_by(|a, b| far(a).total_cmp(&far(b)));
        near.truncate(TRAILS);
        SeaView { shelf, wakes: near, ..self.sea.view() }
    }
    fn shelf(&self, ground: &Arc<Height>, eye: Vec2) -> SeaShelf {
        let corner = SeaShelf::corner(eye);
        let mut kept = self.shelf.lock().unwrap();
        let old = kept.as_ref().filter(|k| Arc::ptr_eq(&k.0, ground)).map(|k| &k.1);
        if let Some(s) = old.filter(|s| s.corner == corner) {
            return s.clone();
        }
        let new = SeaShelf::new(corner, old, |p| bed(ground, p));
        *kept = Some((ground.clone(), new.clone()));
        new
    }
    /// Spuren der Boote fortschreiben. Springt die Zeit zurück, ist noch niemand dort gefahren
    fn trace(&mut self, boats: &[Wake], now: f32) {
        for t in &mut self.tracks {
            t.head = None;
            t.points.retain(|p| p[3] <= now && now - p[3] < LAST);
        }
        for b in boats.iter().filter(|b| b.speed > SLOW) {
            let k = self.tracks.iter().position(|t| t.id == b.id).unwrap_or_else(|| {
                self.tracks.push(Track { id: b.id, wide: b.wide, head: None, points: vec![] });
                self.tracks.len() - 1
            });
            let t = &mut self.tracks[k];
            t.head = Some([b.at.x, b.at.y, b.speed]);
            let gap = (b.speed * LAST / (POINTS - 2) as f32).max(b.wide * 0.5);
            let last = t.points.first().map(|p| Vec2::new(p[0], p[1]));
            if last.is_none_or(|l| l.distance(b.at) >= gap) {
                t.points.insert(0, [b.at.x, b.at.y, b.speed, now]);
                t.points.truncate(POINTS - 1);
            }
        }
        self.tracks.retain(|t| t.head.is_some() || !t.points.is_empty());
    }
}
impl Track {
    fn trail(&self, now: f32) -> Option<Trail> {
        let head = self.head.map(|h| [h[0], h[1], h[2], 0.0]);
        let old = self.points.iter().map(|p| [p[0], p[1], p[2], now - p[3]]);
        let points: Vec<_> = head.into_iter().chain(old).collect();
        (points.len() > 1).then_some(Trail { wide: self.wide, points })
    }
}

impl Pools {
    /// Wind ohne Böen und der Grund unter allem Wasser, vor jedem Schritt
    pub fn feel(&mut self, air: Vec2, ground: &Option<Arc<Height>>) {
        self.air = Some(air);
        // Ohne Höhenkarte ist der Boden eine Ebene auf Höhe 0
        self.ground = Some(ground.clone().unwrap_or_else(|| self.plane.clone()));
    }
    /// Hat eines der Gewässer den Schlüssel `sea`? Dasselbe Meer behält seinen Seegang
    pub(super) fn find_sea(&mut self) {
        let want = self.own().find_map(|p| p.desc.sea);
        let same = self.sea.as_ref().map(|o| o.sea.desc) == want;
        if !same {
            self.sea = want.map(|d| Box::new(Open::new(d)));
        }
        // Vom ersten Bild an so hoch, wie es der Wind will. Den gibt es noch nicht, während eine Welt entsteht
        if let (Some(o), Some(air)) = (&mut self.sea, self.air)
            && !o.sea.is_blown()
        {
            o.sea.blow(air, 0.0);
            o.sea.at_time(self.clock);
        }
    }
    /// Ein Skript bestimmt den Wind über diesem Gewässer. `false`: Es ist kein Meer
    pub fn storm(&mut self, name: &str, wind: Option<f32>, dir: Option<f32>, seconds: f32) -> bool {
        let is_sea = self.find(name).is_some_and(|p| p.desc.sea.is_some());
        let sea = self.sea.as_mut().filter(|_| is_sea);
        sea.map(|o| o.sea.call(wind, dir, seconds)).is_some()
    }
    /// Kennzeichnende Höhe der Wellen auf diesem Gewässer, wenn es ein Meer ist
    pub fn sea_height(&mut self, name: &str) -> Option<f32> {
        self.find(name)?.desc.sea?;
        self.sea.as_ref().map(|o| o.sea.start.height)
    }
    /// Boote auf dem Meer ziehen ihre Spur
    pub fn trace(&mut self, boats: &[Wake]) {
        let now = self.clock;
        self.sea.iter_mut().for_each(|o| o.trace(boats, now));
    }
    /// Kamm in der Nähe von `p`, der gerade bricht: sein Ort und der Wind darüber
    pub fn crest(&self, p: Vec2) -> Option<(Vec3, Vec2)> {
        let (o, sea) = (self.sea.as_ref()?, self.list.iter().find(|q| q.desc.sea.is_some())?);
        let (level, s) = (sea.level(), &o.sea);
        let way = s.offset(p);
        // Nur oben auf einer Welle, und nicht dort, wo sie der Grund schon klein hält
        let high = s.breaks(p) > 0.55 && way.y > s.start.height * 0.12;
        let free = high && deep(self.ground.as_deref(), level, p) > s.start.height * 2.0;
        free.then(|| (Vec3::new(p.x + way.x, level + way.y, p.y + way.z), s.wind()))
    }
    pub(super) fn sea_view(&self, eye: Vec2) -> Option<SeaView> {
        self.sea.as_ref().map(|o| o.view(self.ground.as_ref(), eye, self.clock))
    }
}
impl Pool {
    pub fn is_sea(&self) -> bool {
        self.desc.sea.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_render::{WaterDesc, WaterSet};

    fn sea(wind: f32) -> (Pools, Arc<WaterSet>) {
        let sea = Some(SeaDesc { wind: Some(wind), dir: Some(0.0), ..Default::default() });
        let set = Arc::new(WaterSet::new(&[WaterDesc { name: "sea".into(), sea, ..Default::default() }]));
        let mut p = Pools::default();
        p.feel(Vec2::ZERO, &Some(Arc::new(Height::none())));
        p.follow(&set);
        (p, set)
    }
    fn ys(p: &Pools, set: &WaterSet) -> Vec<f32> {
        (0..40).map(|k| p.at(set, Vec3::new(k as f32 * 17.0 - 300.0, 0.0, 40.0)).unwrap().1.y).collect()
    }
    #[test]
    fn a_sea_without_size_is_everywhere_and_goes_back() {
        let (mut p, set) = sea(12.0);
        p.rise(0.1, 5.0);
        let (now, kept) = (ys(&p, &set), p.keep());
        assert!(now.iter().any(|y| *y > 0.3) && now.iter().any(|y| *y < -0.3), "{now:?}");
        assert!(p.at(&set, Vec3::new(9000.0, 0.0, -9000.0)).is_some());
        assert!(p.storm("sea", Some(25.0), None, 6.0) && !p.storm("lake", None, None, 0.0));
        (0..40).for_each(|k| p.rise(0.1, 5.0 + k as f32 * 0.1));
        assert!(ys(&p, &set) != now && p.sea_height("sea").unwrap() > 4.0);
        p.go_back(&kept);
        assert_eq!(ys(&p, &set), now);
        // Ein gerufener Sturm steht im Spielstand, das Wetter nicht
        assert!(p.note().is_empty());
        assert!(p.storm("sea", Some(20.0), None, 0.0));
        p.rise(0.1, 6.0);
        let (stormy, saved) = (ys(&p, &set), p.note());
        let mut q = sea(12.0).0;
        q.recall(saved);
        q.rise(0.1, 6.0);
        assert_eq!(ys(&q, &set), stormy);
    }
    #[test]
    fn a_shallow_shore_calms_the_sea() {
        let (mut p, set) = sea(12.0);
        // Der Grund steigt nach Osten an und kommt bei x = 60 aus dem Wasser
        let hill = Height::new(65, -128.0, 4.0, (0..65 * 65).map(|k| ((k / 65) as f32 * 4.0 - 188.0) * 0.2).collect());
        p.feel(Vec2::ZERO, &Some(Arc::new(hill)));
        let (mut near, mut far) = (0.0f32, 0.0f32);
        for k in 0..60 {
            p.rise(0.5, k as f32 * 0.5);
            let y = |x: f32| p.at(&set, Vec3::new(x, 0.0, 10.0)).unwrap().1.y.abs();
            (near, far) = (near.max(y(56.0)), far.max(y(-110.0)));
        }
        assert!(near < far * 0.4 && far > 0.5, "{near} {far}");
        // Hinter dem Rand der Höhenkarte ist wieder offenes Meer, auch wo sie über dem Wasser endet
        let beyond = (0..40).map(|k| p.at(&set, Vec3::new(200.0 + k as f32 * 9.0, 0.0, 10.0)).unwrap().1.y.abs());
        assert!(beyond.fold(0.0, f32::max) > 0.4);
        let v = p.sea_view(Vec2::ZERO).unwrap();
        assert!(v.shelf.is_some() && v.wakes.is_empty());
    }
    #[test]
    fn a_boat_leaves_a_trail_that_ends() {
        let (mut p, _) = sea(6.0);
        for k in 0..400 {
            p.rise(0.1, k as f32 * 0.1);
            p.trace(&[Wake { id: 7, at: Vec2::X * k as f32 * 0.5, speed: 5.0, wide: 2.0 }]);
        }
        let t = p.sea_view(Vec2::ZERO).unwrap().wakes;
        let (first, last) = (t[0].points[0], *t[0].points.last().unwrap());
        assert!(t.len() == 1 && t[0].points.len() <= POINTS && first[0] == 199.5 && first[3] == 0.0);
        assert!((20.0..=LAST).contains(&last[3]) && last[0] < first[0] - 100.0, "{last:?}");
        p.rise(0.1, 90.0);
        p.trace(&[]);
        assert!(p.sea_view(Vec2::ZERO).unwrap().wakes.is_empty());
    }
}
