mod copy;
mod declared;
mod fields;
mod gather;
mod names;
mod notes;
mod place;

#[cfg(test)]
mod tests;

pub use declared::declared;
pub use gather::{Found, gather};
pub(super) use {
    fields::{fields, methods},
    place::{turned, yaw_of},
};

pub(super) const OWN: &[(&str, &str)] = &[
    ("skald/component", include_str!("../../../lua/component.luau")),
    ("skald/component/kind", include_str!("../../../lua/component/kind.luau")),
    ("skald/component/field", include_str!("../../../lua/component/field.luau")),
    ("skald/component/life", include_str!("../../../lua/component/life.luau")),
    ("skald/component/keep", include_str!("../../../lua/component/keep.luau")),
    ("skald/component/turns", include_str!("../../../lua/component/turns.luau")),
    ("skald/signals", include_str!("../../../lua/signals.luau")),
];
