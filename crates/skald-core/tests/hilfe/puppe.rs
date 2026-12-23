//! Eine kleine Figur aus Teilen an Knochen, samt ihrem Bild: acht mal acht rote Punkte.
use skald_core::{assets::Assets, script::Game};

const DOLL: &str = r#"
[bone.body]
at = [0, 4]
to = [0, 8]
[bone.arm]
on = "body"
at = [0, 8]
to = [4, 8]
[bone.leg]
on = "body"
at = [0, 4]
to = [0, 0]
[part.body]
rect = [0, 0, 4, 4]
[part.arm]
rect = [4, 0, 4, 4]
[part.leg]
rect = [0, 4, 4, 4]
[part.glove]
bone = "arm"
rect = [4, 4, 4, 4]
hidden = true
[reach.aim]
bones = ["leg"]
[motion.idle]
secs = 1
[motion.walk]
secs = 0.8
turn.leg = [[0, -20], [0.4, 20]]
[motion.fall]
secs = 0.3
once = true
turn.body = [[0, 0], [0.3, 90]]
[motion.breathe]
over = true
secs = 0.5
grow.body = [[0, 1, 1], [0.25, 1.1, 1]]
"#;
const RED: [u8; 79] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 8, 0, 0, 0, 8, 8, 6, 0, 0, 0, 196, 15, 190,
    139, 0, 0, 0, 22, 73, 68, 65, 84, 120, 218, 99, 60, 17, 96, 243, 159, 1, 15, 96, 98, 32, 0, 134, 135, 2, 0, 104,
    230, 2, 99, 194, 119, 130, 76, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];
/// Die Figur `doll` in den Ordner dieses Spiels legen
pub fn doll(a: &Assets) {
    let folder = a.game.join("sprites");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("doll.toml"), DOLL).unwrap();
    std::fs::write(folder.join("doll.png"), RED).unwrap();
}
/// Was ein Skript an der Figur dieses Namens geändert hat, und welche Bewegung läuft
pub fn state(g: &Game, name: &str) -> String {
    let w = g.world.borrow();
    let s = w.get(w.find(name).unwrap()).unwrap().sprite.as_ref().unwrap();
    let mut m = s.bones();
    // Auf der Leitung ist es auf Zentimeter gerundet
    m.reach.values_mut().for_each(|p| *p = p.map(|v| (v * 20.0).round() / 20.0));
    let part: Vec<_> = m.part.iter().map(|(a, b)| format!("{a}={b}")).collect();
    let reach: Vec<_> = m.reach.iter().map(|(a, p)| format!("{a}={},{}", p[0], p[1])).collect();
    let turn: Vec<_> = m.turn.iter().map(|(a, d)| format!("{a}={}", d.round())).collect();
    [s.clip(), &turn.join(" "), &reach.join(" "), &part.join(" "), &m.over].join(" | ")
}
