// Sterne als kleine Lichtpunkte: die hellsten am richtigen Platz, die übrigen nach echter Häufigkeit gestreut.
#include "air.slang"
#include "noise.slang"
#include "view.slang"

struct Star {
    float3 dir; // im Netz der Sterne
    float light;
    float3 color;
    float seed;
};
struct Push {
    Frame* f;
    Star* s;
    uint depth;
};
[[vk::push_constant]] Push pc;

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] nointerpolation float3 color: COLOR;
};
static const float2 Q[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1), float2(-1, 1) };

[shader("vertex")]
V stars_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    Air* a = f->air;
    Star s = pc.s[vi / 6];
    float3 d = a->star_x * s.dir.x + a->star_y * s.dir.y + a->star_z * s.dir.z;
    V o;
    o.uv = Q[vi % 6];
    o.pos = mul(f->vp, float4(f->cam + d * 1000, 1));
    float2 uv = o.pos.xy / o.pos.w * .5 + .5;
    float3 c = s.color * s.light * a->stars;
    // Durch dicke Luft am Horizont flackern sie und verblassen
    c *= T2[a->trans].SampleLevel(S_LINEAR, trans_uv(eye_r(f), d.y), 0).rgb * smoothstep(-.02, .06, d.y);
    float unruhe = lerp(.62, .12, saturate(d.y * 1.6));
    c *= 1 + unruhe * sin(f->time * (5 + 9 * s.seed) + s.seed * 900) * sin(f->time * 3.7 + s.seed * 77);
    if ((a->on & AIR_CLOUDS) != 0) c *= T2[a->clouds].SampleLevel(S_LINEAR, uv, 0).a;
    if (dot(d, a->moon_dir) > cos(a->moon_size * 1.02)) c = 0;
    // Helle Sterne sind größer, nicht nur heller: So bleiben sie nach der Tonkurve unterscheidbar
    float px = 1.15 + .85 * saturate(log2(1 + s.light * 5) * .4);
    o.color = c / (px * px);
    o.pos.xy += o.uv * px * 2 * f->res_inv * o.pos.w;
    if (o.pos.w <= 0 || lum(c) < 1e-4) o.pos = float4(0, 0, -1, 1);
    return o;
}
[shader("fragment")]
float4 stars_fs(V v): SV_Target {
    if (T2[pc.depth].Load(int3(v.pos.xy, 0)).x > 0) discard;
    float r2 = dot(v.uv, v.uv);
    return float4(v.color * exp(-r2 * 3.2) * smoothstep(1, .6, r2), 0);
}
