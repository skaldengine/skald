use super::{Action, Actions, Bits, Input, actions::ALWAYS};
use glam::Vec2;
use std::collections::BTreeSet;

pub const BUTTONS: usize = 6;
const USUAL: [&str; 4] = ["jump", "attack", "dodge", "use"];
const WAYS: [&str; 4] = ["left", "right", "up", "down"];
const REST: f32 = 0.15;
const TILT: f32 = 0.5;

impl Action {
    pub fn on_button(&self, lang: &str) -> &str {
        self.touch.as_ref().unwrap_or(&self.label).get(lang)
    }
    fn is_played(&self) -> bool {
        !self.off && !self.fixed && !["scene", "menu"].contains(&&self.group[..])
    }
}
impl Actions {
    pub fn buttons(&self) -> Vec<&Action> {
        let own = |a: &&Action| a.touch.is_some() || a.rank > 0 && a.is_played();
        let all = || self.list.iter().filter(|a| !ALWAYS.contains(&&a.name[..]));
        if !self.list.iter().any(|a| a.touch.is_some()) && !all().any(|a| own(&a)) {
            return USUAL.iter().filter_map(|n| self.get(n)).filter(|a| !a.off).collect();
        }
        let mut out: Vec<_> = all().filter(own).filter(|a| a.touch.as_ref().is_none_or(|t| !t.is_empty())).collect();
        out.sort_by_key(|a| a.rank);
        out.truncate(BUTTONS);
        out
    }
    pub fn has_stick(&self) -> bool {
        WAYS.iter().filter_map(|n| self.get(n)).any(|a| a.touch.as_ref().is_none_or(|t| !t.is_empty()))
    }
}

#[derive(Default)]
pub struct Touch {
    pub on: bool,
    held: BTreeSet<String>,
    taps: BTreeSet<String>,
    stick: Vec2,
}
impl Touch {
    pub fn press(&mut self, action: &str, down: bool) {
        if down {
            self.taps.insert(action.into());
            self.held.insert(action.into());
        } else {
            self.held.remove(action);
        }
    }
    pub fn lean(&mut self, to: Vec2) {
        let far = to.is_finite() && to.length() > REST;
        self.stick = if far { to.clamp_length_max(1.0) } else { Vec2::ZERO };
    }
    pub fn let_go(&mut self) {
        *self = Self { on: self.on, ..Default::default() };
    }
    pub fn fill(&mut self, i: &mut Input, acts: &Actions) {
        let (taps, [x, y]) = (std::mem::take(&mut self.taps), self.stick.to_array());
        let leans = |n: &str| WAYS.iter().zip([-x, x, y, -y]).any(|(w, by)| *w == n && by > TILT);
        for (k, a) in acts.list.iter().enumerate() {
            if self.held.contains(&a.name) || taps.contains(&a.name) || leans(&a.name) {
                i.down |= (1 as Bits) << k;
                if let Some(p) = acts.pull(&a.name) {
                    i.pull[p] = 1.0;
                }
            }
        }
        i.touch = self.on;
        if self.stick != Vec2::ZERO {
            i.mv = self.stick;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn names(text: &str) -> Vec<String> {
        let acts = Actions::with(text).unwrap();
        acts.buttons().iter().map(|a| a.on_button("en").to_string()).collect()
    }
    #[test]
    fn the_actions_of_the_game_get_buttons_in_their_order() {
        assert_eq!(names(""), ["Jump", "Light attack", "Dodge", "Interact"]);
        let jump = "[[action]]\nname = 'jump'\nkeys = ['Space']\ntouch = 'Leap'\n";
        let dodge = "[[action]]\nname = 'dodge'\nkeys = ['KeyK']\n";
        assert_eq!(names(&format!("{jump}{dodge}")), ["Leap", "Dodge"]);
        assert_eq!(names(&format!("{dodge}{jump}[[action]]\nname = 'pause'\nkeys = ['KeyO']")), ["Dodge", "Leap"]);
        assert_eq!(names(&format!("{jump}[[action]]\nname = 'use'\ntouch = ''")), ["Leap"]);
        let many: String = (0..9).map(|k| format!("[[action]]\nname = 'a{k}'\n")).collect();
        assert_eq!(names(&many).len(), BUTTONS);
    }
    #[test]
    fn a_game_without_walking_has_no_stick() {
        let way = |n: &str| format!("[[action]]\nname = '{n}'\ntouch = ''\n");
        let of = |all: &[&str]| Actions::with(&all.iter().map(|n| way(n)).collect::<String>()).unwrap();
        assert!(of(&[]).has_stick() && of(&["up", "down"]).has_stick() && !of(&WAYS).has_stick());
        assert!(of(&WAYS).buttons().is_empty());
    }
    #[test]
    fn thumbs_walk_and_press() {
        let acts = Actions::builtin();
        let bit = |n: &str| acts.bit(n).unwrap();
        let mut t = Touch { on: true, ..Default::default() };
        let mut now = |t: &mut Touch| {
            let mut i = Input::default();
            t.fill(&mut i, &acts);
            i
        };
        t.press("jump", true);
        t.press("jump", false);
        t.lean(Vec2::new(3.0, 0.0));
        let i = now(&mut t);
        assert_eq!((i.mv, i.down, i.touch), (Vec2::X, bit("jump") | bit("right"), true));
        t.lean(Vec2::new(0.3, 0.05));
        t.press("sprint", true);
        let i = now(&mut t);
        assert_eq!((i.mv, i.down), (Vec2::new(0.3, 0.05), bit("sprint")));
        t.lean(Vec2::new(0.1, 0.0));
        assert_eq!(now(&mut t).mv, Vec2::ZERO);
        t.lean(Vec2::new(f32::NAN, 1.0));
        t.let_go();
        assert_eq!(now(&mut t), Input { touch: true, ..Default::default() });
    }
}
