// Under water: red goes first, the distance turns to water, light dances on the ground. Over the whole picture.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "underwater"
//     at = "before"
//     values = { level = 2.5 }        # height of the surface. The camera above it: nothing changes
struct Values {
    float level = 1000; // height of the surface in the world
    float clear = 14; // metres after which about a third of the green light is left
    float3 water = float3(.02, .16, .2); // colour of the distance
    float sway = 1; // how much everything sways
    float dance = 1.5; // light on the ground
}

float3 screen(Pixel p, Values v) {
    if (p.eye.y > v.level) return p.color;
    float3 q = float3(p.uv * float2(p.size.x / p.size.y, 1) * 5, p.time * .6);
    float2 at = p.uv + (float2(noise(q), noise(q + 40)) - .5) * .015 * v.sway;
    float3 c = p.at(at), w = p.world_at(at);
    float way = min(p.distance_at(at), 300);

    // The waves above bundle the light into a net. It fades with depth and lies only on what faces up
    if (way < 40 && v.dance > 0) {
        float2 net = cells(float3(w.xz * .7, p.time * .45));
        float deep = max(v.level - w.y, 0);
        c *= 1 + v.dance * smoothstep(.16, 0, net.y - net.x) * exp(-min(deep, 40) * .12) * saturate(p.normal_at(at).y);
    }
    float3 left = exp(-way / max(v.clear, .1) * float3(2.6, 1, .75));
    return c * left + v.water * p.white * (1 - left);
}
