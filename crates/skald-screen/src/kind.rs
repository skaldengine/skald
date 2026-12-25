use std::fmt;

macro_rules! kinds {
    ($($kind:ident $name:literal $help:literal;)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
        pub enum Kind { $($kind),* }
        impl Kind {
            pub const ALL: &'static [Self] = &[$(Self::$kind),*];
            pub fn name(self) -> &'static str {
                match self { $(Self::$kind => $name),* }
            }
            pub fn help(self) -> &'static str {
                match self { $(Self::$kind => $help),* }
            }
        }
    };
}
kinds! {
    Column "column" "Children below each other";
    Row "row" "Children beside each other";
    Stack "stack" "Children on top of each other";
    Grid "grid" "Children in columns of equal width";
    Scroll "scroll" "Children below each other, more than there is room for";
    List "list" "One child, repeated for every entry of a list";
    Panel "panel" "A column with the look of [box.panel]";
    Button "button" "Can be chosen and runs a function";
    Text "text" "Words";
    Hint "hint" "The key of an action and a word";
    Icon "icon" "A sign from ui.toml";
    Image "image" "A picture from the folder ui/";
    Rule "rule" "A thin line";
    Bar "bar" "A bar that is full at 1";
    Space "space" "An empty place";
    Fill "fill" "Takes the rest of a row or a column";
    Custom "custom" "Drawn by a function of the script";
    Slot "slot" "Blocks that a function of the script returns";
}
impl Kind {
    pub fn find(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.name() == name)
    }
    pub fn holds(self) -> bool {
        use Kind::*;
        matches!(self, Column | Row | Stack | Grid | Scroll | List | Panel | Button)
    }
    pub fn needs(self) -> &'static [&'static str] {
        match self {
            Self::Text => &["text"],
            Self::Hint => &["action", "text"],
            Self::Icon => &["icon"],
            Self::Image => &["image"],
            Self::Bar => &["value"],
            Self::List => &["each"],
            Self::Custom => &["draw"],
            Self::Slot => &["make"],
            _ => &[],
        }
    }
}
impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
