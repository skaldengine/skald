use super::{Owner, Side};
use crate::{Editor, panel};

#[derive(Clone, PartialEq, Debug)]
pub enum Order {
    Layout(String),
    KeepLayout(Owner, String),
    Full,
    Quit,
    ShowGame,
    LeaveGame,
    Move(String, Side),
    Beside(String, String),
    Fill(String),
    Close(String),
}
#[derive(Default)]
pub struct Wishes {
    panels: Vec<String>,
    orders: Vec<Order>,
    open: Vec<String>,
}
impl Wishes {
    pub fn is_open(&self, panel: &str) -> bool {
        self.open.iter().any(|p| p == panel)
    }
    pub(super) fn note_open(&mut self, open: Vec<String>) {
        self.open = open;
    }
    pub fn push(&mut self, panel: String) {
        self.panels.push(panel);
    }
    pub(super) fn take(&mut self) -> (Vec<Order>, Vec<String>) {
        (std::mem::take(&mut self.orders), std::mem::take(&mut self.panels))
    }
}
impl Editor {
    pub fn order(&mut self, order: Order) {
        self.show.orders.push(order);
    }
    pub fn bring(&mut self, panels: &[&str]) {
        if let Some(id) = panels.iter().find(|id| panel::find(id).is_some()) {
            self.keys.focus(id);
            self.show.push((*id).into());
        }
    }
}
