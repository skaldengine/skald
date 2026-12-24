// Comic: light in flat steps and an ink outline around everything. Over the whole picture.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "comic"
// In a script:
//     world:screen("comic", 0, 1)      -- away within a second, 1 brings it back
struct Values {
    float tones = 4; // how many steps of light
    float width = 1.5; // of the outline, in pixels
    float3 ink = float3(.03, .02, .04); // its colour
    float vivid = 1.3; // 1 keeps the colours, more makes them stronger
    float reach = 80; // no outlines beyond, in metres
}

float3 screen(Pixel p, Values v) {
    // The light goes in steps, the hue stays as it is
    float light = max(dot(p.color, float3(.3, .6, .1)), .002);
    float level = light * v.tones;
    float tone = max(floor(level) + smoothstep(.45, .55, frac(level)), .4) / v.tones;
    float3 poster = p.color * min(tone / light, 4);
    poster = saturate(lerp(float3(tone), poster, v.vivid));
    if (p.sky) return poster;

    // An outline is where the surface turns, or where something further away begins
    float3 n = p.normal_at(p.uv);
    float turn = 0, gap = 0;
    for (int k = 0; k < 2; k++) {
        float2 e = p.texel * v.width * (k == 0 ? float2(1, 0) : float2(0, 1));
        turn = max(turn, 1 - min(dot(n, p.normal_at(p.uv + e)), dot(n, p.normal_at(p.uv - e))));
        gap += abs(p.distance_at(p.uv + e) + p.distance_at(p.uv - e) - 2 * p.distance);
    }
    float drawn = max(smoothstep(.35, .7, turn), smoothstep(.03, .08, gap / p.distance));
    return lerp(poster, v.ink, drawn * smoothstep(v.reach, v.reach * .5, p.distance));
}
