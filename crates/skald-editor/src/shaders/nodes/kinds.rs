//! Alle Knoten, die es gibt. Es sind mit Absicht wenige: Wer mehr braucht, schreibt den Text selbst weiter.
use crate::{inspector::hints::Hint, theme::icons};

/// Eine Zahl, oder drei: eine Farbe, ein Ort
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ty {
    One,
    Three,
    /// Was hineinkommt, bestimmt es
    Any,
}
use Ty::*;
/// Was gilt, wenn an einem Eingang nichts steht
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Base {
    Number(f32),
    /// Slang, und wie es heißt
    Code(&'static str, &'static str),
    /// Es bleibt, wie das Material es sagt
    Material,
}
use Base::*;
#[derive(Debug)]
pub struct In {
    pub key: &'static str,
    pub ty: Ty,
    pub base: Base,
    pub hint: Hint,
    pub help: &'static str,
}
#[derive(Debug)]
pub struct Kind {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub help: &'static str,
    pub ins: &'static [In],
    /// Der erste gilt, wenn niemand einen nennt
    pub outs: &'static [(&'static str, Ty)],
    /// Schlüssel, die sich nicht verbinden lassen: Name, Aussehen, Erklärung
    pub more: &'static [(&'static str, Hint, &'static str)],
}
const fn input(key: &'static str, ty: Ty, base: Base, hint: Hint, help: &'static str) -> In {
    In { key, ty, base, hint, help }
}
const FREE: Hint = Hint::Step(0.01, "");
const PART: Hint = Hint::Range(0.0, 1.0, "");
const HERE: In = input("at", Three, Code("p.local", "place on the thing"), FREE, "Where to look, in metres");
const SCALE: In = input("scale", One, Number(4.0), FREE, "How many per metre");
const NOTE: (&str, Hint, &str) = ("note", Hint::Auto, "What it does, for whoever turns it");
/// So heißt der Ausgang des Ganzen
pub const END: &str = "surface";
pub const OPS: &[&str] = &["add", "subtract", "multiply", "divide", "smaller", "larger", "power"];

pub static KINDS: &[Kind] = &[
    Kind {
        id: "value",
        title: "Value",
        icon: icons::SLIDERS_HORIZONTAL,
        help: "A number that materials, scenes and scripts can set",
        ins: &[],
        outs: &[("", One)],
        more: &[("value", FREE, "Its default"), ("from", FREE, "Limits of the slider"), ("to", FREE, ""), NOTE],
    },
    Kind {
        id: "color",
        title: "Colour",
        icon: icons::PALETTE,
        help: "A colour that materials, scenes and scripts can set",
        ins: &[],
        outs: &[("", Three)],
        more: &[("value", Hint::Color, "Its default"), NOTE],
    },
    Kind {
        id: "texture",
        title: "Texture",
        icon: icons::IMAGE,
        help: "A texture set, laid on from three sides. A material names it under its values",
        ins: &[input("size", One, Number(1.0), FREE, "Width of the picture in metres")],
        outs: &[("color", Three), ("height", One), ("rough", One)],
        more: &[NOTE],
    },
    Kind {
        id: "time",
        title: "Time",
        icon: icons::CLOCK,
        help: "Seconds, they run on and on",
        ins: &[input("speed", One, Number(1.0), FREE, "2 is twice as fast")],
        outs: &[("", One)],
        more: &[],
    },
    Kind {
        id: "place",
        title: "Place",
        icon: icons::MAP_PIN,
        help: "Where this point is, on the thing and in the world",
        ins: &[],
        outs: &[("local", Three), ("world", Three), ("height", One), ("up", One), ("distance", One), ("random", One)],
        more: &[],
    },
    Kind {
        id: "noise",
        title: "Noise",
        icon: icons::WAVES,
        help: "Soft patches, 0 to 1",
        ins: &[HERE, SCALE],
        outs: &[("", One)],
        more: &[],
    },
    Kind {
        id: "clouds",
        title: "Clouds",
        icon: icons::CLOUD,
        help: "Patches with ever smaller ones in them, 0 to 1",
        ins: &[HERE, SCALE],
        outs: &[("", One)],
        more: &[],
    },
    Kind {
        id: "cells",
        title: "Cells",
        icon: icons::HEXAGON,
        help: "Stones, scales, cracks: the distance to the middle of a cell and to its edge",
        ins: &[HERE, SCALE],
        outs: &[("middle", One), ("edge", One)],
        more: &[],
    },
    Kind {
        id: "stripes",
        title: "Stripes",
        icon: icons::LIST,
        help: "Up and down between 0 and 1",
        ins: &[input("at", One, Code("p.local.y", "height on the thing"), FREE, "Along what they follow"), SCALE],
        outs: &[("", One)],
        more: &[],
    },
    Kind {
        id: "rim",
        title: "Rim",
        icon: icons::CIRCLE,
        help: "1 where the surface turns away from the eye, 0 in the middle. Also called Fresnel",
        ins: &[input("power", One, Number(3.0), FREE, "Higher makes it narrower")],
        outs: &[("", One)],
        more: &[],
    },
    Kind {
        id: "mix",
        title: "Mix",
        icon: icons::INTERSECT,
        help: "Between two colours",
        ins: &[
            input("a", Three, Number(0.0), Hint::Color, "Where by is 0"),
            input("b", Three, Number(1.0), Hint::Color, "Where by is 1"),
            input("by", One, Number(0.5), PART, "How much of b, 0 to 1"),
        ],
        outs: &[("", Three)],
        more: &[],
    },
    Kind {
        id: "math",
        title: "Compute",
        icon: icons::CALCULATOR,
        help: "Two numbers or colours become one",
        ins: &[input("a", Any, Number(0.0), FREE, ""), input("b", Any, Number(1.0), FREE, "")],
        outs: &[("", Any)],
        more: &[("op", Hint::Choice(OPS), "What to do with them")],
    },
    Kind {
        id: "range",
        title: "Range",
        icon: icons::ARROWS_IN_LINE_HORIZONTAL,
        help: "0 up to from, 1 beyond to, soft in between. With from above to it is the other way round",
        ins: &[
            input("x", One, Number(0.5), FREE, "What to look at"),
            input("from", One, Number(0.0), FREE, "0 here"),
            input("to", One, Number(1.0), FREE, "1 here"),
        ],
        outs: &[("", One)],
        more: &[],
    },
    Kind {
        id: END,
        title: "Surface",
        icon: icons::GRAPHICS_CARD,
        help: "What the shader draws. Whatever is left out stays as the material says",
        ins: &[
            input("color", Three, Material, Hint::Color, "Colour without light"),
            input("rough", One, Material, PART, "0 is a mirror, 1 is chalk"),
            input("metal", One, Material, PART, "1 is metal"),
            input("glow", Three, Material, Hint::Bright, "Light it gives off, also above 1"),
            input("opacity", One, Material, PART, "0 is not there, 1 hides what is behind. The material needs a veil"),
            input("hole", One, Material, PART, "Above 0.5 there is nothing, and light falls through"),
            input("push", One, Material, FREE, "Moves the surface outwards, in metres. The material needs reach"),
        ],
        outs: &[],
        more: &[],
    },
];
pub fn find(id: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|k| k.id == id)
}
impl Kind {
    pub fn is_end(&self) -> bool {
        self.id == END
    }
    pub fn input(&self, key: &str) -> Option<&'static In> {
        self.ins.iter().find(|i| i.key == key)
    }
    /// Der Ausgang, der am besten zu diesem Eingang passt
    pub fn out_for(&self, ty: Ty) -> Option<&'static str> {
        let same = self.outs.iter().find(|o| o.1 == ty);
        same.or(self.outs.first()).map(|o| o.0)
    }
}
