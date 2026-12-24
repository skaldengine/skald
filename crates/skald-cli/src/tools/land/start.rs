//! `skald land sketch --scene`: eine Szene auf dem neuen Land und ihr Skript, damit man sofort darin herumläuft.
use super::sketch::every;
use glam::Vec2;
use skald_core::{assets::Assets, scene::SceneDesc};
use skald_land::{
    Land, Use,
    tools::{flat, sketch::Sketch},
};
use std::f32::consts::TAU;

/// Was in die beiden Dateien kommt
pub(super) struct Start {
    pub scene: String,
    pub script: String,
    pub notes: Vec<String>,
}
/// Die Figur der Startszene, sonst die erste, die das Spiel hat
fn figure(a: &Assets) -> Option<String> {
    let start = SceneDesc::load(a, &a.info.start).ok();
    let own = start.and_then(|s| s.entity.into_iter().filter(|e| e.name == "hero").find_map(|e| e.character));
    own.or_else(|| a.list("characters", "toml").into_iter().next())
}
fn height(l: &Land, p: Vec2) -> f32 {
    l.height(p, 1.0, Use::Walk)
}
fn dry(l: &Land, p: Vec2) -> bool {
    l.water(p).is_none_or(|w| height(l, p) > w + 0.3)
}
/// Im Dorf. Wo keines ist oder Wasser steht, am besten ebenen Platz
fn stand(l: &Land, village: Option<Vec2>) -> Vec2 {
    let level = || flat(l, 12.0, 12.0, 1).first().map(|f| Vec2::from(f.at));
    village.filter(|p| dry(l, *p)).or_else(level).unwrap_or(Vec2::ZERO)
}
/// Dorthin geht es am weitesten hinab, dort ist also etwas zu sehen
fn outlook(l: &Land, at: Vec2) -> Vec2 {
    let high = |d: &Vec2| height(l, at + *d * 160.0);
    let all = (0..12).map(|k| Vec2::from_angle(k as f32 / 12.0 * TAU));
    all.min_by(|a, b| high(a).total_cmp(&high(b))).unwrap_or(Vec2::NEG_Y)
}
/// Häuser im Kreis um den Platz, die Tür (+z) zur Mitte. Straßen, Wasser und die Aussicht bleiben frei
fn houses(l: &Land, models: &[String], at: Vec2, look: Vec2) -> String {
    let mut rows = String::new();
    for k in 0..11 {
        let d = Vec2::from_angle(k as f32 / 11.0 * TAU + 0.3);
        let p = (at + d * (24.0 + (k % 3) as f32 * 9.0)).round();
        let own = height(l, p);
        let corners = [Vec2::new(4.0, 4.0), Vec2::new(-4.0, 4.0), Vec2::new(4.0, -4.0), Vec2::new(-4.0, -4.0)];
        let (low, high) = corners.iter().map(|c| height(l, p + *c)).fold((own, own), |a, h| (a.0.min(h), a.1.max(h)));
        let way = l.lines.iter().any(|w| w.way.within(p, w.widest * 0.5 + 8.0).is_some());
        if models.is_empty() || way || high - low > 1.4 || !dry(l, p) || d.dot(look) > 0.85 {
            continue;
        }
        let yaw = (-d.x).atan2(-d.y).to_degrees();
        rows += &format!("{} {} {:.2} {} {yaw:.0}\n", models[k % models.len()], p.x, low - own, p.y);
    }
    rows
}
pub(super) fn start(a: &Assets, name: &str, l: &Land, s: &Sketch) -> Start {
    let mut notes = vec![];
    let at = stand(l, s.home);
    let (look, y) = (outlook(l, at), height(l, at));
    let back = at - look * 5.0;
    let lens = height(l, back).max(y) + 2.4;
    let mut scene = format!(
        "# A walk through lands/{name}.toml, written by `skald land sketch`. All keys: skald docs scene-format\nland = \
         \"{name}\"\n\n[env]\nfog = 0.0004\nfog_height = 60\nfog_far = 900\ncontrast = 1.12\nvignette = 0.2\nsnowfall = \
         0\nsnow_cover = 0\n\n[sky]                          # time of day and year, see skald docs weather\ntime = 9\nday \
         = 170\n\n[weather]\nstate = \"fair\"\n"
    );
    if s.snow {
        scene += "snow_depth = 0.15\nmelt = 0\n";
    }
    scene += &format!(
        "\n[camera]\npos = [{:.1}, {lens:.1}, {:.1}]\ntarget = [{:.1}, {:.1}, {:.1}]\nfov = 50\n",
        back.x,
        back.y,
        at.x,
        y + 1.5,
        at.y
    );
    let hero = figure(a);
    match &hero {
        Some(c) => {
            scene += &format!(
                "\n[[entity]]\nname = \"hero\"\ncharacter = \"{c}\"\npos = [{:.1}, 0, {:.1}]\nrot = [{:.0}, 0, 0]\nground = \
                 true                  # y counts from the ground\n",
                at.x,
                at.y,
                (-look.x).atan2(-look.y).to_degrees()
            );
        }
        None => notes.push(
            "this game has no characters/, so nobody walks yet and the camera stands still. See `skald docs \
             own-characters`, or start from `skald new --kind thirdperson`"
                .into(),
        ),
    }
    if s.home.is_some() {
        let models = every(&a.list("models", "skraw"), &["cottage", "house", "hut", "cabin", "farm"]);
        let rows = houses(l, &models, at, look);
        if rows.is_empty() {
            notes.push(
                "the village is even ground and a region, but no houses stand there: this game has no models of houses, or \
                 there is no room for them. Put them there with [[place]] and ground = true"
                    .into(),
            );
        } else {
            scene += &format!(
                "\n[[place]]                      # the village, plants make room for it\ncolumns = \"model x y z yaw\"\nground = \
                 true\ncollider = {{ shape = \"mesh\" }}\nrows = \"\"\"\n{rows}\"\"\"\n"
            );
        }
    }
    let first = a.text(&format!("scripts/{}.luau", a.info.start)).is_ok_and(|t| t.contains("kind = \"first\""));
    let view = if first { "" } else { "    view = { dist = 3.6, pitch = 10 },\n" };
    let kind = if first { "first" } else { "third" };
    let mut script = format!("-- Belongs to scenes/{name}.toml. Everything a script can do: skald docs scripting\n");
    if hero.is_some() {
        script += &format!(
            "local player = require(\"skald/player\")\nlocal menu = require(\"skald/menu\")\n\n-- Who walks, how fast, and \
             where the camera is: skald docs building-blocks\nplayer.new(world:find(\"hero\"), {{\n    kind = \
             \"{kind}\",\n    move = {{ speed = 1.9, sprint = 5.5, jump = 5.4, accel = 16, stop = 20 }},\n{view}}})\n\n\
             function tick()\n    if input:pressed(\"pause\") then menu.pause() end\nend\n"
        );
    }
    Start { scene, script, notes }
}
#[cfg(test)]
mod tests {
    use super::*;
    use skald_land::{LandDesc, Sources, tools::sketch};
    /// Alles steht im Trockenen, und die Dateien sind lesbar
    #[test]
    fn a_village_to_walk_in() {
        let read = |s: &str| {
            let s = sketch::sketch(s, 1024.0, 1, &Default::default()).unwrap();
            let d = LandDesc::parse(&[("a".into(), s.text.clone())]).unwrap();
            (Land::new(d, &Sources { read: &|_| anyhow::bail!("none"), keep: None }).unwrap(), s.home)
        };
        let (l, home) = read("river from the north, village on the plateau");
        assert!(home.is_some() && dry(&l, stand(&l, home)));
        let (l, home) = read("low hills, village in the west");
        let at = stand(&l, home);
        assert_eq!(Some(at), home);
        let rows = houses(&l, &["hut".into()], at, outlook(&l, at));
        assert!(rows.lines().count() > 4, "{rows}");
        assert!(rows.lines().all(|r| r.split(' ').count() == 5), "{rows}");
    }
}
