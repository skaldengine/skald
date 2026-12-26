pub(in crate::script) use crate::world::last;
use crate::{
    scene::object::closest,
    world::{Entity, World, ends_with},
};

fn joined(above: &str, name: &str) -> String {
    match above.is_empty() || name.is_empty() {
        true => name.into(),
        false => format!("{above}/{name}"),
    }
}
impl World {
    pub fn path_of(&self, id: u32) -> String {
        let own = self.get(id).map_or("", |e| e.name.as_str());
        self.tree.parent(id).map_or_else(|| own.into(), |up| joined(&self.path_of(up), last(own)))
    }
    pub fn said(&self, id: u32) -> String {
        let Some(e) = self.get(id) else { return format!("a removed object (#{id})") };
        let path = self.path_of(id);
        match (path.is_empty(), e.model.is_empty()) {
            (false, _) => path,
            (true, false) => format!("{}#{id}", e.model),
            (true, true) => format!("object #{id}"),
        }
    }
    pub fn find_path(&self, word: &str) -> Option<u32> {
        if let Some(exact) = word.strip_prefix('/') {
            return self.find(exact);
        }
        if word.is_empty() {
            return None;
        }
        self.find(word).or_else(|| self.search(word, ""))
    }
    fn search(&self, word: &str, above: &str) -> Option<u32> {
        let name = last(word);
        let all = self.entities.called(name).filter(|e| last(&e.name) == name);
        let deep = |e: &Entity| {
            let path = self.path_of(e.id);
            let rest = if above.is_empty() { Some(&*path) } else { path.strip_prefix(above) };
            let fits = rest.is_some_and(|r| (above.is_empty() || r.starts_with('/')) && ends_with(r, word));
            fits.then(|| (path.matches('/').count(), e.id))
        };
        all.filter_map(deep).min().map(|(_, id)| id)
    }
    pub fn find_below(&self, id: u32, word: &str) -> Option<u32> {
        if word.is_empty() || self.get(id).is_none() {
            return None;
        }
        let (mut found, name): (Option<(usize, u32)>, _) = (None, last(word));
        for child in self.tree.stretch(id).into_iter().skip(1) {
            if self.get(child).is_none_or(|e| last(&e.name) != name) {
                continue;
            }
            let mut path = name.to_string();
            for up in self.tree.above(child).take_while(|up| *up != id) {
                path = joined(last(self.get(up).map_or("", |e| e.name.as_str())), &path);
            }
            if path == word {
                return Some(child);
            }
            let deep = path.matches('/').count();
            if found.is_none_or(|f| deep < f.0) && ends_with(&path, word) {
                found = Some((deep, child));
            }
        }
        let above = self.path_of(id);
        found.map(|f| f.1).or_else(|| {
            let exact = || self.find(&joined(&above, word)).filter(|f| *f != id);
            if above.is_empty() { None } else { exact().or_else(|| self.search(word, &above)) }
        })
    }
    pub fn find_near(&self, id: Option<u32>, word: &str) -> Result<u32, String> {
        let mut around = id.into_iter().flat_map(|id| std::iter::once(id).chain(self.tree.above(id)));
        let own = id.map(|id| self.path_of(id)).unwrap_or_default();
        let beside = || {
            let ups = std::iter::successors(own.rsplit_once('/').map(|p| p.0), |p| p.rsplit_once('/').map(|p| p.0));
            ups.map(|up| format!("{up}/{word}")).find_map(|path| self.find(&path))
        };
        let found = match word.starts_with('/') {
            true => self.find_path(word),
            false => around.find_map(|id| self.find_below(id, word)).or_else(beside),
        };
        if let Some(id) = found.or_else(|| self.find_path(word)) {
            return Ok(id);
        }
        let names = self.entities.iter().map(|e| last(&e.name)).filter(|n| !n.is_empty());
        let near = closest(last(word), names).map(|n| format!(", did you mean '{n}'?")).unwrap_or_default();
        Err(format!("there is no object called '{word}'{near}"))
    }
    pub(crate) fn renew_names(&mut self, id: u32) {
        for id in self.tree.stretch(id) {
            let Some(own) = self.get(id).map(|e| last(&e.name).to_string()) else { continue };
            let path = match self.tree.parent(id).and_then(|up| self.get(up)) {
                Some(up) => joined(&up.name, &own),
                None => own,
            };
            if let Some(e) = self.get_mut(id).filter(|e| e.name != path) {
                e.name = path;
            }
        }
    }
    pub(in crate::script) fn call_it(&mut self, id: u32, name: &str) -> Result<(), String> {
        let hung = self.tree.parent(id).is_some() || !self.tree.children(id).is_empty();
        if hung && name.contains('/') {
            return Err(format!(
                "'{name}' cannot be the name of an object: / separates parent and child. Set e.parent to move it"
            ));
        }
        if let Some(e) = self.get_mut(id) {
            e.name = name.into();
        }
        if hung {
            self.renew_names(id);
        }
        Ok(())
    }
}
