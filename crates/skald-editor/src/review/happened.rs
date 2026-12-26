use super::{Pending, Proposals, Stand, card::short};
use crate::{Editor, buttons::object, select::Selection};
use skald_edit::{
    Foreign, Project,
    actions::{Author, Review},
};
use std::collections::BTreeMap;

const APART: usize = 3;
const NAMED: usize = 3;

pub(super) struct At {
    step: u64,
    picked: u64,
    way: Review,
    stands: BTreeMap<u32, Stand>,
}

impl Editor {
    pub fn catch_up(&mut self) {
        let (p, select) = (&self.docs.p, &self.select);
        let Pending { news, ways, proposals, .. } = &mut self.review;
        let now = At {
            step: p.newest_step(),
            picked: select.revision(),
            way: ways.now.review,
            stands: proposals.stands().collect(),
        };
        let Some(was) = news.at.replace(now) else { return };
        let me = Author::human();
        for (by, text, what) in steps(p, was.step) {
            news.add(&by, &text, what);
        }
        if select.revision() != was.picked && !select.is_empty() {
            news.add(&me, &format!("selected {}", names(p, select)), vec![]);
        }
        if ways.now.review != was.way {
            news.add(&me, says(ways.now.review), vec![]);
        }
        for text in answers(proposals, &was.stands) {
            news.add(&me, &text, vec![]);
        }
    }
    pub fn picked_by(&mut self, by: &Author) {
        let text = format!("selected {}", names(&self.docs.p, &self.select));
        self.review.news.add(by, &text, vec![]);
        if let Some(at) = &mut self.review.news.at {
            at.picked = self.select.revision();
        }
    }
    pub(crate) fn went(&mut self, by: &Author, forward: bool, steps: &[u64], label: &str) {
        let what: Vec<Foreign> = steps.iter().flat_map(|nr| self.docs.p.foreign_of(*nr)).collect();
        let text = match (steps.len(), forward) {
            (0, _) => return,
            (1, false) => format!("took back '{label}'"),
            (1, true) => format!("did '{label}' again"),
            (n, false) => format!("went back {n} steps, to before '{label}'"),
            (n, true) => format!("went {n} steps forward, up to '{label}'"),
        };
        self.review.news.add(by, &text, what);
    }
    pub(super) fn accepted(&mut self, all: &[Foreign], key: Option<&str>) {
        let text = match all {
            [] => return,
            [one] => format!("accepted {} {}", name(&self.docs.p, one), key.unwrap_or_default()),
            _ => format!("accepted {} changes", all.len()),
        };
        self.review.news.add(&Author::human(), text.trim_end(), vec![]);
    }
}
pub(super) fn steps(p: &Project, since: u64) -> Vec<(Author, String, Vec<Foreign>)> {
    let mut out = vec![];
    let (labels, _) = p.steps();
    for ((nr, by), (label, _)) in p.step_ids().into_iter().zip(p.authors()).zip(labels) {
        if nr <= since {
            continue;
        }
        let what = p.foreign_of(nr);
        if what.is_empty() || what.len() > APART {
            let more = if what.is_empty() { String::new() } else { format!(", {} places", what.len()) };
            out.push((by, format!("{label}{more}"), what));
        } else {
            out.extend(what.into_iter().map(|f| (by.clone(), line(p, &f), vec![f])));
        }
    }
    out
}
fn line(p: &Project, f: &Foreign) -> String {
    let name = name(p, f);
    if f.added() {
        return format!("{name} added");
    }
    if f.removed() {
        return format!("{name} deleted");
    }
    let keys = f.keys();
    let mut all: Vec<String> =
        keys.iter().take(NAMED).map(|(key, was, is)| format!("{key} {} → {}", short(was), short(is))).collect();
    if keys.len() > NAMED {
        all.push(format!("{} more values", keys.len() - NAMED));
    }
    format!("{name} {}", all.join(", "))
}
fn name(p: &Project, f: &Foreign) -> String {
    let in_scene = f.file.starts_with("scenes/");
    if let Some(name) = object::named(p, f.thing.into()).filter(|_| in_scene) {
        return name;
    }
    match f.name().unwrap_or_else(|| f.key.clone()) {
        name if name.is_empty() => f.file.clone(),
        name if in_scene => name,
        name => format!("{name} in {}", f.file),
    }
}
fn names(p: &Project, select: &Selection) -> String {
    let all = select.items();
    let some: Vec<String> = all.iter().take(NAMED).filter_map(|i| object::named(p, *i)).collect();
    let rest = all.len() - some.len();
    match (some.is_empty(), rest) {
        (true, n) => format!("{n} things without a name"),
        (_, 0) => some.join(", "),
        (_, n) => format!("{} and {n} more", some.join(", ")),
    }
}
fn says(way: Review) -> &'static str {
    match way {
        Review::After => "changes of agents now count at once and are looked at afterwards",
        Review::Ask => "agents now ask before every change",
        Review::Off => "changes of agents now count at once, no review",
    }
}
fn answers(now: &Proposals, was: &BTreeMap<u32, Stand>) -> Vec<String> {
    let changed = now.stands().filter(|(nr, stand)| was.get(nr).unwrap_or(&Stand::Waiting) != stand);
    let word = |stand: Stand| match stand {
        Stand::Waiting => "still thinks about",
        Stand::Accepted => "accepted",
        Stand::Rejected => "refused",
    };
    changed.map(|(nr, stand)| format!("{} proposal p{nr}", word(stand))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::news::News;
    use skald_edit::{
        Value,
        actions::{Args, Change},
        json,
    };
    use std::collections::HashSet;

    const SCENE: &str = "[[object]]\nname = \"lamp\"\npos = [0, 0, 0]\nlight.power = 6\nlight.range = 3\n\n\
                         [[object]]\nname = \"bench\"\npos = [4, 0, 0]\n";

    struct Two {
        dir: std::path::PathBuf,
        p: Project,
        news: News,
        step: u64,
    }
    impl Two {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("skald_news_{name}_{}", std::process::id()));
            std::fs::create_dir_all(dir.join("scenes")).unwrap();
            std::fs::write(dir.join("scenes/s.toml"), SCENE).unwrap();
            let mut p = Project::new(&dir);
            p.open_scene("s").unwrap();
            let mut news = News::default();
            news.greet(&claude());
            Self { dir, step: p.newest_step(), p, news }
        }
        fn catch_up(&mut self) {
            steps(&self.p, self.step).into_iter().for_each(|(by, text, what)| self.news.add(&by, &text, what));
            self.step = self.p.newest_step();
        }
        fn act(&mut self, by: &Author, name: &str, args: Value) {
            self.p.signed(by, |p| p.act(name, &Args::from(args))).unwrap();
            self.catch_up();
        }
        fn clash(&mut self, name: &str, args: Value) -> Option<String> {
            let changed: Vec<Change> = self.p.rehearse(&[], name, &Args::from(args)).unwrap().changed;
            self.news.clash(&self.p, &claude(), &changed)
        }
    }
    impl Drop for Two {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.dir).ok();
        }
    }
    fn claude() -> Author {
        Author::agent("Claude")
    }
    fn set(what: &str, key: &str, value: Value) -> Value {
        json!({"what": what, "key": key, "value": value, "scene": "s"})
    }

    #[test]
    fn an_agent_hears_once_what_others_did() {
        let (mut two, me) = (Two::new("once"), Author::human());
        two.act(&me, "object.set", set("lamp", "light.power", json!(9)));
        two.act(&claude(), "object.set", set("bench", "pos", json!([5, 0, 0])));
        assert_eq!(two.news.tell(&claude()), ["human: lamp light.power 6 → 9"]);
        assert!(two.news.tell(&claude()).is_empty());
        two.act(&me, "object.delete", json!({"what": "bench", "scene": "s"}));
        assert_eq!(two.news.tell(&claude()), ["human: bench deleted"]);
        let seen = two.news.rev();
        (0..17).for_each(|i| two.act(&me, "object.set", set("lamp", "light.range", json!(i + 10))));
        let told = two.news.tell(&claude());
        assert_eq!(told.len(), 6);
        assert_eq!(told[5], format!("and 12 more, see edit list --since {seen}"));
        assert_eq!(two.news.since(Some(seen)).len(), 17);
    }
    #[test]
    fn a_value_that_changed_meanwhile_is_not_overwritten() {
        let (mut two, me) = (Two::new("meanwhile"), Author::human());
        two.act(&me, "object.set", set("lamp", "light.power", json!(9)));
        let text = two.clash("object.set", set("lamp", "light.power", json!(7))).unwrap();
        let expected = "changed_meanwhile: light.power of lamp is 9 now, the human changed it since you last looked, \
                        and you want 7. Read it again, or repeat with --over";
        assert_eq!(text, expected);
        assert_eq!(two.clash("object.set", set("lamp", "light.range", json!(7))), None);
        assert_eq!(two.clash("object.set", set("bench", "pos", json!([7, 0, 0]))), None);
        let gone = two.clash("object.delete", json!({"what": "lamp", "scene": "s"})).unwrap();
        assert!(gone.contains("the human changed lamp since you last looked"), "{gone}");
        two.news.tell(&claude());
        assert_eq!(two.clash("object.set", set("lamp", "light.power", json!(7))), None);
    }
    #[test]
    fn a_thousand_rounds_of_two_lose_no_value_unseen() {
        let (mut two, me) = (Two::new("random"), Author::human());
        let places = [("lamp", "light.power"), ("lamp", "light.range"), ("lamp", "pos"), ("bench", "pos")];
        let mut now = [json!(6), json!(3), json!([0, 0, 0]), json!([4, 0, 0])];
        let mut unseen: HashSet<usize> = HashSet::new();
        let (mut seed, mut clashes) = (20_261_226_u64, 0);
        let mut roll = |below: u64| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) % below
        };
        for round in 0..1000 {
            let (who, at, n) = (roll(5), roll(4) as usize, roll(30) + 1);
            let (what, key) = places[at];
            let value = if key == "pos" { json!([n, 0, 0]) } else { json!(n) };
            if who == 4 {
                two.news.tell(&claude());
                unseen.clear();
                continue;
            }
            if value == now[at] {
                continue;
            }
            let args = set(what, key, value.clone());
            if who < 2 {
                two.act(&me, "object.set", args);
                unseen.insert(at);
            } else {
                let clash = two.clash("object.set", args.clone());
                assert_eq!(clash.is_some(), unseen.contains(&at), "round {round}: {what} {key}: {clash:?}");
                if clash.is_some() {
                    clashes += 1;
                    continue;
                }
                two.act(&claude(), "object.set", args);
            }
            now[at] = value;
            for ((what, key), value) in places.iter().zip(&now) {
                let all = two.p.objects("scenes/s.toml").unwrap();
                let item = two.p.object_item(&all, all.at(what).unwrap()).unwrap();
                assert_eq!(two.p.get(item, key).as_ref(), Some(value), "round {round}: {what} {key}");
            }
        }
        assert!(clashes > 50, "{clashes}");
    }
}
