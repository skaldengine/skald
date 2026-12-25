use crate::View;
use anyhow::Result;
use skald_gpu::{Cmd, Image};

pub trait Overlay {
    fn view(&mut self, _: &mut View) {}
    fn draw(&mut self, cmd: &mut Cmd, picture: &Image) -> Result<()>;
    fn shown(&self) -> Option<&Image> {
        None
    }
}
