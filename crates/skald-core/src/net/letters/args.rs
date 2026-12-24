//! Werte, die eine Nachricht eines Skripts mitbringt.
use skald_net::{
    bits::{Got, Reader, Writer},
    share::{Kind, Texts, Value},
};

/// `nil` am Ende oder dazwischen ist erlaubt und kostet ein Bit
pub fn write_args(w: &mut Writer, kinds: &[Kind], args: &[Value]) {
    let mut texts = Texts::default();
    for (k, v) in kinds.iter().zip(args) {
        let mut old = vec![0; k.cells()];
        k.blank(&mut old);
        let mut new = old.clone();
        let some = *v != Value::None && k.pack(v, &mut texts, &mut new).is_ok();
        w.bit(some);
        if some {
            k.write(w, &old, &new, &texts);
        }
    }
}
pub fn read_args(r: &mut Reader, kinds: &[Kind]) -> Got<Vec<Value>> {
    let mut texts = Texts::default();
    let one = |k: &Kind| {
        if !r.bit()? {
            return Ok(Value::None);
        }
        let mut old = vec![0; k.cells()];
        k.blank(&mut old);
        let mut new = old.clone();
        k.read(r, &old, &mut new, &mut texts)?;
        Ok(k.unpack(&new, &texts))
    };
    kinds.iter().map(one).collect()
}
