//! Die passende Animation finden. Jede bekommt Strafpunkte für alles, worin sie vom Gewünschten abweicht; 1 ist eine
//! Abweichung, die man deutlich sieht.
use super::{
    super::{clip::Clip, motion::wrap_rad},
    MIRRORED, Shape, Stance,
};
use glam::Vec3;
use std::sync::Arc;

/// Ein Stoß gegen den Körper
#[derive(Clone, Copy, Debug)]
pub struct Push {
    /// Wohin, auf dem Boden, Länge 1
    pub dir: Vec3,
    /// Wo er trifft, von der Stelle der Figur am Boden aus
    pub at: Option<Vec3>,
    /// So schnell würde der ganze Körper davon, m/s
    pub speed: f32,
}
/// Was die Bewegung leisten soll. Alles in Figurachsen und auf 1,80 m bezogen, Winkel im Bogenmaß
#[derive(Clone, Debug, Default)]
pub struct Want<'a> {
    pub way: Option<Vec3>,
    /// Drehung bis zum Ende
    pub yaw: Option<f32>,
    pub push: Option<Push>,
    /// So hoch steigt sie bis zum Ende und dazwischen
    pub rise: Option<f32>,
    pub top: Option<f32>,
    /// Dieses Ereignis muss vorkommen, der Weg gilt bis dahin
    pub until: Option<&'a str>,
    /// Haltung jetzt
    pub now: Option<Stance>,
    /// Was sie zuletzt gespielt hat: Zweimal dasselbe hintereinander fällt auf
    pub last: Option<&'a str>,
}
#[derive(Clone, Debug)]
pub struct Pick {
    pub clip: Arc<Clip>,
    /// Hier einsteigen, Sekunden
    pub start: f32,
    pub cost: f32,
}

fn sq(x: f32) -> f32 {
    x * x
}
/// Unterschied zweier Wege: Richtung zählt mehr als Länge, denn die lässt sich dehnen
fn ways(want: Vec3, have: Vec3) -> f32 {
    let (a, b) = (want.with_y(0.0), have.with_y(0.0));
    let (la, lb) = (a.length(), b.length());
    if la < 0.05 {
        return sq(lb / 0.6);
    }
    if lb < 0.1 {
        return 9.0;
    }
    sq(a.angle_between(b) / 0.6) + sq((la / lb).ln() / 0.6)
}
fn pushes(p: &Push, s: &Shape) -> f32 {
    let far = s.push.with_y(0.0).length();
    let mut c = if far < 0.03 { 8.0 } else { sq(p.dir.angle_between(s.push.with_y(0.0)) / 0.6) };
    // Ein leichter Stoß bewegt die Brust eine Handbreit, ein schwerer einen halben Meter
    c += 0.4 * sq((far.max(0.03) / (0.1 + 0.3 * p.speed).min(0.8)).ln() / 0.8);
    if let Some(at) = p.at {
        // Neben der Mitte getroffen, dreht er mit; hoch getroffen, geht der Kopf mit, tief getroffen, klappt er ein
        let turn = ((at.z * p.dir.x - at.x * p.dir.z) / 0.2).clamp(-1.0, 1.0) * 0.5;
        let bow = ((at.y - 1.15) * 0.9).clamp(-0.2, 0.3);
        c += soft(0.6 * sq((s.twist - turn) / 0.5)) + soft(sq((s.head.dot(p.dir) - bow) / 0.2));
    }
    c
}
/// Punkte einer Animation und der beste Einstieg. `None`: Ihr fehlt das verlangte Ereignis
fn weigh(c: &Clip, s: &Shape, w: &Want) -> Option<(f32, f32)> {
    let until = match w.until {
        Some(n) => c.events.iter().find(|e| e.name == n)?.t,
        None => c.len,
    };
    let mut cost = 0.0;
    let end = if w.until.is_some() { c.travel(0.0, until) } else { s.way };
    cost += w.way.map_or(0.0, |v| ways(v, end.pos));
    cost += w.yaw.map_or(0.0, |y| sq(wrap_rad(y - end.yaw) / 0.7));
    cost += w.push.as_ref().map_or(0.0, |p| pushes(p, s));
    cost += w.rise.map_or(0.0, |r| sq((r - s.rise) / 0.35));
    cost += w.top.map_or(0.0, |t| sq((t - s.top) / 0.3));
    cost += if w.last == Some(c.name.as_str()) { 0.6 } else { 0.0 };
    // Bei Gleichstand das Original, nicht sein Spiegelbild
    cost += if c.name.ends_with(MIRRORED) { 0.05 } else { 0.0 };
    let enter = |(t, s): &(f32, Stance)| (0.6 * t + w.now.as_ref().map_or(0.0, |n| soft(n.apart(s))), *t);
    let door = s.doors.iter().filter(|d| d.0 < until).map(enter).min_by(|a, b| a.0.total_cmp(&b.0));
    let (more, start) = door.unwrap_or((0.0, 0.0));
    Some((cost + more, start))
}
/// Höchstens 3. Eine Haltung, die nicht passt, stört, aber der Weg und der Stoß gehen vor: Wer aus dem Stand losspringt,
/// hat im ersten Bild immer ein anderes Tempo als vorher, und wen es umreißt, dessen Kopf kommt nie nach
fn soft(cost: f32) -> f32 {
    cost / (1.0 + cost / 3.0)
}
/// Alle, die infrage kommen, die beste zuerst
pub fn choose(all: Vec<Arc<Clip>>, w: &Want, human: bool) -> Vec<Pick> {
    let mut out: Vec<Pick> = all
        .into_iter()
        .filter_map(|clip| {
            let (cost, start) = weigh(&clip, &clip.shape(human), w)?;
            Some(Pick { clip, start, cost })
        })
        .collect();
    out.sort_by(|a, b| a.cost.total_cmp(&b.cost).then_with(|| a.clip.name.cmp(&b.clip.name)));
    out
}
