// CRT: an old television. The glass is round, each line glows, colours are made of stripes. Over the whole picture.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "crt"
// It goes well after `retro`, which makes the pixels large.
struct Values {
    float lines = 270; // so many lines from top to bottom, 120 to 600
    float dark = .45; // how dark it is between them, 0 to 1
    float round = .12; // how much the glass bulges, 0 to 0.5
    float stripes = .3; // how much of the red, green and blue stripes is seen, 0 to 1
    float bleed = .6; // how far colours run to the side, 0 to 3
    float roll = .04; // a bright bar that wanders down, 0 to 0.3
}

float3 screen(Pixel p, Values v) {
    // Bulge the picture. What lies beyond the glass is the case
    float2 q = p.uv * 2 - 1;
    q *= 1 + dot(q, q) * v.round * float2(.55, .75);
    float2 uv = q * .5 + .5;
    float2 rim = smoothstep(float2(1), float2(.985), abs(q));
    float inside = rim.x * rim.y;
    if (inside <= 0) return .01;

    // Red and blue lie beside green, and all of it is a little soft to the side
    float2 e = float2(v.bleed / 640, 0);
    float3 c = p.at(uv) * .5 + p.at(uv - e * .5) * .25 + p.at(uv + e * .5) * .25;
    c.r = lerp(c.r, p.at(uv - e).r, .6);
    c.b = lerp(c.b, p.at(uv + e).b, .6);

    // Bright lines are wider than dark ones. With less than three pixels for a line they would only make waves
    float wide = saturate(p.size.y / v.lines / 3 - .3);
    float beam = .5 + .5 * cos((uv.y * v.lines - .5) * 6.283);
    float light = dot(c, float3(.3, .6, .1));
    c *= 1 - v.dark * wide * (1 - beam) * (1 - light * .5);
    int k = p.id.x % 3;
    float3 stripe = float3(k == 0 ? 1.0 : 0.0, k == 1 ? 1.0 : 0.0, k == 2 ? 1.0 : 0.0);
    c *= lerp(float3(1), stripe * 2 + .35, v.stripes * .6);

    c *= 1 + v.roll * smoothstep(.25, 0, abs(frac(uv.y - p.time * .12) - .5));
    c *= 1.15 - dot(q, q) * .22;
    return saturate(c * (1 + v.dark * wide * .5)) * inside;
}
