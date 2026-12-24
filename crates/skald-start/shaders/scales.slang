// Scales: the skin of a snake, a fish or a dragon. They lie over each other in rows and shimmer at the edges.
//
// materials.toml:
//     [snake]
//     shader = "scales"
// The skin of the engine for creatures is `creature`, see skald docs materials. This one works on any model.
struct Values {
    float3 color = float3(.06, .16, .05); // colour of the scales
    float3 second = float3(.35, .26, .06); // colour of the pattern
    float size = .06; // width of a scale, in metres, 0.005 to 1
    float pattern = 1.2; // patches per metre, 0 to 10
    float raise = .7; // how far they stand out, 0 to 2
    float shimmer = .35; // colours that change with the look, 0 to 1
    float wet = .4; // 0 is dry, 1 is wet, 0 to 1
}

/// Metres across the face, and which way they run in the world
float2 on_face(Point p, out float3 x, out float3 y) {
    float3 a = abs(p.rest), u = float3(1, 0, 0), w = float3(0, 1, 0);
    if (a.y > max(a.x, a.z)) w = float3(0, 0, 1);
    else if (a.x > a.z) u = float3(0, 0, 1);
    x = mul(p.turn, u);
    y = mul(p.turn, w);
    return float2(dot(p.local, u), dot(p.local, w));
}

/// Place in the scale of this row, from its middle, and its number
float2 spot(float2 q, float row, inout float2 id) {
    q.x += fmod(abs(row), 2) * .5;
    id = float2(floor(q.x), row);
    return float2(q.x - id.x - .5, q.y - row);
}

void surface(inout Surface s, Point p, Values v) {
    float3 x, y;
    float size = max(v.size, 1e-3);
    float2 q = on_face(p, x, y) / size * float2(1, 1.6);
    // The tongue of a scale hangs down from the row above and hides the upper half of the row below
    float row = floor(q.y) + 1;
    float2 id = 0, d = spot(q, row, id);
    float l = length(float2(d.x * 2, d.y)), high = 1 - l;
    if (l > 1) {
        d = spot(q, row - 1, id);
        high = (l - 1) * 1.5; // dark close to the edge that lies over it
    }
    float3 w = p.local * v.pattern;
    float patch = smoothstep(.5, .62, fbm(w + (random(float3(id, 1)) - .5) * .25, 3));
    float each = random(float3(id, 5));
    float far = saturate(p.pixel() / size / max(p.size, 1e-4) * 2.5); // finer than a pixel: only the mean is left
    s.color = lerp(v.color, v.second, patch) * lerp(.6 + saturate(high) * .7 + each * .25, .95, far);

    float angle = saturate(dot(normalize(p.normal), p.view));
    float3 hue = .5 + .5 * cos(6.283 * (angle * 1.6 + each * .2 + float3(0, .33, .67)));
    s.color = lerp(s.color, hue * .5, v.shimmer * edge(p, 2) * .8);

    float2 tilt = float2(d.x * 2, .5 + d.y * .4) * v.raise * .55 * (1 - far); // the tip stands out
    s.normal = normalize(s.normal + x * tilt.x + y * tilt.y);
    s.ao *= lerp(lerp(.45, 1, smoothstep(-.05, .3, high)), .85, far);
    s.rough = lerp(.55, .16, v.wet) + (1 - saturate(high)) * .15;
    s.metal = 0;
}
