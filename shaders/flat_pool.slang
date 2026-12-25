#include "flat_types.slang"

struct Pool {
    float4 area;
    float3 color;
    float clear;
    float3 deep;
    float waves;
    float3 foam;
    float reflect;
    Ref<float> heights;
    uint count, behind;
    float glow, flow;
    float2 at;
};
struct Push {
    Ref<Flat> f;
    Ref<Pool> pool;
};
PASS(Push);
#define POOL ONE(pc.pool)

#ifdef WEB
[[vk::binding(4, 2)]] Texture2D<float4> BEHIND;
#else
#define BEHIND T2[POOL.behind]
#endif

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 at: AT;
};
[shader("vertex")]
V vs(uint vi: SV_VertexID) {
    static const float2 Q[6] = { float2(0, 0), float2(1, 0), float2(1, 1), float2(0, 0), float2(1, 1), float2(0, 1) };
    float4 a = POOL.area;
    a.w += 1;
    V o;
    o.at = lerp(a.xy, a.zw, Q[vi]);
    o.pos = PLACED(float4((o.at + FLAT.nudge) / FLAT.half_size * float2(1, -1), 0, 1));
    return o;
}
float3 behind(float2 p) {
    float2 uv = clamp(flat_uv(FLAT, p), .002, .998);
    if (FLAT.pixel) uv = (floor(uv * FLAT.size) + .5) / FLAT.size;
    return BEHIND.SampleLevel(S_LINEAR, uv, 0).rgb;
}
float surface(float x) {
    View<Pool> w = POOL;
    float s = saturate((x - w.area.x) / (w.area.z - w.area.x)) * (w.count - 1);
    uint i = min(uint(s), w.count - 2);
    float h = lerp(w.heights[i], w.heights[i + 1], s - i), t = FLAT.time;
    float q = x + w.at.x - w.flow * t;
    return w.area.w + h
        + w.waves * (sin(q * 1.7 + t * 1.5) * .6 + sin(q * 3.9 - t * 2.1) * .3 + sin(q * 7.3 + t * 3.1) * .15);
}
[shader("fragment")]
float4 fs(V v): SV_Target {
    View<Pool> w = POOL;
    float2 p = v.at;
    float px = 1 / FLAT.texels, t = FLAT.time;
    float top = surface(p.x);
    if (FLAT.pixel) top = round(top / px) * px;
    float d = top - p.y, cover = 1;
    if (!FLAT.pixel) {
        cover = saturate(d / px + .5);
        d = cover > 0 ? max(d, 0) : d;
    }
    if (d < 0) discard;
    float2 q = p + w.at - float2(w.flow * t, 0);
    float wob = sin(q.y * 7 + t * 2.2 + sin(q.x * 1.3) * 1.5) * .6 + sin(q.y * 13 - t * 3.1 + q.x * .7) * .4;
    float3 c = behind(p + float2(wob * .06 * saturate(d * 2), 0));
    float2 uv = flat_uv(FLAT, p);
    float3 l0 = FLAT.lit ? FRONT_OF(FLAT).SampleLevel(S_LINEAR, uv, 0).rgb : 1;
    float3 light = (FLAT.lit ? FLAT.ambient : 0) + l0;
    float k = 1 - exp(-d / w.clear * 2.2);
    c = c * lerp(1, w.color * 2.2, saturate(.35 + k)) * (1 - k * .8);
    c += lerp(w.color * .35, w.deep, saturate(k * 1.5)) * light * lerp(.45, 1, k);
    float n = value2(q * float2(1.6, .7) + float2(t * .35, t * .2))
            - value2(q * float2(1.9, .8) - float2(t * .3, -t * .15) + 5);
    float net = pow(saturate(1 - abs(n) * 3.2), 4) * exp(-d * .8) * saturate(d * 3);
    if (FLAT.pixel) net = floor(net * 3 + .4) / 3;
    c += net * w.color * light * .9;
    if (w.reflect > 0) {
        float r = d * 1.15, shake = (wob * .5 + sin(q.y * 21 + t * 4) * .5) * (.03 + d * .10);
        float2 m = float2(p.x + shake, top + r);
        float in_view = saturate((FLAT.half_size.y - m.y) / .6);
        c = lerp(c, behind(m) * lerp(1, w.color * 2, .3), w.reflect * exp(-d * .9) * in_view);
    }
    c += w.color * w.glow * (1.4 * exp(-d * 1.2) + .35 + net);
    float line = max(px * 1.01, .035);
    float on = FLAT.pixel ? (d < line ? 1 : 0) : saturate((line - d) / px + .5);
    if (d < line * 2.5) c += w.foam * light * .12;
    c = lerp(c, w.foam * (light * .9 + w.glow), .85 * on);
    return float4(c * cover, cover);
}
[shader("fragment")]
float4 emit_fs(V v): SV_Target {
    float d = surface(v.at.x) - v.at.y;
    if (d < 0) discard;
    return float4(POOL.color * POOL.glow * exp(-d) * 1.5, 1);
}
