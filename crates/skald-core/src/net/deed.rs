use skald_net::share::Value;

#[derive(Clone, Debug)]
pub enum Deed {
    Join(usize),
    Leave(usize, String, u32),
    Lost(usize),
    Back(usize),
    Player(usize, bool, u32),
    State { field: usize, new: Value, old: Value },
    Field { ent: u32, field: usize, new: Value, old: Value },
    Say { message: usize, from: Option<usize>, to: Option<usize>, args: Vec<Value> },
    Closed(String),
    Denied(usize, String),
    Takeover,
    Answer(String),
    Room(Option<String>, Option<String>),
}
