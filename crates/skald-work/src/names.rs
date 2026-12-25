use std::{
    collections::HashSet,
    sync::{Mutex, PoisonError},
};

static NAMES: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);

pub fn name(text: &str) -> &'static str {
    let mut all = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    let all = all.get_or_insert_default();
    if let Some(n) = all.get(text) {
        return n;
    }
    let n: &'static str = Box::leak(text.into());
    all.insert(n);
    n
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_address_per_text() {
        let a = super::name(&String::from("scripts/a.luau:12"));
        assert!(std::ptr::eq(a, super::name(&format!("scripts/{}.luau:12", "a"))));
        assert_eq!(a, "scripts/a.luau:12");
    }
}
