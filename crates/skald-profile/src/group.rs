use crate::{Section, WAIT};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Group {
    Scripts,
    Physics,
    Animation,
    Thinking,
    Sound,
    World,
    Loading,
    Picture,
    Waiting,
    Rest,
}
pub const GROUPS: [Group; 10] = [
    Group::Scripts,
    Group::Physics,
    Group::Animation,
    Group::Thinking,
    Group::Sound,
    Group::World,
    Group::Loading,
    Group::Picture,
    Group::Waiting,
    Group::Rest,
];
impl Group {
    pub fn title(self) -> &'static str {
        match self {
            Group::Scripts => "Scripts",
            Group::Physics => "Physics",
            Group::Animation => "Animation",
            Group::Thinking => "AI",
            Group::Sound => "Sound",
            Group::World => "World",
            Group::Loading => "Loading",
            Group::Picture => "Preparing the picture",
            Group::Waiting => "Waiting for the graphics card",
            Group::Rest => "Everything else",
        }
    }
    pub fn of(name: &str) -> Option<Group> {
        Some(match name {
            "script" | "events and draw()" => Group::Scripts,
            "physics" | "cars" | "hits" | "attached" | "cloth" => Group::Physics,
            "characters" | "sprites" => Group::Animation,
            "ways" | "senses" => Group::Thinking,
            "sound" | "acoustics" => Group::Sound,
            "scene" | "streaming" | "arrivals" | "wishes" | "tidy" | "files" | "models" | "textures" => Group::Loading,
            "step" | "tree" | "2D" | "weather" | "fire" | "particles" | "decals" | "simulation" | "zones" => {
                Group::World
            }
            "draw" | "picture" | "drawing" => Group::Picture,
            "frame" | "saving" | "interface" => Group::Rest,
            n if n == WAIT => Group::Waiting,
            _ => return None,
        })
    }
}
pub fn sorted(sections: &[Section]) -> impl Iterator<Item = (Group, &Section)> {
    let mut way: Vec<Group> = vec![];
    sections.iter().map(move |s| {
        way.truncate(s.depth as usize);
        let above = way.last().copied().unwrap_or(Group::Rest);
        let own = match Group::of(s.name) {
            Some(g @ (Group::Waiting | Group::Loading)) => g,
            Some(g) if above != Group::Picture => g,
            _ => above,
        };
        way.push(own);
        (own, s)
    })
}
pub fn shares(sections: &[Section]) -> [(Group, f32); 10] {
    let mut all = GROUPS.map(|g| (g, 0.0));
    for (g, s) in sorted(sections) {
        all[g as usize].1 += s.own_ms;
    }
    all
}
