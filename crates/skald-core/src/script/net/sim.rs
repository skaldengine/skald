use super::{
    super::{
        R, Script,
        access::Shared,
        sim::{SimU, living},
    },
    SharedNet, seat, someone,
};
use mlua::{Function, LuaSerdeExt, UserDataFields, serde::SerializeOptions};

struct Allow(Function);

pub(in super::super) fn fields<F: UserDataFields<SimU>>(f: &mut F) {
    f.add_field_method_set("allow", |lua, _, f: Option<Function>| {
        match f {
            Some(f) => drop(lua.set_app_data(Allow(f))),
            None => drop(lua.remove_app_data::<Allow>()),
        }
        Ok(())
    });
}
impl Script {
    pub(super) fn wishes(&self, n: &SharedNet, w: &Shared) -> R<()> {
        let all = n.borrow_mut().wishes();
        let plain = SerializeOptions::new().serialize_none_to_null(false).serialize_unit_to_null(false);
        for (k, wish) in all {
            let (who, watches) = (seat(&n.borrow(), k), n.borrow().is_watcher(k));
            if who.is_none() || w.borrow().sim.is_none() {
                continue;
            }
            let odd = w.borrow().sim.as_ref().and_then(|l| l.sim.knows(&wish).err()).map(|e| e.to_string());
            let allow = self.lua.app_data_ref::<Allow>().map(|a| a.0.clone());
            let no = match allow {
                _ if watches => Some("who only watches cannot change anything".to_string()),
                _ if odd.is_some() => odd,
                Some(f) => {
                    let args = self.lua.to_value_with(&wish.args(), plain)?;
                    let (yes, why): (bool, Option<String>) = f.call((someone(&self.lua, who)?, wish.what(), args))?;
                    (!yes).then(|| why.unwrap_or_else(|| "the server does not allow this".into()))
                }
                None => None,
            };
            living(&self.lua, |l, _| {
                l.grant(k, &wish, no);
                Ok(())
            })?;
        }
        Ok(())
    }
}
