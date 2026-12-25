//! `ui:shader`: ein Rechteck der Oberfläche, das ein Shader des Spiels zeichnet, siehe docs/en/shaders.md.
use super::{
    access::{attempt, table_or},
    error::err,
    shade::values,
    ui::UiU,
    ui_kit::picture,
};
use mlua::{BorrowedStr, Table, UserDataMethods, Value};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct More {
    color: Option<[f32; 4]>,
    /// Ein Bild wie bei `ui:image`
    image: Option<String>,
}
type Given<'a> = (BorrowedStr, f32, f32, f32, f32, Option<Value>, Option<Table>);

pub(super) fn methods<M: UserDataMethods<UiU>>(m: &mut M) {
    m.add_method("shader", |lua, _, (n, x, y, wide, high, v, o): Given| {
        let (v, o): (_, More) = (values(lua, "ui:shader", v)?.unwrap_or_default(), table_or(lua, o)?);
        attempt(lua, |w| {
            w.check_ui(&n, &v).map_err(|e| err(e.context("ui:shader")))?;
            let s = o.image.map(|n| picture(w, &n)).transpose()?;
            w.ui.shader([x, y, wide, high], &n, v, o.color.unwrap_or([1.0; 4]), s.as_ref());
            Ok(())
        })
    });
}
