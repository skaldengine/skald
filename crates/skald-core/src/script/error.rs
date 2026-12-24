//! Fehler auf dem Weg zwischen Rust und Luau, in beide Richtungen als lesbarer Satz.
use super::R;

/// Fehler mit diesem Text ans Skript
pub(super) fn bad<T>(m: impl std::fmt::Display) -> R<T> {
    Err(mlua::Error::runtime(m.to_string()))
}
pub(super) fn err(e: anyhow::Error) -> mlua::Error {
    mlua::Error::runtime(format!("{e:#}"))
}
/// Fehlertext ohne Rust-Innereien: Datei, Zeile, Ursache, Aufrufkette.
pub(super) fn clean(e: mlua::Error) -> anyhow::Error {
    let s = e.to_string();
    let mut out = vec![];
    for l in s.lines() {
        let l = l.trim().trim_start_matches("runtime error: ").trim_start_matches("syntax error: ");
        if l.is_empty()
            || l == "stack traceback:"
            || l.starts_with("[C]")
            || l.contains("skald/prelude.luau") && out.len() > 1
            || l.contains("skald/store.luau") && !out.is_empty()
        {
            continue;
        }
        out.push(l.to_string());
    }
    out.dedup();
    anyhow::anyhow!(out.join("\n  "))
}
