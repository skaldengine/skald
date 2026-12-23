// Lava: a crust that drifts with the current, and light that shines through its cracks. For a river or a lake.
//
// scenes/start.toml:
//     [[water]]
//     name = "lava"
//     path = [[0, 0.4, 10, 5], [1, 0.2, 0, 6], [0, 0, -30, 6]]
//     flow = 0.5
//     waves = 0
//     clear = 0.05
//     color = [0.02, 0.012, 0.01]
//     shader = "lava"
// In a script, to let it cool down:
//     world:pool("lava"):shade{ heat = 0.2 }
struct Values {
    float3 light = float3(9, 1.9, .2); // colour of what glows
    float heat = 1; // 0 is cold rock
    float size = 1.6; // of a piece of the crust, in metres
    float crack = .09; // width of the cracks, 0 to 1
}

// 0 in the cracks, larger in the middle of a piece
float crust(float2 q) {
    float2 c = cells(float3(q, 3));
    return c.y - c.x;
}

void water(inout Water w, Point p, Values v) {
    float size = max(v.size, .05), px = p.pixel() / size;
    float2 q = p.uv / size + noise(p.world * .7) * .5;
    // Two layers drift and start again in turn. Each is invisible while it does
    float t = p.time * .1, a = frac(t), b = frac(t + .5);
    float2 way = w.flow.xz / (.1 * size);
    float c = lerp(crust(q - way * (a - .5)), crust(q - way * (b - .5) + 7), abs(a - .5) * 2);
    float hot = smoothstep(v.crack + .1 + px, 0, c);
    float under = smoothstep(.45, .85, noise(float3(q * .6, p.time * .08))) * .12; // glows through thin places
    w.glow = v.light * v.heat * max(hot * hot + under, w.fall * .4);
    w.color = .02;
    w.clear = .05;
    w.foam = 0;
    w.foam_color = float3(.5, .12, .03); // where it falls
    w.mirror = .15;
}
