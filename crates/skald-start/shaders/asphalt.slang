// Asphalt: a race track without a texture, with tyre marks and the line that cars drive dry in the rain.
//
// materials.toml:
//     [track_road]
//     special = "road"
//     shader = "asphalt"
// track_road is what the road of tracks/<name>.toml wears. `special = "road"` fills p.rubber and p.dry.
struct Values {
    float3 color = float3(.055, .056, .06); // colour of the road
    float3 rubber = float3(.012, .012, .013); // colour of the tyre marks
    float grain = 140; // stones per metre
    float marks = 1; // 0 to 1, how dark the tyre marks get
    float film = .6; // 0 to 1, how much the dry line stands out in the rain
}

void surface(inout Surface s, Point p, Values v) {
    // Stones finer than a pixel would only flicker, so they fade into their mean
    float seen = saturate(1.5 - p.pixel() * v.grain);
    float stone = lerp(.5, random(floor(float3(p.uv * v.grain, 1))), seen);
    float patch = fbm(float3(p.uv * float2(.6, .15), 4), 3);
    float worn = saturate(p.rubber) * v.marks;
    s.color = v.color * (.6 + .5 * stone + .5 * patch);
    s.color = lerp(s.color, v.rubber, worn * .85);
    s.color *= 1 + p.dry * v.film * .5;
    s.rough = lerp(.82 + .12 * stone, .62, worn);
    s.metal = 0;
}
