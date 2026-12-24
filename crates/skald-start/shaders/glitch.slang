// Glitch: the picture tears into blocks and loses its colours for moments. When a machine or a hacked mind fails.
//
// scenes/start.toml, quiet at first:
//     [[screen]]
//     shader = "glitch"
//     strength = 0
// In a script, a hit of half a second:
//     world:screen("glitch", 1)
//     wait(0.5)
//     world:screen("glitch", 0)
struct Values {
    float power = .5; // how much of the picture tears, 0 to 1
    float far = .08; // how far a block jumps, in parts of the screen, 0 to 0.5
    float split = .006; // how far red and blue part, 0 to 0.05
    float rate = 14; // new disturbances per second, 1 to 60
    float lines = .12; // dark lines across, 0 to 1
}

float3 screen(Pixel p, Values v) {
    float n = floor(p.time * max(v.rate, 1));
    // Not always the same: quiet moments between the bad ones
    float now = v.power * smoothstep(.25, .8, random(float3(n, 7, 1)));
    // Bands of different heights, and blocks in some of them
    float row = floor(p.uv.y * lerp(6, 40, random(float3(n, 1, 2))));
    float block = floor(p.uv.x * lerp(3, 12, random(float3(row, n, 3))));
    float torn = step(1 - now * .5, random(float3(row, n, 4)));
    float lost = step(1 - now * .25, random(float3(block, row, n + .5)));
    float2 uv = p.uv;
    uv.x += (random(float3(row, n, 5)) - .5) * 2 * v.far * torn;
    uv.y += (random(float3(block, row, n)) - .5) * v.far * lost;
    uv = frac(uv);

    float apart = v.split * (.3 + now * 2 + torn * 2);
    float3 c = float3(p.at(uv + float2(apart, 0)).r, p.at(uv).g, p.at(uv - float2(apart, 0)).b);
    // A lost block has few colours left, now and then the wrong ones
    float3 few = floor(c * 3 + .5) / 3;
    c = lerp(c, random(float3(block, n, row)) < .5 ? few.gbr : few, lost);
    c += (random(float3(float2(p.id / 2), n)) - .5) * .25 * torn;
    return saturate(c * (1 - v.lines * step(.5, frac(p.uv.y * 180))));
}
