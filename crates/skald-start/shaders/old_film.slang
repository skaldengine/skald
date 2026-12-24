// Old film: brown, scratched, it trembles and jumps, dust sits on it. For memories and titles. Over the whole picture.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "old_film"
struct Values {
    float3 tone = float3(1, .8, .56); // colour of the paper. White for black and white
    float faded = .9; // how much of the colours is lost, 0 to 1
    float worn = .5; // scratches and dust, 0 to 1
    float shake = .5; // 0 to 2
    float rate = 18; // pictures per second, 4 to 60
}

float3 screen(Pixel p, Values v) {
    float n = floor(p.time * max(v.rate, 1));
    float wide = p.size.x / p.size.y;
    // Each picture hangs a little differently in the gate, and is a little brighter or darker
    float2 jump = float2(random(float3(n, 1, 0)), random(float3(n, 2, 0))) - .5;
    jump.y += step(.985, random(float3(n, 3, 0))) * 8;
    float2 uv = p.uv + jump * .004 * v.shake;
    float3 c = p.at(uv);
    c = lerp(c, dot(c, float3(.3, .6, .1)) * v.tone, v.faded);
    c = (c - .5) * 1.12 + .52;
    c *= .94 + .12 * random(float3(n, 4, 0));

    // Two scratches that stay for a while and wander
    for (int k = 0; k < 2; k++) {
        float stay = floor(p.time * .7 + k * .5);
        float x = random(float3(stay, k, 5)) + (noise(float3(p.time * 2, k * 9, 0)) - .5) * .02;
        float there = step(random(float3(stay, k, 6)), v.worn * .8);
        float torn = smoothstep(.3, .5, noise(float3(p.uv.y * 6, n * .3, k)));
        c += .22 * smoothstep(1.4, .4, abs(uv.x - x) * p.size.x) * there * torn;
    }
    // Dust: a few grains, elsewhere in each picture
    float2 q = p.uv * float2(wide, 1) * 5, id = floor(q);
    float3 r = float3(random(float3(id, n)), random(float3(id, n + .3)), random(float3(id, n + .6)));
    float2 d = frac(q) - .2 - r.xy * .6;
    float grain = length(d) + (noise(float3(p.uv * 300, n)) - .5) * .02;
    c *= 1 - .8 * smoothstep(.022, .014, grain) * step(r.z, v.worn * .12);

    c += (random(float3(float2(p.id), n)) - .5) * .07;
    float2 e = p.uv * 2 - 1;
    return saturate(c * (1.08 - dot(e, e) * .28));
}
