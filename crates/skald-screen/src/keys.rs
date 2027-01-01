use crate::Kind::{self, *};
use toml::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum What {
    Value,
    Function,
    Style,
    Font,
    Icon,
    Picture,
    Box,
    Color,
    Action,
    Scene,
    Screen,
}
#[derive(Clone, Copy, Debug)]
pub enum Is {
    Number,
    Count,
    Size,
    Flag,
    Text,
    Phrase,
    Color,
    Call,
    Back,
    Each,
    Narrow,
    Word(&'static [&'static str]),
    Name(What),
    Numbers(&'static [usize]),
    Table(&'static [Key]),
}
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub name: &'static str,
    pub is: Is,
    default: &'static str,
    pub kinds: &'static [Kind],
    pub help: &'static str,
}
const fn k(kinds: &'static [Kind], name: &'static str, is: Is, default: &'static str, help: &'static str) -> Key {
    Key { name, is, default, kinds, help }
}

const ANY: &[Kind] = Kind::ALL;
const BOXES: &[Kind] = &[Column, Row, Stack, Grid, Scroll, List, Panel, Button, Slot];
const LOOKS: &[Kind] =
    &[Column, Row, Stack, Grid, Scroll, List, Panel, Button, Slot, Icon, Image, Rule, Space, Fill, Custom];
const WORDS: &[Kind] = &[Text, Hint];
const SAYS: &[Kind] = &[Text, Hint, Button];
const PLACE: &[&str] = &["start", "center", "end"];
const ANCHORS: &[&str] =
    &["center", "top", "bottom", "left", "right", "top left", "top right", "bottom left", "bottom right"];
const ENTER: &[Key] = &[
    k(ANY, "x", Is::Number, "0", "Comes from so far to the right"),
    k(ANY, "y", Is::Number, "0", "Comes from so far below"),
    k(ANY, "scale", Is::Number, "1", "Its size at the beginning"),
    k(ANY, "time", Is::Number, "0.35", "Seconds"),
    k(ANY, "delay", Is::Number, "0", "Seconds before it begins"),
];
const FOCUS: &[Key] = &[
    k(ANY, "fill", Is::Color, "", "Background while it is chosen"),
    k(ANY, "line", Is::Color, "", "Border while it is chosen"),
    k(ANY, "color", Is::Color, "", "Text while it is chosen"),
    k(ANY, "scale", Is::Number, "1", "Size while it is chosen"),
];
const KEYS: &[Key] = &[
    k(SAYS, "text", Is::Text, "", "Words, with {names} from values. Translated in texts/"),
    k(SAYS, "key", Is::Phrase, "", "Name of the text in texts/ instead of its own"),
    k(&[Text], "style", Is::Name(What::Style), "\"body\"", "A [style] of ui.toml"),
    k(&[Button], "style", Is::Name(What::Style), "\"button\"", "The [style] of its text"),
    k(&[Hint], "style", Is::Name(What::Style), "\"small\"", "A [style] of ui.toml"),
    k(&[Hint], "action", Is::Name(What::Action), "", "The action whose key is shown"),
    k(&[Icon], "icon", Is::Name(What::Icon), "", "An [icon] of ui.toml"),
    k(&[Image], "image", Is::Name(What::Picture), "", "A picture in ui/, without its ending"),
    k(&[Image], "uv", Is::Numbers(&[4]), "[0, 0, 1, 1]", "The part of the picture that is shown"),
    k(&[Bar], "value", Is::Number, "0", "From 0 to 1"),
    k(&[Rule], "thick", Is::Number, "1", "Thickness"),
    k(&[Rule], "tall", Is::Flag, "false", "Stands upright, for a row"),
    k(&[List], "each", Is::Each, "", "The list in values"),
    k(&[List], "flow", Is::Word(&["column", "row", "grid"]), "\"column\"", "How the entries stand"),
    k(&[Grid, List], "cols", Is::Count, "2", "Columns of equal width"),
    k(&[Scroll], "quiet", Is::Flag, "false", "No bar at the edge"),
    k(&[Scroll], "follow", Is::Word(&["end"]), "", "\"end\" stays at the bottom"),
    k(&[Custom], "draw", Is::Call, "", "function(x, y, w, h)"),
    k(&[Slot], "make", Is::Call, "", "function() that returns a block"),
    k(&[Bar], "w", Is::Size, "200", "Width"),
    k(&[Bar], "h", Is::Size, "8", "Height"),
    k(&[Fill], "w", Is::Size, "\"grow\"", "Width"),
    k(&[Fill], "h", Is::Size, "\"grow\"", "Height"),
    k(ANY, "w", Is::Size, "", "Width: a number, \"50%\" or \"grow\". As large as the content without it"),
    k(ANY, "h", Is::Size, "", "Height: a number, \"50%\" or \"grow\". As large as the content without it"),
    k(BOXES, "min_w", Is::Number, "", "At least so wide"),
    k(BOXES, "min_h", Is::Number, "", "At least so high"),
    k(&[Column, Row, Stack, Grid, Scroll, List, Panel, Button, Slot, Text, Hint], "max_w", Is::Number, "", "At most"),
    k(BOXES, "max_h", Is::Number, "", "At most so high"),
    k(&[Button], "pad", Is::Numbers(&[1, 2, 4]), "[13, 26]", "Space inside"),
    k(
        BOXES,
        "pad",
        Is::Numbers(&[1, 2, 4]),
        "0",
        "Space inside: all, [vertical, horizontal] or [left, top, right, bottom]",
    ),
    k(BOXES, "gap", Is::Number, "0", "Space between children"),
    k(WORDS, "align", Is::Word(PLACE), "\"start\"", "Where its lines stand"),
    k(&[Button], "align", Is::Word(&["start", "center", "end", "stretch"]), "\"center\"", "Children across"),
    k(BOXES, "align", Is::Word(&["start", "center", "end", "stretch"]), "\"start\"", "Children across"),
    k(BOXES, "justify", Is::Word(&["start", "center", "end", "between"]), "\"start\"", "Children along"),
    k(ANY, "at", Is::Word(PLACE), "", "Its own place across, instead of align of its parent"),
    k(ANY, "valign", Is::Word(PLACE), "", "In a stack: its place from top to bottom"),
    k(ANY, "left", Is::Number, "", "In a stack: distance from the left"),
    k(ANY, "top", Is::Number, "", "In a stack: distance from the top"),
    k(ANY, "anchor", Is::Word(ANCHORS), "", "Stands free, at this corner, side or the middle of the screen"),
    k(ANY, "x", Is::Number, "0", "With anchor: so far to the right of it"),
    k(ANY, "y", Is::Number, "0", "With anchor: so far below it"),
    k(ANY, "room", Is::Numbers(&[2]), "", "With anchor: the room [w, h] it still takes among its neighbours"),
    k(ANY, "ltr", Is::Flag, "false", "Not mirrored in languages that run from right to left"),
    k(WORDS, "font", Is::Name(What::Font), "", "Instead of the font of the style"),
    k(WORDS, "size", Is::Number, "", "Instead of the size of the style"),
    k(WORDS, "spacing", Is::Number, "", "Instead of the spacing of the style"),
    k(WORDS, "line_height", Is::Number, "", "Instead of line of the style"),
    k(WORDS, "shadow", Is::Number, "", "Instead of the shadow of the style"),
    k(WORDS, "bold", Is::Number, "", "Instead of bold of the style"),
    k(&[Hint], "wrap", Is::Flag, "false", "Breaks its lines"),
    k(&[Text], "wrap", Is::Flag, "true", "Breaks its lines"),
    k(WORDS, "even", Is::Flag, "false", "Lines of similar length"),
    k(WORDS, "tight", Is::Flag, "false", "No room for what hangs below the line"),
    k(WORDS, "shown", Is::Number, "", "So many letters, for a typewriter"),
    k(&[Icon], "size", Is::Number, "24", "Width and height"),
    k(&[Bar], "color", Is::Color, "\"accent\"", "The full part"),
    k(&[Bar], "fill", Is::Color, "[0, 0, 0, 0.5]", "Behind the full part"),
    k(&[Rule], "color", Is::Color, "[1, 1, 1, 0.3]", "The line"),
    k(ANY, "color", Is::Color, "", "Text and signs in it"),
    k(LOOKS, "box", Is::Name(What::Box), "", "A [box] of ui.toml for the keys that are not here"),
    k(LOOKS, "fill", Is::Color, "", "Background"),
    k(LOOKS, "line", Is::Color, "", "Border"),
    k(LOOKS, "edge", Is::Number, "0", "Width of the border"),
    k(LOOKS, "radius", Is::Number, "0", "Corners"),
    k(LOOKS, "soft", Is::Number, "0", "Soft edge"),
    k(LOOKS, "fade", Is::Flag, "false", "The background runs out towards the end of the row"),
    k(LOOKS, "back", Is::Name(What::Picture), "", "A picture as background"),
    k(LOOKS, "slice", Is::Numbers(&[1, 4]), "", "So many points at the edge of the picture keep their size"),
    k(LOOKS, "tint", Is::Color, "", "Colors the picture"),
    k(ANY, "alpha", Is::Number, "1", "Opacity"),
    k(ANY, "turn", Is::Number, "0", "Degrees"),
    k(ANY, "scale", Is::Number, "1", "Size of the drawing, not of the room it takes"),
    k(ANY, "dx", Is::Number, "0", "Drawn so far to the right"),
    k(ANY, "dy", Is::Number, "0", "Drawn so far below"),
    k(ANY, "enter", Is::Table(ENTER), "", "How it appears"),
    k(BOXES, "clip", Is::Flag, "false", "Cuts off what sticks out"),
    k(ANY, "when", Is::Flag, "true", "If not, the block is not there and takes no room"),
    k(ANY, "hidden", Is::Flag, "false", "Keeps its room and draws nothing"),
    k(ANY, "narrow", Is::Narrow, "", "Other values for a small screen or large text"),
    k(ANY, "on", Is::Call, "", "Runs on confirm. Whoever has it can be chosen"),
    k(ANY, "more", Is::Call, "", "Runs on menu_more"),
    k(ANY, "other", Is::Call, "", "Runs on menu_reset"),
    k(ANY, "focused", Is::Call, "", "Runs when it is chosen"),
    k(ANY, "turned", Is::Call, "", "function(by) for left and right"),
    k(ANY, "first", Is::Flag, "false", "Chosen at the beginning"),
    k(ANY, "stay", Is::Flag, "false", "If it vanishes, the nearest one is chosen"),
    k(ANY, "disabled", Is::Flag, "false", "Cannot be chosen"),
    k(ANY, "focus", Is::Table(FOCUS), "", "Its look while it is chosen"),
];
pub const SCREEN: &[Key] = &[
    k(ANY, "start", Is::Flag, "false", "There from the start of every scene without a script, values from store"),
    k(ANY, "begin", Is::Flag, "false", "The first menu: there when the game begins, not after restart"),
    k(ANY, "action", Is::Name(What::Action), "", "Opens without a script when this key is pressed, such as pause"),
    k(ANY, "event", Is::Text, "", "Opens without a script when this event is sent, such as won"),
    k(ANY, "modal", Is::Flag, "false", "Takes all keys, a display does not"),
    k(ANY, "pause", Is::Flag, "false", "Stops time"),
    k(ANY, "dim", Is::Number, "0", "Darkens the picture behind it"),
    k(ANY, "anchor", Is::Word(ANCHORS), "\"center\"", "Where it stands"),
    k(ANY, "margin", Is::Number, "0", "Distance from the edge of the screen"),
    k(ANY, "x", Is::Number, "0", "Moved to the right"),
    k(ANY, "y", Is::Number, "0", "Moved down"),
    k(ANY, "w", Is::Number, "", "The room there is, otherwise the width of the screen without margin"),
    k(ANY, "order", Is::Number, "0", "Larger is in front"),
    k(ANY, "back", Is::Back, "", "Function for back, false: not possible. Closes the screen without it"),
    k(ANY, "closed", Is::Call, "", "Runs when it closes"),
    k(ANY, "page", Is::Call, "", "function(by) for turning pages"),
    k(ANY, "time", Is::Number, "0.22", "Seconds to appear and to vanish"),
    k(ANY, "rise", Is::Number, "0", "Comes up from so far below"),
    k(ANY, "narrow", Is::Number, "1080", "With less room than this the narrow values of the blocks count"),
];

impl Key {
    pub fn is_call(&self) -> bool {
        matches!(self.is, Is::Call | Is::Back)
    }
    pub fn default(&self) -> Option<Value> {
        let line = format!("v = {}", self.default);
        line.parse::<toml::Table>().ok()?.remove("v")
    }
}
pub fn keys(kind: Kind) -> Vec<&'static Key> {
    let mut out: Vec<&Key> = vec![];
    for k in KEYS.iter().filter(|k| k.kinds.contains(&kind)) {
        if !out.iter().any(|o| o.name == k.name) {
            out.push(k);
        }
    }
    out
}
pub fn key(kind: Kind, name: &str) -> Option<&'static Key> {
    KEYS.iter().find(|k| k.name == name && k.kinds.contains(&kind))
}
pub fn screen_key(name: &str) -> Option<&'static Key> {
    SCREEN.iter().find(|k| k.name == name)
}
pub(crate) fn owners(name: &str) -> Vec<Kind> {
    let of = |kind: &&Kind| key(**kind, name).is_some();
    Kind::ALL.iter().filter(of).copied().collect()
}
pub fn default(kind: Kind, name: &str) -> Option<Value> {
    let themed = matches!(kind, Panel | Button) && matches!(name, "fill" | "line" | "edge" | "radius" | "soft");
    if themed { None } else { key(kind, name)?.default() }
}
