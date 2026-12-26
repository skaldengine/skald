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
