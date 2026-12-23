//! Freie Sicht: eine Kamera so weit um ihr Ziel drehen, bis nichts mehr davorsteht.
use super::space::Space;
use crate::engine::Eye;
use glam::{Quat, Vec3};

/// `own`: das Ding im Ziel, es verdeckt sich nicht selbst. Ist keine Richtung frei, gewinnt die freieste.
pub fn clear(space: &Space, eye: Eye, own: u32) -> Eye {
    let (Some(pos), Some(target)) = (eye.pos, eye.target) else { return eye };
    let arm = pos - target;
    let far = arm.length().max(0.1);
    let open = |p: Vec3| {
        let side = Vec3::Y.cross(p - target).normalize_or(Vec3::X) * far * 0.12;
        let goals = [target, target + side, target - side, target + Vec3::Y * far * 0.1];
        let free = goals.iter().filter(|g| {
            let way = p - **g;
            let d = way.length();
            // Vom Ziel zur Kamera. Was unmittelbar am Ziel liegt, gehört dazu
            let from = **g + way * 0.15;
            space.ray(from, way / d, d * 0.85, |b| b.id == own).is_none()
        });
        free.count() + space.soil(p).is_none_or(|y| p.y > y + 0.2) as usize * 2
    };
    let turns = [0.0f32, 30.0, -30.0, 60.0, -60.0, 100.0, -100.0, 140.0, -140.0, 180.0];
    let ways = [0.0f32, 0.5].iter().flat_map(|up| turns.iter().map(move |t| (*up, *t)));
    let at = |(up, turn): (f32, f32)| {
        let d = Quat::from_rotation_y(turn.to_radians()) * arm + Vec3::Y * up * far;
        target + d.normalize_or(Vec3::Y) * far
    };
    let mut best = (0, pos);
    for p in ways.map(at) {
        let n = open(p);
        if n > best.0 {
            best = (n, p);
        }
    }
    Eye { pos: Some(best.1), ..eye }
}
