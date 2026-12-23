//! Stimmen von Mitspielern auf ihrem Weg zwischen `net`, das sie verschickt, und `audio`, das Mikrofon und Lautsprecher
//! kennt. Beide leeren, was für sie bestimmt ist. Wer keine Stimmen hat, hat hier nur leere Listen.
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Calls {
    /// Der Spieler hier will reden, gepackt mit so vielen Bits je Sekunde
    pub talk: Option<i32>,
    /// Sekunden, seit `net` das zuletzt sagte. Steht das Spiel still, gilt es bald nicht mehr
    pub since: f32,
    /// Er hat ein Mikrofon erlaubt
    pub able: bool,
    /// Es nimmt gerade auf
    pub records: bool,
    /// Was er sagte: Nummer und ein gepacktes Stück von 20 ms
    pub said: Vec<(u16, Vec<u8>)>,
    /// Was andere sagten
    pub heard: Vec<Call>,
    /// Wie laut er selbst und die anderen gerade reden, 0..1
    pub own: f32,
    pub loud: BTreeMap<usize, f32>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub seat: usize,
    pub n: u16,
    pub data: Vec<u8>,
    /// Kommt von diesem Ding und trägt so weit. Ohne es klingt die Stimme überall gleich
    pub from: Option<u32>,
    pub range: f32,
}
