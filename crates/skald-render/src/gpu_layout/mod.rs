pub(crate) mod read;

use crate::gpu_types::{FrameGpu, InstanceGpu, MaterialGpu};
use read::{Cell, Code};

const PAIRS: &str = "
gpu_types.rs MeshGpu mesh_types.slang Mesh
gpu_types.rs PagesGpu mesh_types.slang Pages
gpu_types.rs InstanceGpu scene_types.slang Instance
gpu_types.rs MaterialGpu material_types.slang Material
gpu_types.rs TermGpu material_stack.slang Term
gpu_types.rs GroomGpu hair_types.slang Groom
gpu_types.rs UiItem ui_shapes.slang Item
gpu_types.rs UiFrame ui_shapes.slang UiFrame
gpu_types.rs FrameGpu scene_types.slang Frame
gpu_types.rs DecalGpu common_clear.slang Decal
gpu_types.rs Tread scene_types.slang Tread
gpu_types.rs MistGpu scene_types.slang Mist
frame/mist_map.rs MistMapGpu scene_types.slang MistMap
gpu_types.rs Stamp trail.slang Stamp
gpu_types.rs WaterSetGpu water_types.slang Set
fields/crowd.rs Walker field_types.slang Walker
fields/crowd.rs Gait field_types.slang Gait
fields/mod.rs Seed field_types.slang Seed
fields/store.rs KindGpu field_types.slang Kind
fields/store.rs FieldGpu field_types.slang Field
frame/sieve.rs SieveGpu geometry_lists.slang Sieve
frame/geometry.rs GeoPush geometry_lists.slang Push
frame/cards.rs Push cards.slang Push
frame/cards.rs Save bare.slang Save
frame/pyramid.rs HzbPush hzb.slang HzbPush
frame/contact.rs Push contact_trace.slang Push
frame/lighting.rs Push rt_parts.slang Push
frame/portraits/bake.rs BakePush portrait_bake.slang Push
frame/portraits/mod.rs PortraitGpu portrait_types.slang Portrait
frame/plan.rs StripGpu plan_types.slang Strip
frame/plan.rs PlanGpu plan_types.slang Plan
frame/tally.rs TallyPush tally.slang Push
frame/tracks/mod.rs TrailPush trail.slang Push
frame/bend.rs Push own_bend.slang Push
frame/compute.rs Push own_cells_step.slang Push
frame/compute/specks.rs Push own_specks_step.slang Push
frame/screens/mod.rs Push own_screen_step.slang Push
frame/shade/gpu.rs SightGpu raster_sight.slang Sight
frame/shade/gpu.rs CascadeGpu shadow_types.slang Cascade
frame/shade/gpu.rs ShadesGpu shadow_types.slang Shades
frame/shade/lamps.rs LampMapGpu shadow_types.slang LampMap
frame/shade/lamps.rs LampFaceGpu shadow_types.slang LampFace
frame/raster/water/bed.rs Bank raster_water_types.slang Bank
frame/raster/water/bed.rs Pool raster_water_types.slang Pool
frame/raster/water/pieces.rs Piece raster_water_types.slang Piece
frame/ui.rs UiPush ui_shapes.slang Push
frame/volumes.rs Vol effect_volume.slang Vol
frame/develop/data.rs DevelopGpu develop_data.slang Develop
frame/develop/mod.rs Push develop_types.slang Push
frame/effects/mod.rs Push effect_types.slang Push
frame/effects/pool.rs World effect_types.slang FxWorld
frame/effects/pool.rs HomeGpu effect_types.slang FxHome
view/effects.rs EffectKind effect_types.slang FxKind
view/effects.rs EffectBatch effect_types.slang FxBatch
view/effects.rs EffectGust effect_types.slang FxGust
frame/figures/mod.rs SkinPush skin.slang SkinPush
frame/figures/mod.rs Fur skin.slang Fur
frame/figures/mod.rs DrapePush cloth.slang DrapePush
frame/figures/mod.rs MorphPush morph.slang MorphPush
frame/flow/mod.rs Push flow_types.slang Push
frame/flow/slot.rs GridGpu flow_grid.slang FlowGrid
frame/flat/mod.rs FlatGpu flat_types.slang Flat
frame/flat/finish.rs FinishPush flat_post.slang Push
frame/glass/mod.rs Set glass_types.slang Set
frame/hair/gpu.rs HairGpu hair_types.slang Hair
frame/hair/gpu.rs HairPush hair_types.slang HairPush
frame/indirect/data.rs RoomGpu indirect_types.slang Room
frame/indirect/data.rs IndirectGpu indirect_types.slang Indirect
frame/post/mod.rs PostPush post_types.slang Push
frame/upscale/fsr.rs Push fsr_types.slang Push
frame/water/mod.rs WaterPush water_types.slang Push
frame/water/cover.rs Stretch water_cover.slang Stretch
frame/water/cover.rs CoverPush water_cover.slang CoverPush
frame/water/ocean.rs OceanGpu water_ocean.slang Ocean
frame/water/ocean.rs TrailGpu water_ocean.slang OceanTrail
frame/water/ocean.rs Push water_ocean_step.slang Step
frame/water/river.rs RiverPush river_types.slang Push
frame/water/swash.rs LiveGpu water_live.slang Live
frame/water/swash.rs TideGpu water_live.slang Tide
frame/weather/clouds.rs Push cloud_view.slang Push
frame/weather/rain.rs Push rain.slang Push
frame/weather/roof.rs Push roof_trace.slang Push
lamps/gpu.rs LightGpu lamp_types.slang Light
lamps/gpu.rs LampsGpu lamp_types.slang Lamps
lamps/gpu.rs PatchGpu lamp_types.slang Patch
land/look.rs LandGpu land_types.slang LandLook
res/face.rs FaceGpu face.slang Face
view/air.rs AirGpu air_types.slang Air
view/cards.rs CardGpu cards.slang Card
view/contact.rs ContactGpu contact_types.slang Contact
view/effects.rs EffectGust flow_grid.slang FlowGust
view/flow.rs FlowSource flow_grid.slang FlowSource
view/flat.rs SpriteGpu flat_types.slang Sprite
view/flat.rs GlimGpu flat_types.slang Glim
view/flat_spark.rs SparkBurst flat_spark.slang Burst
view/plan.rs PlanLine plan_types.slang PlanLine
water/course.rs WRow water_types.slang WRow
water/live.rs Hull water_live.slang Hull
water/sea/wind.rs Bin water_ocean.slang OceanBin
water/mod.rs WaterGpu water_types.slang Water
";
const PUSH: usize = 128;

fn size(all: &[Cell]) -> usize {
    let end = all.iter().fold(0usize, |at, c| at.next_multiple_of(c.size) + c.size);
    end.next_multiple_of(all.iter().map(|c| c.size).max().unwrap_or(1))
}

#[test]
fn shaders_read_every_field_where_it_was_written() {
    let (rust, slang) = (Code::read("src", "rs"), Code::read("../../shaders", "slang"));
    let mut wrong = vec![];
    for pair in PAIRS.lines().filter(|l| !l.is_empty()) {
        let [rf, rn, sf, sn] = pair.split(' ').collect::<Vec<_>>()[..] else { panic!("{pair}") };
        let (a, b) = (rust.cells(rf, rn), slang.cells(sf, sn));
        if let Some((a, b)) = a.iter().zip(&b).find(|(a, b)| (a.size, a.float) != (b.size, b.float)) {
            wrong.push(format!("{rf} {rn}: '{}' does not fit '{}' in {sf} {sn}", a.name, b.name));
        } else if a.len() != b.len() {
            wrong.push(format!("{rf} {rn} has {} bytes, {sf} {sn} has {}", size(&a), size(&b)));
        }
        if rn.ends_with("Push") && size(&a) > PUSH {
            wrong.push(format!("{rf} {rn} has {} bytes, a push constant may have {PUSH}", size(&a)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let sizes = ["FrameGpu", "InstanceGpu", "MaterialGpu"].map(|n| size(&rust.cells("gpu_types.rs", n)));
    assert_eq!(sizes, [size_of::<FrameGpu>(), size_of::<InstanceGpu>(), size_of::<MaterialGpu>()]);
}

#[test]
fn flags_mean_the_same_on_both_sides() {
    let (rust, slang) = (Code::read("src", "rs").flags(), Code::read("../../shaders", "slang").flags());
    let both: Vec<_> = rust.iter().filter_map(|(n, a)| Some((n, a, slang.get(n)?))).collect();
    assert!(both.len() > 12, "only {} flags were found", both.len());
    for (n, a, b) in both {
        assert_eq!(a, b, "{n}");
    }
    let mut used: u32 = 7 << 8 | 31 << 16;
    let mut all = slang;
    all.extend(rust);
    for (n, bit) in all.iter().filter(|(n, _)| n.starts_with("I_")) {
        assert!(used & bit == 0, "{n} lies on another flag");
        used |= bit;
    }
}

const IN_A_BROWSER: [(&str, &str); 18] = [
    ("scene_types.slang", "Frame"),
    ("scene_types.slang", "Instance"),
    ("scene_types.slang", "Tread"),
    ("mesh_types.slang", "Mesh"),
    ("mesh_types.slang", "Pages"),
    ("mesh_types.slang", "Cluster"),
    ("mesh_types.slang", "Vertex"),
    ("mesh_types.slang", "SkinnedVertex"),
    ("material_types.slang", "Material"),
    ("lamp_types.slang", "Light"),
    ("lamp_types.slang", "Lamps"),
    ("lamp_types.slang", "Patch"),
    ("air_types.slang", "Air"),
    ("plan_types.slang", "Plan"),
    ("flat_pool.slang", "Pool"),
    ("raster_water_types.slang", "Bank"),
    ("raster_water_types.slang", "Piece"),
    ("raster_water_types.slang", "Pool"),
];
#[test]
fn a_browser_reads_the_same_places_without_64_bit_numbers() {
    let slang = Code::read("../../shaders", "slang");
    for (file, name) in IN_A_BROWSER {
        let all = slang.cells(file, name);
        let mut at = 0;
        for c in &all {
            assert_eq!(at % c.size, 0, "{file} {name}: put a uint in front of '{}'", c.name);
            at += c.size;
        }
        assert_eq!(at, size(&all), "{file} {name}: fill it up to a multiple of 8 bytes");
    }
}
#[test]
fn a_browser_finds_the_chunks_behind_the_lists_of_pages() {
    let cells = Code::read("../../shaders", "slang").cells("mesh_types.slang", "Pages");
    let before: usize = cells.iter().take_while(|c| !c.name.starts_with("chunks")).map(|c| c.size).sum();
    let text = include_str!("../../../../shaders/scene_access.slang");
    assert!(text.contains(&format!("CHUNKS_BEGIN = {before};")), "CHUNKS_BEGIN has to be {before}");
}
