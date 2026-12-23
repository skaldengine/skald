// Cartoon water: flat colours in steps, a white line that breathes at the shore, a net of light on top. For a lake or
// a river.
//
// scenes/start.toml:
//     [[water]]
//     name = "lake"
//     pos = [0, -0.4, 0]
//     size = [60, 60]
//     waves = 0.2
//     shader = "toon_water"
struct Values {
    float3 deep = float3(.02, .20, .42); // colour of deep water
    float3 shallow = float3(.12, .62, .66); // colour at the shore
    float reach = 1.5; // metres down to the deep colour
    float shore = .22; // the white line reaches so deep, in metres
    float size = 1.8; // of the net, in metres
    float net = .35; // how strong it is
}

float web(float2 q, float time) {
    float2 c = cells(float3(q, time));
    return c.y - c.x;
}

void water(inout Water w, Point p, Values v) {
    float size = max(v.size, .05), px = p.pixel() / size;
    float2 q = p.uv / size;
    // Two layers drift and start again in turn. Each is invisible while it does
    float t = p.time * .2, a = frac(t), b = frac(t + .5);
    float2 way = w.flow.xz / (.2 * size);
    float c = lerp(web(q - way * (a - .5), t), web(q - way * (b - .5) + 7, t), abs(a - .5) * 2);
    float net = smoothstep(.1 + px, .05, c) * v.net * saturate(1.5 - px * 3);
    float edge = v.shore * (.7 + .3 * sin(p.time * 1.5 + noise(p.local * .5) * 9));
    float white = saturate(net + smoothstep(edge, edge * .8, w.depth) + w.fall);
    float deep = floor(saturate(w.depth / max(v.reach, .01)) * 3 + .5) / 3;
    w.color = lerp(lerp(v.shallow, v.deep, deep), float3(1.6), white);
    w.clear = lerp(.8, .05, white);
    w.foam = 0;
    w.normal = lerp(p.normal, w.normal, .3); // calmer than real waves
    w.mirror = .4 * (1 - white);
}
