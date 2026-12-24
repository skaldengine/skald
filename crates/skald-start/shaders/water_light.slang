// Caustics: the light that waves gather into a dancing net, on everything below the water, and on the ceiling above it.
// It is part of the light: no net in the shadow, and only a faint one below the moon.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "water_light"
//     at = "light"
//     values = { level = 0.4 }        # height of the water in the scene
// [[water]] draws such light at its own ground already. This one is for caves, pools without water, or stronger light.
struct Values {
    float level = 0; // height of the water in the world
    float power = 1.2; // 0 to 4
    float size = 1.4; // of the meshes of the net, in metres, 0.2 to 6
    float speed = .6; // 0 to 3
    float above = 3; // so many metres above the water it still plays on what faces down, 0 to 20
    float far = 50; // no net beyond, in metres, 10 to 200
}

float net(float2 q, float t) {
    float2 a = cells(float3(q, t)), b = cells(float3(q * 1.3 + 4, t * 1.2 + 9));
    // Where two cells meet, light meets
    return (exp(-(a.y - a.x) * 9) + exp(-(b.y - b.x) * 9)) * .6;
}

float3 light(Lit l, Values v) {
    float deep = v.level - l.world.y;
    float fade = saturate((v.far - l.distance) / (v.far * .3));
    if (fade <= 0 || v.power <= 0) return l.usual;
    // Below, light falls the way the sun shines. Above, it comes back from the surface and only reaches what faces down
    float3 to = float3(l.sun_dir.x, max(l.sun_dir.y, .15), l.sun_dir.z);
    float on = deep > 0 ? saturate(dot(l.normal, l.sun_dir)) * l.lit : saturate(-l.normal.y) * .5;
    on *= deep > 0 ? exp(-deep * .12) : saturate(1 + deep / max(v.above, .01));
    if (on <= 0) return l.usual;
    float2 q = (l.world.xz + to.xz * deep / to.y) / max(v.size, .01);
    return l.usual + l.color * (1 - l.metal) * l.sun * net(q, l.time * v.speed) * on * fade * v.power;
}
