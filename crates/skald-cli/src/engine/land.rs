//! Die Landschaft einer Szene auf der Karte: anlegen, nachziehen, in den Blick stellen, wieder abgeben.
use anyhow::Result;
use skald_core::{land::Country, world::World};
use skald_gpu::Gpu;
use skald_render::{GroundLook, LandLook, LandShown, LandStream, Renderer, TurfLook, View};
use std::{sync::Arc, time::Duration};

/// So lange wartet das erste Bild einer Landschaft im Fenster auf seine Kacheln
const FIRST: Duration = Duration::from_secs(8);
/// Nach einem Schnitt. Was dann fehlt, ist erst einmal grob da
const CUT: Duration = Duration::from_millis(60);
/// Ab hier ersetzt gemaltes Wasser das echte, das nur um die Kamera liegt
const WATER: f32 = skald_core::land::REACH * 0.85;

pub struct Ground {
    country: Arc<Country>,
    stream: LandStream,
    /// Womit es entstand
    plants: f32,
    fresh: bool,
}
fn look(c: &Country) -> LandLook {
    let one = |g: &skald_land::desc::GroundDesc| GroundLook {
        material: skald_core::land::material(&c.name, &g.name),
        sides: g.sides,
        blend: g.blend,
        wet: g.wet,
    };
    // Wo eine Lebensgemeinschaft nur stellenweise gilt, weiß der Boden nicht, ob sie hier steht: dann halb so dicht
    let everywhere = |u: &skald_land::desc::BiomeUse| if u.place == Default::default() { 1.0 } else { 0.5 };
    let turf = |g: &skald_land::flora::Grass| {
        let u = &c.land.desc.biome[g.biome];
        TurfLook {
            models: g.desc.models.clone(),
            grounds: g.grounds,
            biome: g.biome,
            per_m2: g.desc.per_m2 * g.desc.patches.map_or(1.0, |p| p[1]) * u.share.min(1.0) * everywhere(u),
            scale: (g.desc.scale[0] + g.desc.scale[1]) * 0.5,
            far: g.desc.far,
            tint: g.desc.tint,
        }
    };
    let base = LandLook::default();
    let leaves = c.flora.leaves().to_array();
    LandLook {
        grounds: c.land.desc.ground.iter().map(one).collect(),
        turfs: c.flora.grasses.iter().map(turf).collect(),
        wood: [0, 1, 2].map(|i| base.wood[i] * leaves[i]),
        water_from: WATER,
        ..base
    }
}
/// Hat die Szene eine andere Landschaft als die auf der Karte?
pub(super) fn follow(
    now: &mut Option<Ground>,
    gpu: &Arc<Gpu>,
    r: &mut Renderer,
    w: &World,
    gentle: bool,
) -> Result<()> {
    let want = w.scape.as_ref().map(|s| &s.country);
    let same = match (&*now, want) {
        (Some(g), Some(c)) => Arc::ptr_eq(&g.country, c) && (g.plants - r.quality.plants).abs() < 0.01,
        (None, None) => true,
        _ => false,
    };
    if same {
        return Ok(());
    }
    if let Some(old) = now.take() {
        gpu.wait_submitted()?;
        old.stream.free(&mut r.res);
    }
    if let Some(c) = want {
        // Weniger Bewuchs heißt auch: feine Kacheln nur in der Nähe
        let quality = 0.7 + 0.3 * r.quality.plants;
        let parts = (c.land.clone(), &c.flora, &c.shells[..]);
        let mut stream = LandStream::new(gpu, &mut r.res, parts, look(c), quality)?;
        stream.calm(false);
        *now = Some(Ground { country: c.clone(), stream, plants: r.quality.plants, fresh: true });
        log::debug!("Land {} goes to the graphics card, gently: {gentle}", c.name);
    }
    Ok(())
}
impl Ground {
    /// Alles Sichtbare in die Ansichten desselben Augenblicks stellen
    pub fn show(&mut self, r: &mut Renderer, w: &World, views: &mut [View], gentle: bool) -> Result<()> {
        skald_work::part!("land");
        self.stream.dig(w.dug());
        let limit = match (gentle, self.fresh, views.iter().any(|v| v.cut)) {
            (false, ..) => Duration::MAX,
            (_, true, _) => FIRST,
            (_, _, true) => CUT,
            _ => Duration::ZERO,
        };
        // Auch nach einem Bild, das auf alles gewartet hat, läuft das Fenster wieder sparsam
        self.stream.calm(gentle && limit.is_zero());
        if limit > Duration::ZERO {
            let eyes: Vec<_> = views.iter().map(|v| v.cam.pos).collect();
            self.stream.arrive(&mut r.res, &eyes, limit)?;
            self.stream.calm(gentle);
        }
        self.fresh = false;
        let none = Arc::default();
        let shown = LandShown {
            amount: r.quality.plants,
            share: r.plants_left(),
            cut: w.scape.as_ref().map_or(&none, |s| &s.gone),
        };
        self.stream.frame(&mut r.res, views, &shown)?;
        views.iter_mut().for_each(|v| v.trail_heal += self.country.heal(v.cam.target, w.dug().map(|d| &**d)));
        Ok(())
    }
    /// Kacheln auf der Karte, davon im Bild, Pflanzen, Megabyte, was noch fehlt
    pub fn count(&self) -> serde_json::Value {
        let (have, drawn, plants, bytes) = self.stream.count();
        serde_json::json!({
            "tiles": have, "tiles_drawn": drawn, "plants": plants, "mb": bytes >> 20, "missing": self.stream.missing(),
        })
    }
}
