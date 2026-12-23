//! Karren: holen, was bestellt ist, und bringen, wohin es soll. Bezahlt wird beim Laden.
use super::*;

/// Schritte zum Auf- und Abladen: ein Zwanzigstel einer Stunde
fn loading(n: &Now) -> u32 {
    (n.per_hour / 20).max(1)
}
impl Town {
    pub(crate) fn holds(&self) -> f32 {
        self.desc.carts.as_ref().map_or(20.0, |c| c.holds)
    }
    /// `n` Einheiten einer Ware zu diesem Haus holen lassen. `false` = niemand hat sie oder kein Karren ist frei
    pub(crate) fn send_for(&mut self, s: &mut Stage, h: usize, g: usize, n: f32) -> bool {
        let t = &s.tables[HOUSES];
        let (gate, store) = (self.works(s, h).gate, self.keeps(s, h, g));
        let left = |o: usize| t.f(self.list.stock(g))[o] - t.f(self.list.held(g))[o];
        let has = |o: usize| {
            if o == h {
                return false;
            }
            if self.works(s, o).gate {
                let most = self.desc.trade.as_ref().map_or(0.0, |t| t.most);
                // Von draußen nur, wenn es hier teurer ist
                return !gate
                    && self.books.brought[g] + n <= most
                    && self.books.prices[g] >= self.list.sells_out[g] * 0.95;
            }
            // Von Speicher zu Speicher führe es nur im Kreis
            if store && self.keeps(s, o, g) {
                return false;
            }
            // Nach draußen und in Speicher geht nur, was hier übrig ist
            left(o) > if gate || store { self.works(s, o).store[g] * super::depot::SPARE } else { (n * 0.3).max(0.5) }
        };
        let Some(from) = self.closest(s, h, &self.makers[g], has) else { return false };
        let free = |o: usize| self.carts[o].iter().copied().find(|c| s.tables[CARTS].u(TASK)[*c as usize] == IDLE);
        // Für einen Speicher fährt kein fremder Karren, die haben Dringenderes zu tun
        let Some(cart) = free(h).or_else(|| if store { None } else { free(from) }) else { return false };
        let n = if self.works(s, from).gate { n } else { n.min(left(from)) };
        let owner = self.house(s, CARTS, cart as usize, OWNER).unwrap_or(h);
        let (a, b) = (s.tables[HOUSES].id(from).0, s.tables[HOUSES].id(h).0);
        if self.works(s, from).gate {
            self.books.brought[g] += n;
        } else {
            s.tables[HOUSES].f_mut(self.list.held(g))[from] += n;
        }
        s.tables[HOUSES].f_mut(self.list.coming(g))[h] += n;
        let c = cart as usize;
        let t = &mut s.tables[CARTS];
        (t.u_mut(SELLER)[c], t.u_mut(BUYER)[c], t.u_mut(GOOD)[c]) = (a, b, g as u32 + 1);
        t.f_mut(AMOUNT)[c] = n;
        if owner == from {
            t.u_mut(TASK)[c] = LOAD;
            t.u_mut(PLACE)[c] = a;
            self.ring(s, CARTS, c, self.now.tick + loading(&self.now));
        } else {
            t.u_mut(TASK)[c] = FETCH;
            self.set_out(s, CARTS, c, owner, from);
        }
        true
    }
    /// Ein Karren ist am Ende von etwas
    pub(super) fn drive(&mut self, s: &mut Stage, c: usize) {
        if s.tables[CARTS].u(EDGE)[c] != 0 {
            if !self.go_on(s, CARTS, c) {
                return;
            }
            s.tables[CARTS].u_mut(EDGE)[c] = 0;
            let t = &mut s.tables[CARTS];
            let next = match t.u(TASK)[c] {
                FETCH => LOAD,
                BRING => UNLOAD,
                _ => IDLE,
            };
            t.u_mut(TASK)[c] = next;
            if next != IDLE {
                self.ring(s, CARTS, c, self.now.tick + loading(&self.now));
            }
            return;
        }
        match s.tables[CARTS].u(TASK)[c] {
            LOAD => self.load(s, c),
            UNLOAD => self.unload(s, c),
            _ => {}
        }
    }
    fn load(&mut self, s: &mut Stage, c: usize) {
        let t = &s.tables[CARTS];
        let (g, n) = (t.u(GOOD)[c] as usize - 1, t.f(AMOUNT)[c]);
        let (from, to) = (self.house(s, CARTS, c, SELLER), self.house(s, CARTS, c, BUYER));
        let (Some(from), Some(to)) = (from, to) else { return self.call_off(s, c) };
        let (sells, buys) = (self.works(s, from).gate, self.works(s, to).gate);
        let price = if sells {
            self.list.sells_out[g]
        } else if buys {
            self.list.buys_out[g]
        } else {
            self.asks(s, from, g)
        };
        let t = &mut s.tables[HOUSES];
        // Bezahlen lässt sich nur, was in der Kasse ist
        let can = if buys { n } else { n.min(t.f(CASH)[to].max(0.0) / price.max(1e-6)) };
        let got = if sells { can } else { can.min(t.f(self.list.stock(g))[from]).max(0.0) };
        if sells {
            self.books.flow("imports", -got * price);
            self.books.from_out[g] += got as f64;
        } else {
            t.f_mut(self.list.stock(g))[from] -= got;
            let held = &mut t.f_mut(self.list.held(g))[from];
            *held = (*held - n).max(0.0);
            t.f_mut(CASH)[from] += got * price;
        }
        if buys {
            self.books.flow("exports", got * price);
        } else {
            t.f_mut(CASH)[to] -= got * price;
        }
        let less = &mut t.f_mut(self.list.coming(g))[to];
        *less = (*less - (n - got)).max(0.0);
        s.tables[CARTS].f_mut(AMOUNT)[c] = got;
        s.tables[CARTS].u_mut(TASK)[c] = BRING;
        self.set_out(s, CARTS, c, from, to);
    }
    fn unload(&mut self, s: &mut Stage, c: usize) {
        let t = &s.tables[CARTS];
        let (g, n) = (t.u(GOOD)[c] as usize - 1, t.f(AMOUNT)[c]);
        let Some(to) = self.house(s, CARTS, c, BUYER) else { return self.call_off(s, c) };
        let gate = self.works(s, to).gate;
        let t = &mut s.tables[HOUSES];
        let less = &mut t.f_mut(self.list.coming(g))[to];
        *less = (*less - n).max(0.0);
        if gate {
            self.books.to_out[g] += n as f64;
            self.books.wished[g] += n;
        } else {
            t.f_mut(self.list.stock(g))[to] += n;
        }
        s.tables[CARTS].f_mut(AMOUNT)[c] = 0.0;
        self.go_home(s, c, to);
    }
    fn go_home(&mut self, s: &mut Stage, c: usize, from: usize) {
        s.tables[CARTS].u_mut(TASK)[c] = IDLE;
        match self.house(s, CARTS, c, OWNER) {
            Some(o) if o != from => {
                s.tables[CARTS].u_mut(TASK)[c] = BACK;
                self.set_out(s, CARTS, c, from, o);
            }
            Some(_) => {}
            None => s.tables[CARTS].remove(c),
        }
    }
    /// Ein Haus der Fahrt gibt es nicht mehr: Bestellung streichen, die Ware ist verloren
    pub(crate) fn call_off(&mut self, s: &mut Stage, c: usize) {
        let t = &s.tables[CARTS];
        let (g, n, task) = (t.u(GOOD)[c] as usize, t.f(AMOUNT)[c], t.u(TASK)[c]);
        if let (Some(g), true) = (g.checked_sub(1), task != IDLE && task != BACK) {
            if let Some(b) = self.house(s, CARTS, c, BUYER) {
                let v = &mut s.tables[HOUSES].f_mut(self.list.coming(g))[b];
                *v = (*v - n).max(0.0);
            }
            if task == BRING || task == UNLOAD {
                self.books.lost[g] += n as f64;
            } else if let Some(a) = self.house(s, CARTS, c, SELLER) {
                let v = &mut s.tables[HOUSES].f_mut(self.list.held(g))[a];
                *v = (*v - n).max(0.0);
            }
        }
        self.off_road(s, c);
        s.tables[CARTS].f_mut(AMOUNT)[c] = 0.0;
        s.tables[CARTS].u_mut(EDGE)[c] = 0;
        s.tables[CARTS].u_mut(TASK)[c] = IDLE;
        match self.house(s, CARTS, c, OWNER) {
            Some(o) => s.tables[CARTS].u_mut(PLACE)[c] = s.tables[HOUSES].id(o).0,
            None => s.tables[CARTS].remove(c),
        }
    }
}
