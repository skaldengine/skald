// Oil painting: strokes of a brush instead of details, edges stay sharp, thick paint shines. Over the whole picture.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "oil"
//     limit = 2
// In a script:
//     world:screen("oil", 1, 3)      -- the world turns into a painting within three seconds
struct Values {
    int brush = 4; // width of the strokes, 1 to 6. Costs four times as much when it doubles
    float paint = .5; // how thick it is, 0 to 2
    float canvas = .15; // how much of the cloth is seen, 0 to 1
    float vivid = 1.15; // 1 leaves the colours as they are, 0 to 2
}

float grey(float3 c) { return dot(c, float3(.3, .6, .1)); }

float3 screen(Pixel p, Values v) {
    int r = clamp(v.brush, 1, 6);
    float n = (r + 1) * (r + 1);
    // As wide on a large screen as on a small one
    float2 e = p.texel * max(p.size.y / 1080, 1);
    float3 stroke = p.color;
    float least = 1e9;
    // Four squares touch this pixel. The calmest of them is on one side of an edge, never across it
    for (int k = 0; k < 4; k++) {
        float2 to = e * float2(k % 2 * 2 - 1, k / 2 * 2 - 1);
        float3 sum = 0, squares = 0;
        for (int i = 0; i < (r + 1) * (r + 1); i++) {
            float3 c = p.at(p.uv + to * float2(i % (r + 1), i / (r + 1)));
            sum += c;
            squares += c * c;
        }
        sum /= n;
        float3 rest = squares / n - sum * sum;
        float restless = rest.x + rest.y + rest.z;
        if (restless < least) {
            least = restless;
            stroke = sum;
        }
    }
    // Light from the upper left lies on the ridges of the paint
    float2 w = e * r;
    float ridge = grey(p.at(p.uv - w * .5)) - grey(p.at(p.uv + w * .5));
    float2 q = p.uv / e;
    float weave = sin(q.x * 1.6) * sin(q.y * 1.6);
    float3 c = lerp(float3(grey(stroke)), stroke, v.vivid);
    return saturate(c * (1 + weave * v.canvas * .25) + ridge * v.paint * .35);
}
