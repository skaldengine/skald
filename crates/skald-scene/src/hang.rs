use crate::object::Place;

#[derive(Clone, PartialEq, Debug)]
pub struct Hang {
    pub parent: Option<usize>,
    pub local: Place,
    pub socket: Option<String>,
    pub active: bool,
    pub is_root: bool,
}
impl Default for Hang {
    fn default() -> Self {
        Self { parent: None, local: Place::default(), socket: None, active: true, is_root: false }
    }
}
