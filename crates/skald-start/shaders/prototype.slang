// Prototype: squares of one metre with thinner lines in between, for building a level before it has any textures.
//
// materials.toml, one for walls and one for the floor:
//     [test_wall]
//     shader = "prototype"
//     values = { color = [0.75, 0.35, 0.1] }
// It measures in the world: a wall that is three squares high is three metres high, whatever its scale is.
struct Values {
    float3 color = float3(.22, .24, .27); // colour of the squares
    float3 ink = float3(.75, .78, .8); // colour of the lines
    float metre = 1; // edge of a square, in metres, 0.1 to 10
    int parts = 4; // into so many it is divided, 1 to 10
    float contrast = .25; // between light and dark squares, 0 to 1
    bool steep = true; // what is too steep to walk on turns red
}

/// A net of lines, `wide` in metres, never finer than a pixel
float net(float2 q, float every, float wide, float px) {
    float2 d = abs(frac(q / every + .5) - .5) * every;
    float w = max(wide, px) * .5;
    float drawn = max(smoothstep(w + px * .5, w - px * .5, d.x), smoothstep(w + px * .5, w - px * .5, d.y));
    return drawn * saturate(wide / px * 1.5) * saturate(every / px / 6);
}

void surface(inout Surface s, Point p, Values v) {
    float3 n = normalize(p.normal), a = abs(n);
    float2 q = a.y > max(a.x, a.z) * .9 ? p.world.xz : a.x > a.z ? p.world.zy : p.world.xy;
    float metre = max(v.metre, .01), px = max(p.pixel(), 1e-5);
    float2 id = floor(q / metre);
    float light = fmod(abs(id.x + id.y), 2);
    float far = saturate(px / metre * 2 - .2);
    float3 c = v.color * (1 + v.contrast * (lerp(light, .5, far) * 2 - 1));
    if (v.steep && n.y > .1 && n.y < .64) c = lerp(c, float3(.7, .06, .04), .6);
    c = lerp(c, v.ink, net(q, metre / clamp(v.parts, 1, 10), metre * .006, px) * .35);
    s.color = lerp(c, v.ink, net(q, metre, metre * .02, px) * .85);
    s.rough = .75;
    s.metal = 0;
}
