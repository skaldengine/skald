//! Modelle der Startspiele: hier steht die Liste, gebaut wird in den Dateien daneben. `mesh`, `stones` und `tree` nimmt
//! auch der Vorrat an Modellen (`skald-props`).
mod arms;
mod beasts;
mod board;
mod bridge;
mod camp;
mod crystal;
mod folk;
mod ground;
mod guns;
mod hall;
mod kart;
mod lanes;
mod meadow;
pub mod mesh;
mod parts;
mod pitch;
mod puppet;
mod sky;
mod solid;
mod stage;
pub mod stones;
mod town;
mod trades;
pub mod tree;
mod works;
mod yard;

use anyhow::{Context, Result};
use glam::{Vec2, Vec3};
use meadow::meadow;
use rayon::prelude::*;
use skald_asset::RawMesh;
use sky::island;
use std::path::Path;
use stones::{column, menhir, rock};
use tree::tree;

type Make = fn() -> RawMesh;
#[rustfmt::skip]
const ALL: &[(&str, Make)] = &[
    ("terrain", ground::terrain),
    ("mountains", ground::mountains),
    ("rock0", || rock(3, Vec3::new(0.95, 0.70, 0.80), 44)),
    ("rock1", || rock(8, Vec3::new(0.70, 0.62, 0.95), 44)),
    ("rock2", || rock(14, Vec3::new(1.10, 0.52, 0.85), 44)),
    ("menhir0", || menhir(1, Vec3::new(0.56, 1.45, 0.32))),
    ("menhir1", || menhir(5, Vec3::new(0.46, 1.62, 0.36))),
    ("menhir2", || menhir(9, Vec3::new(0.68, 1.22, 0.30))),
    ("column", || column(2, None)),
    ("column_broken", || column(6, Some(1.7))),
    ("lintel", stones::lintel),
    ("pedestal", stones::pedestal),
    ("stairs", bridge::stairs),
    ("bridge", bridge::bridge),
    ("slab", bridge::slab),
    ("crystal", crystal::crystal),
    ("meadow0", || meadow(2, 0)),
    ("meadow1", || meadow(5, 9)),
    ("tree0", || tree(1, 9.5)),
    ("tree1", || tree(4, 7.0)),
    ("wanderer", puppet::puppet),
    // Halle
    ("floor", hall::floor), ("wall", hall::wall), ("gate", hall::gate), ("door", hall::door),
    ("pillar", hall::pillar), ("strip", hall::strip), ("steps", hall::steps), ("grate", hall::grate),
    ("rail", hall::rail), ("runwall", hall::runwall), ("crate", hall::crate_), ("button", hall::button),
    ("knob", hall::knob), ("plate", hall::plate), ("plate_rim", hall::plate_rim), ("spring", hall::spring),
    ("lift", hall::lift), ("girder", hall::girder), ("pipes", hall::pipes), ("spikes", hall::spikes),
    ("spike_base", hall::spike_base), ("coin", hall::coin), ("goal", hall::goal), ("beacon", hall::beacon),
    ("ray", hall::ray),
    // Inseln
    ("island_s", || island(3, Vec2::new(1.6, 1.5), 2.2)), ("island_m", || island(7, Vec2::new(3.2, 1.9), 3.6)),
    ("island_l", || island(12, Vec2::new(6.0, 2.4), 5.5)), ("mushroom", sky::mushroom), ("flag", sky::flag),
    ("burr", sky::burr),
    // Ebene und Hof
    ("plain", yard::plain), ("pasture", yard::pasture), ("clearing", yard::clearing),
    ("cube", yard::cube), ("lantern", yard::lantern), ("barrel", yard::barrel),
    ("parapet", yard::parapet), ("post", yard::post), ("gun", yard::gun), ("turret", yard::turret),
    ("turret_head", yard::turret_head), ("mark", yard::mark),
    // Rätsel
    ("tile", board::tile), ("bollard", board::bollard), ("stone", board::stone), ("socket", board::socket),
    ("mirror", board::mirror), ("source", board::source), ("altar", board::altar), ("beam", board::beam),
    // Waffen
    ("sword", arms::sword), ("staff", arms::staff), ("club", arms::club),
    ("repeater", guns::repeater), ("scatter", guns::scatter), ("longshot", guns::longshot),
    ("hand_right", guns::hand_right), ("hand_left", guns::hand_left),
    // Lager
    ("hearth", camp::hearth), ("palisade", camp::palisade), ("wicket", camp::wicket), ("stakes", camp::stakes),
    ("bulwark", camp::bulwark), ("stump", camp::stump), ("axe", camp::axe),
    // Bühne
    ("track", stage::track), ("puck", stage::puck),
    // Kleine Stadt
    ("cottage0", || town::cottage(0)), ("cottage1", || town::cottage(1)), ("cottage2", || town::cottage(2)),
    ("farm", trades::farm), ("mill", trades::mill), ("sails", trades::sails), ("bakery", trades::bakery),
    ("woodyard", trades::woodyard), ("market", trades::market), ("tavern", trades::tavern),
    ("tollhouse", trades::tollhouse), ("oxcart", || folk::oxcart(false)), ("oxcart_full", || folk::oxcart(true)),
    ("folk_blue", || folk::blue(None)), ("folk_blue_0", || folk::blue(Some(0))),
    ("folk_blue_1", || folk::blue(Some(1))), ("folk_blue_2", || folk::blue(Some(2))),
    ("folk_blue_3", || folk::blue(Some(3))), ("folk_blue_4", || folk::blue(Some(4))),
    ("folk_blue_5", || folk::blue(Some(5))),
    ("folk_red", || folk::red(None)), ("folk_red_0", || folk::red(Some(0))),
    ("folk_red_1", || folk::red(Some(1))), ("folk_red_2", || folk::red(Some(2))),
    ("folk_red_3", || folk::red(Some(3))), ("folk_red_4", || folk::red(Some(4))),
    ("folk_red_5", || folk::red(Some(5))),
    // Wiese
    ("hare", || beasts::hare(None)), ("hare_0", || beasts::hare(Some(0))), ("hare_1", || beasts::hare(Some(1))),
    ("hare_2", || beasts::hare(Some(2))), ("hare_3", || beasts::hare(Some(3))),
    ("hare_4", || beasts::hare(Some(4))), ("hare_5", || beasts::hare(Some(5))),
    ("fox", || beasts::fox(None)), ("fox_0", || beasts::fox(Some(0))), ("fox_1", || beasts::fox(Some(1))),
    ("fox_2", || beasts::fox(Some(2))), ("fox_3", || beasts::fox(Some(3))), ("fox_4", || beasts::fox(Some(4))),
    ("fox_5", || beasts::fox(Some(5))),
    // Strecke
    ("kart", kart::kart), ("kart_front", kart::kart_front), ("kart_rear", kart::kart_rear), ("gantry", kart::gantry),
    ("cone", kart::cone),
    // Bolzplatz
    ("pitch", pitch::pitch), ("goalposts", pitch::goalposts), ("ball", pitch::ball), ("hoarding", pitch::hoarding),
    ("fence", pitch::fence), ("stand", pitch::stand), ("floodlight", pitch::floodlight),
    ("footballer", puppet::footballer),
    // Fabrik
    ("belt", lanes::belt), ("belt_curve", lanes::belt_curve), ("splitter", lanes::splitter),
    ("tunnel", lanes::tunnel), ("grabber_base", lanes::grabber_base), ("grabber", lanes::grabber),
    ("railway", lanes::railway), ("railway_curve", lanes::railway_curve), ("wagon", lanes::wagon),
    ("conduit", lanes::conduit), ("conduit_arm", lanes::conduit_arm), ("pylon", lanes::pylon), ("cord", lanes::cord),
    ("ore_iron", lanes::ore_iron), ("ore_copper", lanes::ore_copper), ("ore_coal", lanes::ore_coal),
    ("sheet_iron", lanes::sheet_iron), ("sheet_copper", lanes::sheet_copper), ("cog", lanes::cog),
    ("coil", lanes::coil), ("chip", lanes::chip),
    ("digger", works::digger), ("furnace", works::furnace), ("fitter", works::fitter), ("boiler", works::boiler),
    ("pump", works::pump), ("dock", works::dock), ("mains", works::mains), ("panel", works::panel),
    ("stop_load", works::stop_load), ("stop_unload", works::stop_unload),
];

pub fn find(name: &str) -> Option<Make> {
    ALL.iter().find(|a| a.0 == name).map(|a| a.1)
}
pub fn write(dir: &Path, names: &[impl AsRef<str> + Sync]) -> Result<()> {
    names.par_iter().map(AsRef::as_ref).try_for_each(|n| {
        find(n).with_context(|| format!("there is no model '{n}'"))?().save(&dir.join(format!("{n}.skraw")))?;
        crate::progress::step();
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::Cluster;

    /// Alle Modelle lassen sich aufbereiten
    #[test]
    fn models_cook() {
        let d = std::env::temp_dir().join(format!("skald_start_{}", std::process::id()));
        write(&d, &ALL.iter().map(|a| a.0).collect::<Vec<_>>()).unwrap();
        for f in std::fs::read_dir(&d).unwrap().flatten() {
            RawMesh::load(&f.path()).unwrap().cook(&[], &[]).unwrap();
        }
        std::fs::remove_dir_all(d).ok();
    }
    /// Auf jeder Stufe zeigt der Rasendeckel nach oben: Ein umgeklapptes Dreieck wäre ein Loch.
    /// Striche schmaler als 5 mm füllen Nähte und zählen nicht: Ob so einer kippt, hängt davon ab, wie das System rundet
    #[test]
    fn lawns_have_no_holes() {
        for name in ["island_s", "island_m", "island_l"] {
            let m = find(name).unwrap()().cook(&[], &[]).unwrap();
            let corner = |c: &Cluster, w: u32| {
                Vec3::from(m.vertices[m.cluster_verts[(c.vert_off + (w & 0xff)) as usize] as usize].pos)
            };
            let bad: Vec<_> = m
                .clusters
                .iter()
                .flat_map(|c| (0..c.counts >> 8 & 0xff).map(move |t| (c, t)))
                .map(|(c, t)| {
                    let w = m.cluster_tris[(c.tri_off + t) as usize];
                    (c.lod_error, [0, 8, 16].map(|k| corner(c, w >> k)))
                })
                .filter(|(_, p)| {
                    let long = (0..3).map(|k| p[k].distance(p[(k + 1) % 3])).fold(1e-6, f32::max);
                    p.iter().all(|p| p.y > 0.0125) && (p[1] - p[0]).cross(p[2] - p[0]).y / long < -0.005
                })
                .collect();
            assert!(bad.is_empty(), "{name}: {} triangles, first {:?}", bad.len(), &bad[..bad.len().min(4)]);
        }
    }
}
