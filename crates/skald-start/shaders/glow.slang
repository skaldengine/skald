// Glow: what is brighter than white shines beyond its edge, as wide and as strong as you like. Over the whole picture.
//
// scenes/start.toml, one step blurs what is bright, the other adds it:
//     [[screen]]
//     name = "soft"
//     shader = "glow"
//     at = "before"
//     picture = { size = 0.25 }
//     repeat = 6
//     limit = 0.6
//     [[screen]]
//     shader = "glow"
//     at = "before"
// `repeat` is how wide it gets, 3 is a rim of light, 8 is fog. The engine has a glare of its own, see `bloom` in [env].
struct Values {
    Picture soft; // written by `draw`, read by `screen`
    float from = 1.2; // how bright something has to be to glow, 1 is white, 0 to 5
    float power = .6; // 0 to 2
    float3 tint = float3(1, 1, 1); // colour of the glow
}

float4 draw(Pixel p, Values v) {
    // The first turn picks what is bright, from four places, so that a small lamp does not flicker
    if (p.turn == 0) {
        float2 e = p.texel * .25;
        float3 c = p.at(p.uv + e) + p.at(p.uv - e) + p.at(p.uv + float2(e.x, -e.y)) + p.at(p.uv + float2(-e.x, e.y));
        return float4(clamp(c / 4 - p.white * v.from, float3(0), float3(p.white * 30)), 1);
    }
    // All others blur what the one before left, each one a bit wider
    float2 e = p.texel * (p.turn + .5);
    float4 sum = p.old(p.uv + e) + p.old(p.uv - e);
    return (sum + p.old(p.uv + float2(e.x, -e.y)) + p.old(p.uv + float2(-e.x, e.y))) / 4;
}

float3 screen(Pixel p, Values v) { return p.color + v.soft.at(p.uv).rgb * v.tint * v.power; }
