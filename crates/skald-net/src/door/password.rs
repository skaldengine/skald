use crate::secret::{Key, from_password, mix};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct Password {
    text: Arc<str>,
    made: Arc<Mutex<Vec<(Key, Key)>>>,
}
const KEPT: usize = 4;

pub fn password(text: &str) -> Password {
    Password { text: text.into(), ..Default::default() }
}
impl Password {
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
    pub fn key(&self, server: &Key) -> Key {
        if self.is_empty() {
            return [0; 32];
        }
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(m) = made.iter().find(|m| m.0 == *server) {
            return m.1;
        }
        let key = from_password(&self.text, server);
        if made.len() == KEPT {
            made.remove(0);
        }
        made.push((*server, key));
        key
    }
}
pub(super) fn with_room(key: Key, room: Option<Key>) -> Key {
    room.map_or(key, |r| mix(&key, &r))
}
