// Hologram: lines of light that run upwards, a bright rim, and it flickers. For a material with `veil`.
//
// materials.toml:
//     [hologram]
//     veil = { opacity = 0.5 }
//     shader = "hologram"
// In a scene `paint = { stone = "hologram" }` at the thing, stone is the material in its model. In a script:
//     go(function() tween(0.8, function(k) guide:shade{ there = k } end) end)   -- it builds up
struct Values {
    float3 light = float3(.5, 2.4, 3.2);
    float there = 1; // 0 is switched off, in between it is made of crumbs
    float rows = 40; // lines per metre
    float speed = .1; // how fast they rise, in metres per second
    float flicker = .4; // 0 burns evenly
}

void surface(inout Surface s, Point p, Values v) {
    // Lines finer than a pixel would only flicker, so they fade into their mean
    float row = .5 + .5 * sin((p.world.y - p.time * v.speed) * v.rows * 6.283);
    row = lerp(row, .5, saturate(p.pixel() * v.rows * 2));
    float sweep = pow(frac(p.world.y * .35 - p.time * .3), 14);
    float beat = 1 - v.flicker * step(.85, random(float3(floor(p.time * 20), p.seed * 90, 1)));
    float crumb = step(random(floor(p.local * 30)), v.there * 1.01 - .005);
    float rim = edge(p, 2);

    s.color = 0;
    s.opacity = saturate(.12 + row * .3 + rim * .5 + sweep) * crumb;
    s.glow = v.light * (.4 + rim + sweep * 2) * beat;
}
