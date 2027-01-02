use super::{
    Order, Place, Shell, Win,
    dock::{self, Pane, Side, place},
    layout,
};

impl Shell {
    pub(super) fn note_open(&mut self) {
        let open = self.wins.iter().flat_map(|w| layout::ids(&w.tree)).collect();
        self.ed.show.note_open(open);
    }
    pub(super) fn open_shown(&mut self) {
        let (orders, panels) = self.ed.show.take();
        for o in orders {
            match o {
                Order::Layout(id) => self.arrange(&id),
                Order::KeepLayout(owner, title) => self.keep_as(owner, &title),
                Order::Full => self.fill(),
                Order::ShowGame => self.show_game(),
                Order::LeaveGame => self.leave_game(),
                Order::Quit => self.quit(),
                Order::Move(id, side) => self.move_to(&id, side),
                Order::Beside(id, other) => self.put_beside(&id, &other),
                Order::Fill(id) => self.fill_with(&id),
                Order::Close(id) => self.close_panel(&id),
            }
        }
        for id in panels {
            self.bring(&id);
        }
    }
    pub(super) fn holder(&self, id: &str) -> Option<usize> {
        self.wins.iter().position(|w| place::find(&w.tree, id).is_some())
    }
    fn move_to(&mut self, id: &str, side: Side) {
        let Some(at) = self.holder(id) else { return };
        place::to_side(&mut self.wins[at].tree, id, side);
        self.arranged(id);
    }
    fn put_beside(&mut self, id: &str, other: &str) {
        let Some(at) = self.holder(other) else { return self.bring(id) };
        if !place::together(&self.wins[at].tree, id, other) {
            let pane = self.wins.iter_mut().find_map(|w| dock::take(&mut w.tree, id));
            place::next_to(&mut self.wins[at].tree, pane.unwrap_or_else(|| Pane::new(id)), other);
        }
        dock::focus(&mut self.wins[at].tree, id);
        self.arranged(id);
    }
    fn close_panel(&mut self, id: &str) {
        let Some(at) = self.holder(id) else { return };
        if at == 0 && layout::ids(&self.wins[0].tree).len() < 2 {
            return;
        }
        drop(dock::take(&mut self.wins[at].tree, id));
        self.ed.prefs.layout_free = false;
        self.leave_empty();
    }
    fn arranged(&mut self, id: &str) {
        self.ed.keys.focus(id);
        self.ed.prefs.layout_free = false;
        self.wins.iter_mut().for_each(|w| w.full = None);
        self.leave_empty();
    }
    fn leave_empty(&mut self) {
        self.wins.iter_mut().skip(1).filter(|w| w.tree.is_empty()).for_each(|w| w.closing = true);
    }
    fn fill_with(&mut self, id: &str) {
        if let Some(at) = self.holder(id) {
            self.wins[at].full = Some(id.into());
        }
    }
    fn fill(&mut self) {
        if self.wins.iter_mut().filter_map(|w| w.full.take()).count() > 0 {
            return;
        }
        let under = self.wins.iter().position(|w| w.under.is_some()).unwrap_or(0);
        let w = &mut self.wins[under];
        let focused = || layout::ids(&w.tree).into_iter().find(|id| *id == self.ed.keys.window);
        w.full = w.under.clone().or_else(focused);
    }
    pub fn detach(&mut self, id: &str) {
        let pane = self.wins.iter_mut().find_map(|w| dock::take(&mut w.tree, id)).unwrap_or_else(|| Pane::new(id));
        let mut w = Win::new(layout::lone(&format!("window {id}"), pane), Place::default());
        w.place.title = crate::panel::find(id).map_or("Panel", |p| p.title).into();
        self.wins.push(w);
    }
    pub fn close(&mut self, win: usize) {
        if win == 0 || win >= self.wins.len() {
            return;
        }
        self.ed.forget_windows();
        let mut w = self.wins.remove(win);
        for id in layout::ids(&w.tree) {
            if let Some(p) = dock::take(&mut w.tree, &id) {
                dock::open(&mut self.wins[0].tree, p);
            }
        }
    }
}
