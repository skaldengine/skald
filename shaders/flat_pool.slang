// `[[pool]]`: Wasser von der Seite. Dahinter schwankt das Bild, obenauf spiegelt es sich, in der Tiefe wird es dunkel.
#include "flat_types.slang"

struct Pool {
    /// Links, unten, rechts, oben ab der Bildmitte
    float4 area;
    float3 color;
    float clear;
    float3 deep;
    float waves;
    float3 foam;
    float reflect;
    float* heights;
    uint count, behind;
    float glow, flow;
    /// Bildmitte in der Welt, damit Wellen an ihrem Ort bleiben
    float2 at;
};
struct Push {
    Flat* f;
    Pool* pool;
};
[[vk::push_constant]] Push pc;

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 at: AT;
};
[shader("vertex")]
V vs(uint vi: SV_VertexID) {
    static const float2 Q[6] = { float2(0, 0), float2(1, 0), float2(1, 1), float2(0, 0), float2(1, 1), float2(0, 1) };
    float4 a = pc.pool->area;
    a.w += 1;
    V o;
    o.at = lerp(a.xy, a.zw, Q[vi]);
    o.pos = float4((o.at + pc.f->nudge) / pc.f->half_size * float2(1, -1), 0, 1);
    return o;
}
float3 behind(float2 p) {
    float2 uv = clamp(flat_uv(pc.f, p), .002, .998);
    if (pc.f->pixel) uv = (floor(uv * pc.f->size) + .5) / pc.f->size;
    return T2[pc.pool->behind].SampleLevel(S_LINEAR, uv, 0).rgb;
}
/// Höhe des Spiegels an dieser Stelle
float surface(float x) {
    Pool* w = pc.pool;
    float s = saturate((x - w->area.x) / (w->area.z - w->area.x)) * (w->count - 1);
    uint i = min(uint(s), w->count - 2);
    float h = lerp(w->heights[i], w->heights[i + 1], s - i), t = pc.f->time;
    float q = x + w->at.x - w->flow * t;
    return w->area.w + h
        + w->waves * (sin(q * 1.7 + t * 1.5) * .6 + sin(q * 3.9 - t * 2.1) * .3 + sin(q * 7.3 + t * 3.1) * .15);
}
[shader("fragment")]
float4 fs(V v): SV_Target {
    Pool* w = pc.pool;
    float2 p = v.at;
    float px = 1 / pc.f->texels, t = pc.f->time;
    float top = surface(p.x);
    if (pc.f->pixel) top = round(top / px) * px;
    float d = top - p.y, cover = 1;
    if (!pc.f->pixel) { // Sonst stiege der Spiegel in Stufen von einem Bildpunkt
        cover = saturate(d / px + .5);
        d = cover > 0 ? max(d, 0) : d;
    }
    if (d < 0) discard;
    float2 q = p + w->at - float2(w->flow * t, 0);
    // Von der Seite: waagerechte Schlieren, die mit der Tiefe ruhiger werden
    float wob = sin(q.y * 7 + t * 2.2 + sin(q.x * 1.3) * 1.5) * .6 + sin(q.y * 13 - t * 3.1 + q.x * .7) * .4;
    float3 c = behind(p + float2(wob * .06 * saturate(d * 2), 0));
    float2 uv = flat_uv(pc.f, p);
    float3 l0 = pc.f->lit ? T2[pc.f->l0].SampleLevel(S_LINEAR, uv, 0).rgb : 1;
    float3 light = (pc.f->lit ? pc.f->ambient : 0) + l0;
    float k = 1 - exp(-d / w->clear * 2.2);
    c = c * lerp(1, w->color * 2.2, saturate(.35 + k)) * (1 - k * .8);
    c += lerp(w->color * .35, w->deep, saturate(k * 1.5)) * light * lerp(.45, 1, k);
    // Lichtnetz, das mit der Tiefe verblasst
    float n = value2(q * float2(1.6, .7) + float2(t * .35, t * .2))
            - value2(q * float2(1.9, .8) - float2(t * .3, -t * .15) + 5);
    float net = pow(saturate(1 - abs(n) * 3.2), 4) * exp(-d * .8) * saturate(d * 3);
    if (pc.f->pixel) net = floor(net * 3 + .4) / 3;
    c += net * w->color * light * .9;
    // Spiegelbild: gestaucht, zerrissen und nur nah am Spiegel
    if (w->reflect > 0) {
        float r = d * 1.15, shake = (wob * .5 + sin(q.y * 21 + t * 4) * .5) * (.03 + d * .10);
        float2 m = float2(p.x + shake, top + r);
        // Was darüber liegt, ist nicht gezeichnet. Hart begrenzt zöge eine Kante mit der Kamera durchs Wasser
        float in_view = saturate((pc.f->half_size.y - m.y) / .6);
        c = lerp(c, behind(m) * lerp(1, w->color * 2, .3), w->reflect * exp(-d * .9) * in_view);
    }
    c += w->color * w->glow * (1.4 * exp(-d * 1.2) + .35 + net);
    float line = max(px * 1.01, .035);
    float on = pc.f->pixel ? (d < line ? 1 : 0) : saturate((line - d) / px + .5);
    if (d < line * 2.5) c += w->foam * light * .12;
    c = lerp(c, w->foam * (light * .9 + w->glow), .85 * on);
    return float4(c * cover, cover);
}
/// Leuchtendes Wasser beleuchtet seine Ufer
[shader("fragment")]
float4 emit_fs(V v): SV_Target {
    float d = surface(v.at.x) - v.at.y;
    if (d < 0) discard;
    return float4(pc.pool->color * pc.pool->glow * exp(-d) * 1.5, 1);
}
