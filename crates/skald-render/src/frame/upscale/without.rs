use super::{Method, Upscaler};
use skald_gpu::{Gpu, Guest};
use std::{path::Path, sync::Arc};

pub struct Libraries;
impl Libraries {
    pub fn find(_: &Path) -> Self {
        Self
    }
    pub fn guests(&mut self) -> Vec<&mut dyn Guest> {
        vec![]
    }
    pub fn keep(self) {}
}
pub struct Foreign;
impl Foreign {
    pub fn new(_: &Arc<Gpu>) -> Self {
        Self
    }
    pub fn status(&self, _: Method) -> (bool, String) {
        (false, "It does not exist for a browser.".into())
    }
    pub fn get(&mut self, _: Method) -> Option<&mut dyn Upscaler> {
        None
    }
}
