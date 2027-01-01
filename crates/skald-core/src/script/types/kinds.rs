use super::{
    super::{
        Ent, camera, car, effects, env, flat, flat_map, input, land, nav, net, physics, settings, sim, sound, story,
        tape, time, traffic, ui, video, water, weather, world,
    },
    members::Members,
};

macro_rules! all {
    ($($short:literal $name:literal $kind:ty,)*) => {
        pub(super) const KINDS: &[(&str, &str)] = &[$(($short, $name)),*];
        pub(super) fn kinds() -> Vec<(&'static str, Members)> {
            vec![$(($name, Members::of::<$kind>())),*]
        }
    };
}
all! {
    "Ent" "Object" Ent,
    "WorldU" "World" world::WorldU,
    "CamU" "Cam" camera::CamU,
    "InputU" "Input" input::InputU,
    "TimeU" "Time" time::TimeU,
    "FxU" "Effects" effects::FxU,
    "UiU" "Ui" ui::UiU,
    "VideoU" "Video" video::VideoU,
    "AudioU" "Audio" sound::AudioU,
    "MusicU" "Music" sound::MusicU,
    "CanvasU" "Canvas" flat::CanvasU,
    "MapU" "TileMap" flat_map::MapU,
    "NavU" "Nav" nav::NavU,
    "NetU" "Net" net::NetU,
    "PlayerU" "Player" net::player::PlayerU,
    "InputOf" "PlayerInput" net::player::InputOf,
    "StateU" "SharedState" net::value::StateU,
    "EntNet" "ObjectNet" net::value::EntNet,
    "EnvU" "Env" env::EnvU,
    "WeatherU" "Weather" weather::WeatherU,
    "SkyU" "Sky" weather::SkyU,
    "PoolU" "Pool" water::PoolU,
    "SplineU" "Spline" land::SplineU,
    "CarRef" "Car" car::CarRef,
    "Course" "Track" car::course::Course,
    "TrafficU" "Traffic" traffic::TrafficU,
    "JointU" "Joint" physics::JointU,
    "VolumeU" "Volume" physics::VolumeU,
    "VehicleU" "Vehicle" physics::VehicleU,
    "SettingsU" "Settings" settings::SettingsU,
    "SimU" "Sim" sim::SimU,
    "ParamU" "SimValues" sim::ParamU,
    "TapeU" "Tape" tape::TapeU,
    "FactsU" "Facts" story::FactsU,
    "LanguageU" "Language" story::LanguageU,
}
