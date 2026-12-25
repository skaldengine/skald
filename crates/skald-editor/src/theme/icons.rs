//! Welches Symbol wofür steht, damit dieselbe Sache überall gleich aussieht.
pub use egui_phosphor::regular::*;

/// Symbol zur Art eines Dings in der Szene
pub fn of_kind(kind: &str) -> &'static str {
    match kind {
        "entity" | "object" => CUBE,
        "character" => PERSON_SIMPLE_RUN,
        "light" => LIGHTBULB,
        "fire" => FIRE,
        "mist" => CLOUD_FOG,
        "decal" => STICKER,
        "indoor" => HOUSE,
        "joint" => LINK,
        "rope" => LINE_SEGMENTS,
        "cloth" => FLAG_BANNER,
        "volume" => WIND,
        "vehicle" | "traffic" => CAR,
        "scatter" => TREE,
        "place" => STACK,
        "prefab" => PACKAGE,
        "zone" => BOUNDING_BOX,
        "water" => WAVES,
        "sound" => SPEAKER_HIGH,
        "camera" => VIDEO_CAMERA,
        "env" => SUN_HORIZON,
        "group" => FOLDER,
        "compute" => GRID_FOUR,
        "screen" => FRAME_CORNERS,
        _ => CIRCLE_DASHED,
    }
}
