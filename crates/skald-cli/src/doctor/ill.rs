//! Was an diesem Rechner auffällt, in je einem Satz mit dem, was hilft.
use skald_gpu::{CardInfo, missing_words};

/// So viel Grafikspeicher brauchen die Beispielspiele
const MEMORY: u64 = 6 << 30;

pub fn warnings(all: &[CardInfo], best: Option<&CardInfo>) -> Vec<String> {
    let mut w = vec![];
    let Some(best) = best else {
        w.push(
            "No graphics card in this computer can run Skald. It needs Vulkan 1.3: GTX 900, RX 400, \
             Intel HD 600 or newer, with a current driver. 3D games show everything from RTX 20, RX 6000 and Arc A on"
                .into(),
        );
        for c in all.iter().filter(|c| !c.lacks.base.is_empty()) {
            w.push(format!("{} lacks {}", c.name, missing_words(&c.lacks.base)));
        }
        return w;
    };
    if best.plays.is_some() {
        w.push(format!("SKALD_AS is set, so this is {}: remove that variable to use the real card", best.name));
    }
    let (solid, more) = (&best.lacks.solid, [&best.lacks.mesh[..], &best.lacks.rays[..]].concat());
    if !solid.is_empty() {
        w.push(format!(
            "{} runs 2D games only, because for 3D it lacks {}: update the graphics driver, and if that does not help, \
             3D games need a GTX 900, RX 400, Intel HD 600 or newer",
            best.name,
            missing_words(solid)
        ));
    } else if !more.is_empty() {
        w.push(format!(
            "{} draws 3D games in a simple way, without shadows, reflections, grass, water and effects, because it \
             lacks {}: update the graphics driver, and if that does not help, a card shows everything from RTX 20, \
             RX 6000 and Arc A on",
            best.name,
            missing_words(&more)
        ));
    } else if best.vram < MEMORY {
        w.push(format!(
            "{} has {} MB of graphics memory, large scenes want 6 GB or more. Textures will be coarser",
            best.name,
            best.vram >> 20
        ));
    }
    if best.kind != "discrete" {
        w.push(format!("{} is no discrete card, expect a low frame rate", best.name));
    }
    let push = best.limits.iter().find(|l| l.0 == "max_push_constants_size").map_or(0, |l| l.1);
    if push < 128 {
        w.push(format!("{} takes only {push} bytes of push constants, Skald needs 128", best.name));
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_gpu::Lacks;
    fn card(name: &str, vram: u64, lacks: &[&str]) -> CardInfo {
        CardInfo {
            name: name.into(),
            used: false,
            kind: "discrete".into(),
            vendor: 0,
            device: 0,
            driver: String::new(),
            vulkan: "1.3.0".into(),
            vram,
            lacks: Lacks { base: lacks.iter().map(|s| s.to_string()).collect(), ..Default::default() },
            plays: None,
            heaps: vec![],
            formats: vec![],
            extensions: vec![],
            limits: vec![("max_push_constants_size", 256)],
            queues: vec![],
        }
    }
    #[test]
    fn says_what_is_missing() {
        let old = [card("Old", 8 << 30, &["VK_EXT_mesh_shader"])];
        let w = warnings(&old, None);
        assert!(w[1].contains("Old lacks mesh shaders"), "{w:?}");
        let good = [card("Good", 8 << 30, &[])];
        assert!(warnings(&good, good.first()).is_empty());
        let small = [card("Small", 4 << 30, &[])];
        assert!(warnings(&small, small.first())[0].contains("4096 MB"));
        let mut flat = card("Flat", 8 << 30, &[]);
        flat.lacks.rays = vec!["VK_KHR_ray_query".into()];
        let w = warnings(&[], Some(&flat));
        assert!(w.len() == 1 && w[0].contains("because it lacks ray queries: update the graphics driver"), "{w:?}");
        flat.lacks.solid = vec!["shader_int16".into()];
        let w = warnings(&[], Some(&flat));
        assert!(w.len() == 1 && w[0].contains("runs 2D games only"), "{w:?}");
        let played = CardInfo { plays: Some("a report".into()), ..card("Old (played by New)", 8 << 30, &[]) };
        assert!(warnings(&[], Some(&played))[0].contains("SKALD_AS is set"));
    }
}
