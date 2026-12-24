// Thermal camera: warm things glow, all else is cold and blue. What the game marks is warm. Over the whole picture.
//
// scenes/start.toml, off at first:
//     [[screen]]
//     shader = "thermal"
//     strength = 0
// In a script. What hangs on an entity, like a coat, has its mark as well:
//     for _, e in world:all("guard") do e.mark = 1 end
//     engine.mark = 2                     -- hotter than people
//     world:screen("thermal", 1, 0.3)
struct Values {
    float warm = .62; // heat of mark 1, 0 to 1
    float hot = .9; // heat of mark 2 and above, 0 to 1
    float ground = .18; // heat of all else, 0 to 1
    float reach = 80; // so far it sees warm things, in metres, 5 to 300
    float grain = .04; // 0 to 0.3
    bool white = false; // white is hot, without any colours
}

float3 screen(Pixel p, Values v) {
    // The sensor is coarse
    float2 grid = float2(p.size.x / p.size.y, 1) * 300, at = (floor(p.uv * grid) + .5) / grid;
    uint m = p.mark_at(at);
    float light = dot(p.at(at), float3(.3, .6, .1));
    float heat = v.ground * (.6 + .8 * light);
    if (m > 0) {
        // The rim of a warm body is cooler than its middle
        float facing = saturate(-dot(p.normal_at(at), p.view));
        float far = saturate(1 - p.distance_at(at) / max(v.reach, 1));
        heat = lerp(heat, (m == 1 ? v.warm : v.hot) * (.72 + .28 * facing), smoothstep(0, .2, far));
    }
    heat = saturate(heat + (random(float3(at * 900, floor(p.time * 12))) - .5) * v.grain);
    if (v.white) return heat;
    // Black, blue, red, yellow, white
    float3 c = lerp(float3(.01, 0, .06), float3(.1, .02, .5), smoothstep(0, .25, heat));
    c = lerp(c, float3(.85, .1, .25), smoothstep(.25, .52, heat));
    c = lerp(c, float3(1, .72, .05), smoothstep(.52, .8, heat));
    return lerp(c, float3(1, 1, .92), smoothstep(.8, 1, heat));
}
