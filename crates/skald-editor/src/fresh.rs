use crate::Editor;
use skald_edit::begin::{Made, Wish, begin};

impl Editor {
    pub fn begin_new(&mut self, kind: &str, name: &str) -> Option<Made> {
        let scene = self.docs.scene.clone();
        let wish = Wish { like: None, scene: Some(&scene) };
        let made = self.edit("", |p| begin(p, kind, name, &wish));
        if made.is_some() {
            self.library.again();
        }
        made
    }
}
