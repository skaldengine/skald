//! Womit eine neue Quelle von Teilchen anfängt.
use crate::theme::icons;

/// Name, Zeichen und Text einer neuen Quelle. Zahlen, mit denen sie sofort nach etwas aussieht
pub const PRESETS: &[(&str, &str, &str)] = &[
    (
        "Smoke",
        icons::CLOUD,
        "name = \"smoke\"\nrate = 10\narea = [0.1, 0.05, 0.1]\nvel = [0, 1, 0]\nspread = 0.2\nlife = [2, 4]\n\
         size = [0.12, 0.2]\ngrow = [[0, 1], [0.3, 2.4], [1, 6]]\ncolor = [0.3, 0.29, 0.28, 0.2]\nfade = [0.2, 0.9]\n\
         gravity = -0.3\ndrag = 0.8\nwind = 0.7\nswirl = 0.4\nspin = 30\n",
    ),
    (
        "Dust from the ground",
        icons::DOTS_NINE,
        "name = \"dust\"\nshape = \"ring\"\nburst = 24\nat = [0, 0.1, 0]\narea = [0.4, 0.08, 0.4]\n\
         vel = [0, 0.4, 0]\nspread = 0.5\noutward = 2.5\nlife = [1, 2.6]\nsize = [0.14, 0.3]\n\
         grow = [[0, 1], [0.15, 2.4], [1, 5]]\ncolor = [1, 1, 1, 0.3]\nfade = [0.04, 0.95]\ndrag = 2.6\nwind = 0.6\n\
         ground = 1\nhit = \"slide\"\nspin = 35\n",
    ),
    (
        "Embers",
        icons::SPARKLE,
        "name = \"embers\"\nlook = \"glow\"\nrate = 20\narea = [0.15, 0.05, 0.15]\nvel = [0, 1.3, 0]\nspread = 0.5\n\
         life = [0.8, 2.6]\nsize = [0.003, 0.007]\ncolor = [9, 3.1, 0.6, 1]\n\
         colors = [[0, 1.3, 1.4, 1.6, 1], [0.4, 1, 0.8, 0.7, 1], [1, 0.5, 0.25, 0.2, 1]]\ngravity = -0.9\ndrag = 0.9\n\
         wind = 0.5\nswirl = 1.1\nswirl_size = 0.4\n",
    ),
    (
        "Sparks",
        icons::SHOOTING_STAR,
        "name = \"sparks\"\nlook = \"spark\"\nburst = 50\nvel = [0, 3.5, 0]\nspread = 4\nlife = [0.25, 0.95]\n\
         size = [0.002, 0.0055]\ncolor = [16, 8.5, 2.8, 1]\nfade = [0, 0.4]\ngravity = 9.8\ndrag = 0.9\n\
         hit = \"bounce\"\nbounce = 0.45\n",
    ),
    (
        "Flames",
        icons::FIRE,
        "name = \"flames\"\nlook = \"flame\"\nrate = 40\narea = [0.2, 0.03, 0.2]\nvel = [0, 0.9, 0]\nspread = 0.15\n\
         life = [0.35, 0.8]\nsize = [0.1, 0.2]\ngrow = [[0, 0.4], [0.3, 1], [1, 0.6]]\ncolor = [9, 3.4, 0.7, 1]\n\
         gravity = -1\ndrag = 1\nwind = 0.4\n",
    ),
    (
        "Flash",
        icons::LIGHTNING,
        "name = \"flash\"\nlook = \"flash\"\nburst = 2\nlife = [0.06, 0.12]\nsize = [0.3, 0.5]\n\
         color = [30, 22, 12, 1]\nfade = [0, 0.9]\nstretch = 0\nalways = true\n",
    ),
    (
        "Chunks",
        icons::DIAMOND,
        "name = \"chunks\"\nlook = \"chunk\"\nburst = 24\narea = [0.2, 0.05, 0.2]\nvel = [0, 2.6, 0]\nspread = 1.8\n\
         outward = 1.4\nlife = [1.5, 3]\nsize = [0.008, 0.03]\ncolor = [0.3, 0.28, 0.25, 1]\nfade = [0, 0.2]\n\
         gravity = 9.8\ndrag = 0.15\nhit = \"bounce\"\n",
    ),
    (
        "Drops",
        icons::DROP,
        "name = \"drops\"\nlook = \"drop\"\nshape = \"ring\"\nburst = 60\narea = [0.15, 0.02, 0.15]\nvel = [0, 3, 0]\n\
         spread = 0.8\noutward = 1.4\nlife = [0.7, 1.4]\nsize = [0.004, 0.014]\ncolor = [0.92, 0.97, 1, 0.7]\n\
         fade = [0, 0.25]\ngravity = 9.8\ndrag = 0.25\nhit = \"die\"\nwater = \"die\"\n",
    ),
    (
        "Leaves",
        icons::LEAF,
        "name = \"leaves\"\nlook = \"leaf\"\nrate = 5\nat = [0, 4, 0]\narea = [3, 0.8, 3]\nspread = 0.3\n\
         life = [10, 18]\nsize = [0.022, 0.042]\ncolor = [0.5, 0.22, 0.05, 1]\nfade = [0.03, 0.06]\ngravity = 1.1\n\
         drag = 1.3\nwind = 0.75\nswirl = 1.2\nswirl_size = 1.5\nspin = 190\nhit = \"land\"\nwater = \"float\"\n",
    ),
    (
        "Motes in the air",
        icons::DOTS_NINE,
        "name = \"motes\"\nlook = \"mote\"\nrate = 30\nat = [0, 1, 0]\narea = [2, 1, 2]\nspread = 0.05\nlife = [4, 9]\n\
         size = [0.002, 0.005]\ncolor = [1, 0.95, 0.85, 0.6]\nfade = [0.2, 0.3]\nwind = 0.4\nswirl = 0.15\n",
    ),
    (
        "Hot air",
        icons::WAVES,
        "name = \"heat\"\nlook = \"haze\"\nrate = 5\nat = [0, 0.5, 0]\narea = [0.15, 0.2, 0.15]\nvel = [0, 1, 0]\n\
         spread = 0.1\nlife = [0.7, 1.2]\nsize = [0.25, 0.4]\ngrow = [[0, 0.6], [1, 1.6]]\nfade = [0.3, 0.7]\n\
         drag = 0.5\nwind = 0.6\n",
    ),
    (
        "Drawn into the centre",
        icons::SPIRAL,
        "name = \"gather\"\nlook = \"spark\"\nshape = \"ball\"\nrate = 120\nat = [0, 1, 0]\narea = [1, 1, 1]\n\
         life = [0.6, 1.2]\nsize = [0.003, 0.006]\ncolor = [3, 7, 12, 1]\ndrag = 1\npull = 13\norbit = 7\n\
         pull_at = [0, 1, 0]\nsink = true\ntrail = 0.14\n",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::effects::EffectDesc;
    #[test]
    fn every_preset_is_an_emitter() {
        for (title, _, text) in PRESETS {
            let d: EffectDesc =
                toml::from_str(&format!("[[emitter]]\n{text}")).unwrap_or_else(|e| panic!("{title}: {e}"));
            let e = &d.emitter[0];
            assert!(e.rate > 0.0 || e.burst > 0, "{title} makes no particles");
            assert!(!e.name.is_empty() && text.starts_with("name = "), "{title} needs its name first");
        }
    }
}
