// Rain on glass: drops sit on the lens and run down, the world stands on its head in them. Over the whole picture.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "rain_glass"
// In a script, when the camera steps out into the rain or under a roof:
//     world:screen("rain_glass", 0, 4)      -- 1 brings it back
// For a window in the scene take `glass` with `rain`, see skald docs transparency.
struct Values {
    float amount = .5; // how many drops, 0 to 1
    float size = 1; // of the drops, 0.4 to 3
    float speed = 1; // how fast they run, 0 to 3
    float mist = .35; // breath on the glass, drops wipe it away, 0 to 1
    float bend = 1; // how strong they bend the light, 0 to 2
}

float3 dice(float2 id, float n) {
    return float3(random(float3(id, n)), random(float3(id, n + 7)), random(float3(id, n + 13)));
}
/// Drops that sit still, appear and dry. xy: which way they bend, z: how much water is here
float3 sitting(float2 q, float t, float amount) {
    float2 id = floor(q);
    float3 r = dice(id, 1);
    float2 d = frac(q) - .5 - (r.xy - .5) * .5;
    float age = frac(t * .06 + r.z);
    float wide = lerp(.12, .3, r.x * r.y) * smoothstep(0, .05, age) * (1 - age * .7);
    float there = step(random(float3(id, 31)), amount) * smoothstep(1, .7, length(d) / max(wide, .001));
    return float3(d / max(wide, .001) * there, there);
}
/// Drops that run down and leave small ones behind
float3 running(float2 q, float t, float amount) {
    float column = floor(q.x), r = random(float3(column, 3, 5));
    float y = q.y * .35 - t * lerp(.12, .3, r) + r * 9;
    float2 id = float2(column, floor(y));
    float3 s = dice(id, 17);
    float down = frac(y);
    // It does not run straight, and it halts now and then
    float x = frac(q.x) - .5 - (s.x - .5) * .5 - sin(q.y * 5 + r * 20) * .06;
    float head = .75 + .1 * sin(t * (1 + r) + s.y * 6.283);
    float2 d = float2(x, (down - head) / .35);
    float on = step(s.z, amount);
    float drop = smoothstep(1, .7, length(d) / .2) * on;
    float above = saturate((head - down) / head);
    float trail = smoothstep(.1, .05, abs(x)) * step(down, head) * (1 - above) * on;
    float beads = trail * smoothstep(.35, .2, abs(frac(q.y * 4) - .5) + abs(x) * 2);
    return float3(d / .2 * drop + float2(x * 6, 0) * beads, max(drop, max(beads, trail * .35)));
}

float3 screen(Pixel p, Values v) {
    float2 q = p.uv * float2(p.size.x / p.size.y, 1) / max(v.size, .05);
    float t = p.time * v.speed;
    float3 a = sitting(q * 14, t, v.amount), b = sitting(q * 25 + 5, t * 1.3, v.amount * .8);
    float3 c = running(q * 7, t, v.amount), d = running(q * 11 + 3, t * 1.2, v.amount * .6);
    float2 way = a.xy + b.xy * .6 + c.xy + d.xy * .7;
    float water = saturate(max(max(a.z, b.z), max(c.z, d.z)));

    float2 to = p.uv - way * .035 * v.bend;
    float3 clear = p.at(to);
    if (v.mist <= 0) return clear;
    float3 fog = 0;
    for (int k = 0; k < 8; k++) fog += p.at(p.uv + rotate(float2(.004 + k * .0016, 0), k * 137));
    fog = lerp(fog / 8, float3(.62, .66, .7) * dot(fog / 8, float3(.3, .6, .1)) * 1.4 + .03, .35);
    return lerp(clear, fog, v.mist * (1 - water));
}
