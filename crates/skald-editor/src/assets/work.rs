use super::order::{Order, SIZES};
use crate::{editor::Cx, job::Job, packages::answer, pictures::Pictures, toast::Tone};
use egui::Context;
use serde::Deserialize;

#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Hit {
    pub name: String,
    pub title: String,
    pub kind: String,
    pub by: Vec<String>,
    pub about: String,
    pub triangles: u64,
    pub metres: Vec<f32>,
    pub picture: String,
    pub in_game: String,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Told {
    pub found: Vec<Hit>,
    pub more: usize,
    pub warnings: Vec<String>,
    pub name: String,
}
pub struct Ended {
    pub good: bool,
    pub text: String,
    pub kind: String,
    pub other: Option<Order>,
}
pub struct Assets {
    pub words: String,
    pub kind: &'static str,
    pub size: &'static str,
    pub found: Option<Told>,
    pub wrong: Option<String>,
    pub chosen: String,
    pub last: Option<Ended>,
    pub still: bool,
    pub pictures: Pictures,
    look: Option<(Order, Job)>,
    now: Option<(Order, Job)>,
    search: Option<Order>,
    want: Option<Order>,
}
impl Default for Assets {
    fn default() -> Self {
        Self {
            words: String::new(),
            kind: "",
            size: SIZES[1],
            found: None,
            wrong: None,
            chosen: String::new(),
            last: None,
            still: false,
            pictures: Pictures::default(),
            look: None,
            now: None,
            search: None,
            want: None,
        }
    }
}
impl Assets {
    pub fn is_busy(&self) -> bool {
        self.now.is_some() || self.want.is_some()
    }
    pub fn is_searching(&self) -> bool {
        let first = |o: &Order| matches!(o, Order::Search { pictures: false, .. });
        self.search.as_ref().or(self.look.as_ref().map(|l| &l.0)).is_some_and(first)
    }
    pub fn looks(&self) -> bool {
        self.look.is_some() || self.search.is_some()
    }
    pub fn seek(&mut self, shown: usize) {
        self.search = Some(Order::Search { words: self.words.clone(), kind: self.kind, shown, pictures: false });
    }
    pub fn take(&mut self, order: Order) {
        if !self.is_busy() {
            (self.last, self.want) = (None, Some(order));
        }
    }
    pub fn stop(&mut self) {
        (self.now, self.want) = (None, None);
    }
    pub fn doing(&self) -> Option<String> {
        let title = self.now.as_ref().map(|n| &n.0).or(self.want.as_ref())?.title();
        let far = self.now.as_ref().map(|n| n.1.said()).filter(|said| said.ends_with(" MB")).unwrap_or_default();
        Some(if far.is_empty() { format!("Loading {title} …") } else { format!("Loading {title}, {far} …") })
    }
    pub fn asked(&self) -> Option<String> {
        self.want.as_ref().or(self.search.as_ref()).map(|order| order.args().join(" "))
    }
    pub fn found(&mut self, order: &Order, told: Result<Told, String>) {
        match told {
            Ok(mut told) => {
                let old = self.found.take().map(|t| t.found).unwrap_or_default();
                for hit in told.found.iter_mut().filter(|h| h.picture.is_empty()) {
                    let same = old.iter().find(|o| o.name == hit.name);
                    hit.picture = same.map(|o| o.picture.clone()).unwrap_or_default();
                }
                if let Order::Search { pictures: false, .. } = order
                    && !told.found.is_empty()
                    && self.search.is_none()
                {
                    let mut again = order.clone();
                    if let Order::Search { pictures, .. } = &mut again {
                        *pictures = true;
                    }
                    self.search = Some(again);
                }
                (self.found, self.wrong) = (Some(told), None);
            }
            Err(why) if matches!(order, Order::Search { pictures: false, .. }) => self.wrong = Some(why),
            Err(why) => log::warn!("The pictures of the free assets did not come: {why}"),
        }
    }
    pub fn ended(&mut self, order: Order, told: Result<Told, String>) -> &Ended {
        let Order::Add { hit, size, .. } = order else { return self.last.get_or_insert_with(nothing) };
        let (title, kind) = (hit.title.clone(), hit.kind.clone());
        let ended = match told {
            Ok(told) => {
                let same = |h: &&mut Hit| h.name == hit.name;
                if let Some(hit) = self.found.iter_mut().flat_map(|f| &mut f.found).find(same) {
                    hit.in_game = told.name.clone();
                }
                Ended { good: true, text: format!("{title} is in the game as {}", told.name), kind, other: None }
            }
            Err(why) => {
                let (text, name) = match why.split_once(" Take another name: ") {
                    Some((text, line)) => (text.to_string(), line.rsplit_once("--name ").map(|(_, n)| n.trim().into())),
                    None => (why, None),
                };
                let other = name.map(|name| Order::Add { hit, size, name: Some(name) });
                Ended { good: false, text: format!("{title}: {text}"), kind, other }
            }
        };
        self.last.insert(ended)
    }
}
fn nothing() -> Ended {
    Ended { good: false, text: String::new(), kind: String::new(), other: None }
}

fn begin(ctx: &Context, cx: &Cx, order: &Order) -> Result<Job, String> {
    let args = order.args();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    Job::awaited(&cx.ed.root, &cx.ed.game, &args, ctx).map_err(|e| format!("{e:#}"))
}
fn over(job: &mut Option<(Order, Job)>) -> Option<(Order, Result<Told, String>)> {
    let (_, one) = job.as_mut()?;
    let (good, out) = one.done()?;
    let told = answer(good, &out, &one.err);
    job.take().map(|(order, _)| (order, told))
}
pub fn step(ctx: &Context, cx: &mut Cx) {
    let all = &mut cx.ed.projects.assets;
    if let Some((order, told)) = over(&mut all.look) {
        all.found(&order, told);
    }
    if let Some((order, told)) = over(&mut all.now) {
        finish(cx, order, told);
    }
    let all = &mut cx.ed.projects.assets;
    if all.still {
        return;
    }
    if let Some(order) = all.search.take() {
        all.look = None;
        match begin(ctx, cx, &order) {
            Ok(job) => cx.ed.projects.assets.look = Some((order, job)),
            Err(why) => cx.ed.projects.assets.found(&order, Err(why)),
        }
    }
    if let Some(order) = cx.ed.projects.assets.want.take() {
        match begin(ctx, cx, &order) {
            Ok(job) => cx.ed.projects.assets.now = Some((order, job)),
            Err(why) => finish(cx, order, Err(why)),
        }
    }
}
fn finish(cx: &mut Cx, order: Order, told: Result<Told, String>) {
    cx.ed.disk_changed_by_me(&format!("Free assets: {}", order.title()));
    let ended = cx.ed.projects.assets.ended(order, told);
    let (good, text) = (ended.good, ended.text.clone());
    if good {
        log::info!("{text}");
    } else {
        log::error!("{text}");
    }
    cx.ed.toasts.add(if good { Tone::Good } else { Tone::Bad }, text);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::PAGE;

    fn search(pictures: bool) -> Order {
        Order::Search { words: " old  chair ".into(), kind: "model", shown: PAGE, pictures }
    }
    fn told(out: &str) -> Result<Told, String> {
        answer(true, out, "")
    }
    const CHAIR: &str = r#"{"found": [{"name": "Old_Chair", "title": "Old Chair", "kind": "model"}], "more": 3}"#;

    #[test]
    fn an_order_becomes_a_line_of_the_command() {
        assert_eq!(search(true).args().join(" "), "assets search --limit 48 --kind model --small -- old chair");
        let all = Order::Search { words: String::new(), kind: "", shown: 96, pictures: false };
        assert_eq!(all.args().join(" "), "assets search --limit 96");
        let hit = Hit { name: "Old_Chair".into(), ..Hit::default() };
        let add = Order::Add { hit, size: "4k", name: Some("seat".into()) };
        assert_eq!(add.args().join(" "), "assets add --size 4k --name seat -- Old_Chair");
    }
    #[test]
    fn the_names_come_first_and_the_pictures_after_them() {
        let mut all = Assets::default();
        all.found(&search(false), told(CHAIR));
        assert_eq!((all.found.as_ref().unwrap().more, all.is_searching()), (3, false));
        assert!(all.looks() && all.asked().unwrap().contains("--small"));
        all.search = None;
        all.found(&search(true), told(CHAIR));
        assert!(all.asked().is_none() && !all.looks());
        all.found(&search(true), Err("no connection".into()));
        assert!(all.wrong.is_none() && all.found.is_some());
        all.found(&search(false), Err("no connection".into()));
        assert_eq!(all.wrong.as_deref(), Some("no connection"));
    }
    #[test]
    fn a_name_that_is_taken_leads_to_another_one() {
        let mut all = Assets::default();
        all.found(&search(false), told(CHAIR));
        let hit = all.found.as_ref().unwrap().found[0].clone();
        let add = Order::Add { hit, size: "2k", name: None };
        let why = "models/old_chair.skraw is already there and is something else. Take another name: \
                   skald assets add Old_Chair --name old_chair_2";
        let ended = all.ended(add, Err(why.into()));
        let text = "Old Chair: models/old_chair.skraw is already there and is something else.";
        assert_eq!((ended.good, ended.text.as_str()), (false, text));
        let other = ended.other.clone().unwrap();
        assert_eq!(other.args().join(" "), "assets add --size 2k --name old_chair_2 -- Old_Chair");
        let ended = all.ended(other, told(r#"{"name": "old_chair_2"}"#));
        assert!(ended.good && ended.text == "Old Chair is in the game as old_chair_2");
        assert_eq!(all.found.unwrap().found[0].in_game, "old_chair_2");
    }
}
