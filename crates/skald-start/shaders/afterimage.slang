// Afterimage: what the game marks leaves copies of itself behind that fade. For a dash, a blade, a ghost.
//
// scenes/start.toml, one step remembers, the other shows it:
//     [[screen]]
//     name = "trace"
//     shader = "afterimage"
//     at = "before"
//     picture = { size = 0.5 }
//     [[screen]]
//     shader = "afterimage"
//     at = "before"
// In a script, while something should leave them:
//     hero.mark = 1
//     wait(0.4)
//     hero.mark = 0
struct Values {
    Picture trace; // written by `draw`, read by `screen`
    float seconds = .25; // after which a third is left, 0 to 2
    float power = .6; // how much they cover, 0 to 1
    float3 tint = float3(.4, 1.4, 3); // colour they turn into
    float tinted = .6; // how much of it, 0 is the thing as it was, 0 to 1
    int mark = 1; // only things with this mark leave a trace
}

float4 draw(Pixel p, Values v) {
    if (int(p.mark_at(p.uv)) == v.mark) return float4(min(p.color, p.white * 8), 1);
    if (p.first) return 0;
    // They stay at their place in the world: when the camera turns, they move with what is behind them
    return p.old(p.uv - p.motion_at(p.uv)) * exp(-p.dt / max(v.seconds, .001));
}

float3 screen(Pixel p, Values v) {
    if (int(p.mark_at(p.uv)) == v.mark) return p.color;
    float4 t = v.trace.at(p.uv);
    if (t.a < .004) return p.color;
    float3 was = t.rgb / t.a;
    float light = dot(was, float3(.3, .6, .1));
    return lerp(p.color, lerp(was, v.tint * light, v.tinted), saturate(t.a) * v.power);
}
