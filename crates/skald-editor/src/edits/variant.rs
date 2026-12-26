use super::{edit, on_objects};
use crate::{
    action::Action,
    editor::{Cx, Editor},
    prompt::Prompt,
    theme::icons,
    toast::Tone,
};
use skald_edit::{actions::Args, json};

pub const MAKE: Action = edit("edit.variant", "Make a variant …", "", icons::INTERSECT, |cx| {
    if let Some(prefab) = chosen(cx.ed) {
        ask(cx, prefab);
    }
})
.when(|cx| chosen(cx.ed).is_some() && !cx.ed.play.on());

fn chosen(ed: &Editor) -> Option<String> {
    let item = ed.select.primary()?;
    if on_objects(ed) {
        let (all, i) = ed.docs.p.object_at(item)?;
        return all.prefab(i).filter(|_| !all.is_root(i)).map(Into::into);
    }
    ed.docs.p.get(item.thing, "prefab")?.as_str().map(Into::into)
}
pub fn ask(cx: &mut Cx, prefab: String) {
    let hint = "Name of a new prefab. It starts the same as this one and only keeps what you change in it";
    cx.ed.prompt = Some(Prompt::new(&format!("Make a variant of {prefab}"), hint, "", make));
    cx.ed.library.desk.variant_of = Some(prefab);
}
fn make(cx: &mut Cx, name: &str) {
    let Some(prefab) = cx.ed.library.desk.variant_of.take() else { return };
    let args = Args::from(json!({ "prefab": prefab, "name": name.trim() }));
    let done = cx.ed.docs.p.act("prefab.variant", &args);
    let Some(answer) = cx.ed.told(done) else { return };
    cx.ed.library.again();
    let file = answer.more.get("file").and_then(|f| f.as_str()).unwrap_or_default();
    cx.ed.toasts.add(Tone::Good, format!("Made {file}. Drag it from the library into the scene"));
}
