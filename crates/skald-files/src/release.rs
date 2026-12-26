pub const RELEASE: &str = match option_env!("SKALD_NIGHTLY") {
    Some(is) if !is.is_empty() => "nightly",
    _ => env!("CARGO_PKG_VERSION"),
};
