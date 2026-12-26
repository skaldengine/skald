use crate::editor::Cx;

#[derive(Clone, Debug, PartialEq)]
pub struct Bot {
    pub name: String,
    pub scene: Option<String>,
    pub net: Option<String>,
    pub about: String,
}
impl Bot {
    pub fn read(name: &str, text: &str) -> Self {
        let mut b = Self { name: name.into(), scene: None, net: None, about: String::new() };
        for l in text.lines().map_while(|l| l.trim().strip_prefix("--")).map(str::trim) {
            match l.split_once(':').map(|(k, v)| (k.trim(), v.trim())) {
                Some(("scene", v)) => b.scene = Some(v.into()),
                Some(("net", v)) => b.net = Some(v.into()),
                Some(("time" | "sound", _)) => {}
                _ => {
                    let l = l.strip_prefix("Bot for `skald test`:").unwrap_or(l).trim();
                    b.about += if b.about.is_empty() { "" } else { " " };
                    b.about += l;
                }
            }
        }
        if let Some(c) = b.about.chars().next() {
            b.about.replace_range(..c.len_utf8(), &c.to_uppercase().to_string());
        }
        b
    }
}
pub fn all(cx: &mut Cx) -> Vec<Bot> {
    let r = cx.ed.stand();
    if let Some((_, b)) = cx.ed.bots.list.as_ref().filter(|l| l.0 == r) {
        return b.clone();
    }
    let Some(l) = &cx.live else { return vec![] };
    let one = |n: String| Some(Bot::read(&n, &l.a.text(&format!("bots/{n}.luau")).ok()?));
    let all: Vec<_> = l.a.list("bots", "luau").into_iter().filter_map(one).collect();
    cx.ed.bots.list = Some((r, all.clone()));
    all
}
pub fn create(cx: &mut Cx, name: &str) {
    if let Some(made) = cx.ed.begin_new("bot", name) {
        cx.ed.bots.pick = made.name;
        cx.ed.show.push("bots".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_head_of_a_bot_is_read() {
        let t = "-- scene: editor\n-- time: 40\n-- Bot for `skald test`: walks through the hall.\n-- Twice.\nlocal a = 1\n-- no";
        let b = Bot::read("x", t);
        assert_eq!((b.scene.as_deref(), &b.about[..]), (Some("editor"), "Walks through the hall. Twice."));
    }
}
