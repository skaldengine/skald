//! Was in einem Bild mit der Verbindung geschah.
use skald_net::share::Value;

/// Was das Skript erfahren soll. Plätze zählen ab 0
#[derive(Clone, Debug)]
pub enum Deed {
    Join(usize),
    /// Platz, Grund, Nummer des Spielers
    Leave(usize, String, u32),
    Lost(usize),
    Back(usize),
    Player(usize, bool, u32),
    State {
        field: usize,
        new: Value,
        old: Value,
    },
    Field {
        ent: u32,
        field: usize,
        new: Value,
        old: Value,
    },
    /// `from`: Platz des Absenders, `None` = vom Server
    Say {
        message: usize,
        from: Option<usize>,
        /// Für wen von denen vor diesem Bildschirm
        to: Option<usize>,
        args: Vec<Value>,
    },
    Closed(String),
    /// Der Soundsovielte vor diesem Bildschirm hat keinen Platz im Spiel, und warum
    Denied(usize, String),
    /// Der Server ging, und jetzt entscheidet dieses Programm
    Takeover,
    /// Antwort auf einen Befehl
    Answer(String),
    /// Der Code des eigenen Raums, oder warum es ihn nicht gibt
    Room(Option<String>, Option<String>),
}
