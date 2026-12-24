// Tilt shift: sharp in a strip across the picture, soft above and below. A town looks like a toy. Good from above.
//
// scenes/start.toml, one step blurs, the other mixes:
//     [[screen]]
//     name = "blurred"
//     shader = "tilt_shift"
//     picture = { size = 0.5, format = "color" }
//     repeat = 5
//     limit = 0.8
//     [[screen]]
//     shader = "tilt_shift"
struct Values {
    Picture blurred; // written by `draw`, read by `screen`
    float focus = .55; // where the sharp strip is, 0 is the upper edge, 0 to 1
    float strip = .22; // how high it is, 0 to 1
    float soft = .3; // how far it is from sharp to blurred, 0.05 to 1
    float vivid = 1.25; // colours like painted toys, 1 leaves them as they are, 0 to 2
}

float4 draw(Pixel p, Values v) {
    if (p.turn == 0) return float4(p.color, 1);
    float2 e = p.texel * (p.turn + .5);
    float4 sum = p.old(p.uv + e) + p.old(p.uv - e);
    return (sum + p.old(p.uv + float2(e.x, -e.y)) + p.old(p.uv + float2(-e.x, e.y))) / 4;
}

float3 screen(Pixel p, Values v) {
    float away = abs(p.uv.y - v.focus) - v.strip * .5;
    float3 c = lerp(p.color, v.blurred.at(p.uv).rgb, smoothstep(0, max(v.soft, .01), away));
    float grey = dot(c, float3(.3, .6, .1));
    return saturate(lerp(float3(grey), c, v.vivid));
}
