// Rune: a circle of light that is drawn onto the ground stroke by stroke. For a decal, so it lies on whatever is there.
//
// materials.toml:
//     [rune]
//     decal = { angle = 60 }
//     shader = "rune"
// In a script:
//     fx:decal{ material = "rune", pos = hero.pos, size = v3(3, 3, 0.8), life = 6 }
struct Values {
    float3 light = float3(1, 6, 9); // colour of the lines
    float speed = 1.5; // seconds until it is complete
    float points = 7; // of the star between the rings
    float spin = 12; // degrees per second
}

// A line around d = 0, as wide as w, never finer than a pixel
float stroke(float d, float w, float pixel) { return smoothstep(w + pixel, w, abs(d)); }

void decal(inout Surface s, Point p, Values v) {
    float2 q = rotate(p.uv * 2 - 1, p.time * v.spin);
    float r = length(q), turn = atan2(q.y, q.x) / 6.283 + .5, px = p.pixel() / max(length(p.local.xy), .05) * r;
    float star = abs(frac(turn * v.points) - .5) * 2; // 0 to 1 and back between two points
    float lines = stroke(r - .92, .012, px) + stroke(r - .82, .006, px) + stroke(r - lerp(.4, .82, star), .012, px);
    lines += stroke(frac(turn * v.points * 4) - .5, .12, px * 4) * stroke(r - .87, .025, px);
    float drawn = smoothstep(0, .02, p.age / max(v.speed, .01) - turn);
    s.opacity *= saturate(lines) * drawn;
    s.color = 0;
    s.glow = v.light * (.8 + .2 * sin(p.time * 3 + p.seed * 6));
}
