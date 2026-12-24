// Speed lines: strokes run from the edge towards a place, as in a comic. For a sprint, a fall, a blow in slow motion.
//
// scenes/start.toml, away at first:
//     [[screen]]
//     shader = "speed_lines"
//     strength = 0
// In a script, as strong as the hero is fast:
//     world:screen("speed_lines", math.clamp(vector.magnitude(hero.vel) / 12 - 0.5, 0, 1))
struct Values {
    float3 ink = float3(1, 1, 1); // colour of the strokes
    float2 centre = float2(.5, .5); // where they run to, in parts of the screen from the upper left
    float open = .55; // free space in the middle, 0 to 1.5
    float count = 90; // strokes around, 10 to 300
    float dense = .4; // how many of them are there at a time, 0 to 1
    float rate = 16; // new strokes per second, 1 to 60
}

float3 screen(Pixel p, Values v) {
    float2 q = (p.uv - v.centre) * 2 * float2(p.size.x / p.size.y, 1);
    float r = length(q), turn = atan2(q.y, q.x) / 6.283 + .5, n = floor(p.time * max(v.rate, 1));
    float drawn = 0;
    // Two sets, one fine, one coarse
    for (int k = 0; k < 2; k++) {
        float many = floor(max(v.count, 3) / (1 + k * 1.6)), at = turn * many, id = floor(at);
        float a = random(float3(id, n, k)), b = random(float3(id, n + .5, k + 3));
        float from = v.open * (.8 + b * .7);
        // A wedge: a point inside, wide outside
        float wide = saturate((r - from) * .9) * (.2 + .25 * b);
        float px = many / 6.283 / max(r, .01) * 2 / p.size.y;
        drawn = max(drawn, smoothstep(wide + px, wide - px, abs(frac(at) - .5)) * step(a, v.dense) * step(from, r));
    }
    return lerp(p.color, v.ink, drawn * .85);
}
