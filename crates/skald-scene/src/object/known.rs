use super::Components;
use skald_ui::Folder;
use std::sync::Arc;

#[derive(Clone, PartialEq, Debug)]
pub struct Known {
    pub all: Components,
    pub failed: Vec<String>,
}
impl Known {
    pub fn of(a: &Folder) -> Arc<Self> {
        let told = a.known.clone().and_then(|k| k.downcast::<Self>().ok());
        told.unwrap_or_else(|| Arc::new(Self { all: Components::open(), failed: vec![] }))
    }
    pub fn tell(self, a: &mut Folder) {
        a.known = Some(Arc::new(self));
    }
}
pub fn clash(failed: &[String], text: String) -> String {
    let name = text.split_once(" has no key").map_or("", |t| t.0);
    let start = format!("the engine already has a component '{name}'");
    let dot = if text.ends_with('?') { "" } else { "." };
    failed.iter().find(|f| f.starts_with(&start)).map(|f| format!("{text}{dot} But {f}")).unwrap_or(text)
}
