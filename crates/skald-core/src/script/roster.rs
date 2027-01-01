use super::{
    camera, car, effects, entity, env, flat, flat_map, input, land, nav, net, physics, settings, sim, sound, story,
    tape, time, traffic, ui, video, water, weather, world,
};
use mlua::{
    AnyUserData, FromLua, FromLuaMulti, IntoLua, IntoLuaMulti, Lua, Result, UserData, UserDataFields, UserDataMethods,
};

pub(super) struct Kind {
    pub name: &'static str,
    pub is: fn(&AnyUserData) -> bool,
    pub listing: fn() -> Listing,
}
const fn kind<T: UserData + 'static>(name: &'static str) -> Kind {
    Kind { name, is: |u| u.is::<T>(), listing: listing::<T> }
}

pub(super) const KINDS: &[Kind] = &[
    kind::<entity::Ent>("Object"),
    kind::<world::WorldU>("World"),
    kind::<env::EnvU>("Env"),
    kind::<weather::WeatherU>("Weather"),
    kind::<weather::SkyU>("Sky"),
    kind::<camera::CamU>("Cam"),
    kind::<input::InputU>("Input"),
    kind::<time::TimeU>("Time"),
    kind::<sound::AudioU>("Audio"),
    kind::<sound::MusicU>("Music"),
    kind::<ui::UiU>("Ui"),
    kind::<video::VideoU>("Video"),
    kind::<effects::FxU>("Effects"),
    kind::<nav::NavU>("Nav"),
    kind::<settings::SettingsU>("Settings"),
    kind::<story::FactsU>("Facts"),
    kind::<story::LanguageU>("Language"),
    kind::<tape::TapeU>("Tape"),
    kind::<flat::CanvasU>("Canvas"),
    kind::<flat_map::MapU>("TileMap"),
    kind::<sim::SimU>("Sim"),
    kind::<sim::ParamU>("SimValues"),
    kind::<car::CarRef>("Car"),
    kind::<car::Course>("Track"),
    kind::<land::SplineU>("Spline"),
    kind::<traffic::TrafficU>("Traffic"),
    kind::<water::PoolU>("Pool"),
    kind::<physics::JointU>("Joint"),
    kind::<physics::VolumeU>("Volume"),
    kind::<physics::VehicleU>("Vehicle"),
    kind::<net::NetU>("Net"),
    kind::<net::PlayerU>("Player"),
    kind::<net::InputOf>("PlayerInput"),
    kind::<net::StateU>("SharedState"),
    kind::<net::EntNet>("ObjectNet"),
];

pub(super) fn kind_of(u: &AnyUserData) -> Option<&'static Kind> {
    KINDS.iter().find(|k| (k.is)(u))
}

#[derive(Debug, Default)]
pub(super) struct Listing {
    pub fields: Vec<String>,
    pub settable: Vec<String>,
    pub methods: Vec<String>,
}
fn listing<T: UserData>() -> Listing {
    let mut l = Listing::default();
    T::add_fields(&mut l);
    T::add_methods(&mut l);
    l
}
fn note(list: &mut Vec<String>, name: impl Into<String>) {
    let name = name.into();
    if !name.starts_with('_') && !list.contains(&name) {
        list.push(name);
    }
}

impl<T> UserDataFields<T> for Listing {
    fn add_field<V: IntoLua + 'static>(&mut self, name: impl Into<String>, _: V) {
        note(&mut self.fields, name);
    }
    fn add_field_method_get<M, R>(&mut self, name: impl Into<String>, _: M)
    where
        M: Fn(&Lua, &T) -> Result<R> + 'static,
        R: IntoLua,
    {
        note(&mut self.fields, name);
    }
    fn add_field_method_set<M, A>(&mut self, name: impl Into<String>, _: M)
    where
        M: FnMut(&Lua, &mut T, A) -> Result<()> + 'static,
        A: FromLua,
    {
        note(&mut self.settable, name);
    }
    fn add_field_function_get<F, R>(&mut self, name: impl Into<String>, _: F)
    where
        F: Fn(&Lua, AnyUserData) -> Result<R> + 'static,
        R: IntoLua,
    {
        note(&mut self.fields, name);
    }
    fn add_field_function_set<F, A>(&mut self, name: impl Into<String>, _: F)
    where
        F: FnMut(&Lua, AnyUserData, A) -> Result<()> + 'static,
        A: FromLua,
    {
        note(&mut self.settable, name);
    }
    fn add_meta_field<V: IntoLua + 'static>(&mut self, _: impl Into<String>, _: V) {}
    fn add_meta_field_with<F, R>(&mut self, _: impl Into<String>, _: F)
    where
        F: FnOnce(&Lua) -> Result<R> + 'static,
        R: IntoLua,
    {
    }
}

impl<T> UserDataMethods<T> for Listing {
    fn add_method<M, A, R>(&mut self, name: impl Into<String>, _: M)
    where
        M: Fn(&Lua, &T, A) -> Result<R> + 'static,
        A: FromLuaMulti,
        R: IntoLuaMulti,
    {
        note(&mut self.methods, name);
    }
    fn add_method_mut<M, A, R>(&mut self, name: impl Into<String>, _: M)
    where
        M: FnMut(&Lua, &mut T, A) -> Result<R> + 'static,
        A: FromLuaMulti,
        R: IntoLuaMulti,
    {
        note(&mut self.methods, name);
    }
    fn add_function<F, A, R>(&mut self, name: impl Into<String>, _: F)
    where
        F: Fn(&Lua, A) -> Result<R> + 'static,
        A: FromLuaMulti,
        R: IntoLuaMulti,
    {
        note(&mut self.methods, name);
    }
    fn add_function_mut<F, A, R>(&mut self, name: impl Into<String>, _: F)
    where
        F: FnMut(&Lua, A) -> Result<R> + 'static,
        A: FromLuaMulti,
        R: IntoLuaMulti,
    {
        note(&mut self.methods, name);
    }
    fn add_meta_method<M, A, R>(&mut self, _: impl Into<String>, _: M)
    where
        M: Fn(&Lua, &T, A) -> Result<R> + 'static,
        A: FromLuaMulti,
        R: IntoLuaMulti,
    {
    }
    fn add_meta_method_mut<M, A, R>(&mut self, _: impl Into<String>, _: M)
    where
        M: FnMut(&Lua, &mut T, A) -> Result<R> + 'static,
        A: FromLuaMulti,
        R: IntoLuaMulti,
    {
    }
    fn add_meta_function<F, A, R>(&mut self, _: impl Into<String>, _: F)
    where
        F: Fn(&Lua, A) -> Result<R> + 'static,
        A: FromLuaMulti,
        R: IntoLuaMulti,
    {
    }
    fn add_meta_function_mut<F, A, R>(&mut self, _: impl Into<String>, _: F)
    where
        F: FnMut(&Lua, A) -> Result<R> + 'static,
        A: FromLuaMulti,
        R: IntoLuaMulti,
    {
    }
}
