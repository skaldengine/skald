use std::{cell::RefCell, collections::BTreeMap};

pub type Counts = BTreeMap<&'static str, usize>;

thread_local! {
    static OPEN: RefCell<Option<Counts>> = const { RefCell::new(None) };
}

pub fn add(what: &'static str, n: usize) {
    OPEN.with_borrow_mut(|open| {
        if let Some(counts) = open {
            *counts.entry(what).or_default() += n;
        }
    });
}

pub fn during<T>(work: impl FnOnce() -> T) -> (T, Counts) {
    let before = OPEN.replace(Some(Counts::new()));
    let done = work();
    (done, OPEN.replace(before).unwrap_or_default())
}

pub fn count(what: &'static str, work: impl FnOnce()) -> usize {
    during(work).1.get(what).copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_happens_inside_counts() {
        add("step", 9);
        let ((), all) = during(|| {
            add("step", 2);
            add("step", 1);
        });
        assert_eq!((all["step"], count("step", || ())), (3, 0));
    }
}
