// Spuren hinter Teilchen: Jedes merkt sich seine letzten Orte, ein Band verbindet sie. Sind alle Plätze vergeben, geht
// der älteste an das neueste Teilchen über.
#pragma once
#include "effect_draw.slang"
#include "effect_types.slang"

/// Platz der Spur + 1, 0 = keine
uint trail_of(Part p) { return p.flags >> 16; }
/// Ein neues Teilchen bekommt eine Spur
void trace_from(inout Part p, uint i) {
    uint k;
    InterlockedAdd(pc.count->trail_next, 1, k);
    k %= TRAILS;
    FxTrail* t = pc.world->trails + k;
    t->owner = i;
    t->head = 0;
    for (uint n = 0; n < TRAIL; n++) t->at[n] = float4(p.pos, pc.f->time);
    p.flags = p.flags & 0xffff | (k + 1) << 16;
}
/// Ein Bild weiter: In gleichen Abständen wird der Ort gemerkt
void trace_on(inout Part p, FxKind* k, uint i) {
    uint nr = trail_of(p);
    if (nr == 0) return;
    FxTrail* t = pc.world->trails + (nr - 1);
    if (t->owner != i) {
        p.flags &= 0xffff;
        return;
    }
    if (any(pc.shift != 0))
        for (uint n = 0; n < TRAIL; n++) t->at[n] = float4(t->at[n].xyz + pc.shift, t->at[n].w);
    if (pc.f->time - t->at[t->head].w >= k->trail / (TRAIL - 2)) {
        uint h = (t->head + 1) % TRAIL;
        t->at[h] = float4(p.pos, pc.f->time);
        t->head = h;
    }
    uint at;
    InterlockedAdd(pc.count->trail_verts, (TRAIL - 1) * 6, at);
    at /= (TRAIL - 1) * 6;
    if (at < TRAILS) pc.world->trailing[at] = i;
}

struct Band {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV; // quer von -1 bis 1, längs das Alter von 0 bis 1
    [[vk::location(1)]] float w: W;
    [[vk::location(2)]] nointerpolation float4 color: COLOR; // a = 0 leuchtet nur
    [[vk::location(3)]] nointerpolation float4 fog: FOG;
    [[vk::location(4)]] nointerpolation float2 k: KIND; // Deckkraft, Weichheit
};
/// Ort Nummer n hinter dem Teilchen, 0 ist es selbst
float4 trail_at(FxTrail* t, Part p, uint n) {
    return n == 0 ? float4(p.pos, pc.f->time) : t->at[(t->head + TRAIL + 1 - n) % TRAIL];
}
[shader("vertex")]
Band fx_trail_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    uint quad = vi / 6, seg = quad % (TRAIL - 1), i = pc.world->trailing[quad / (TRAIL - 1)];
    Band o = {};
    Part p = pc.parts[i];
    FxKind* k = kind_of(p);
    uint nr = trail_of(p);
    if (nr == 0 || k->trail <= 0) return o;
    FxTrail* t = pc.world->trails + (nr - 1);
    // Ein neues Teilchen hat den Platz in diesem Bild übernommen
    if (t->owner != i) return o;
    float2 e = Q[vi % 6];
    uint n = seg + (e.y > 0 ? 1 : 0);
    float4 a = trail_at(t, p, n), b = trail_at(t, p, max(n, 1) - 1), c = trail_at(t, p, min(n + 1, TRAIL - 1));
    // Das Ende gleitet zwischen zwei gemerkten Orten nach, statt zu springen
    float end = f->time - k->trail;
    if (a.w < end) a = lerp(a, b, saturate((end - a.w) / max(b.w - a.w, 1e-4)));
    float old = saturate((f->time - a.w) / k->trail);
    float3 v = f->cam - a.xyz, dir = b.xyz - c.xyz;
    float d = length(v), life = p.age / p.life;
    float3 side = cross(dir, v);
    // Steht es still, hat das Band keine Breite
    side = dot(side, side) < 1e-12 ? float3(0) : normalize(side);
    float px = 1 / (pixel_size(f) * max(d, .05));
    float size = p.size * size_over(k, life) * k->trail_width * lerp(1, .15, old);
    float4 col = half4_of(p.tint) * color_over(k, life);
    // Dünner als ein Bildpunkt: durchsichtiger statt schmaler
    float thin = min(size * px * 2 / 1.2, 1);
    size = max(size, .6 / px);
    o.pos = mul(f->vp, float4(a.xyz + side * e.x * size, 1));
    o.uv = float2(e.x, old);
    o.w = o.pos.w;
    if (k->lit > 0) {
        float4 seen = unpack_u8(p.seen);
        float3 l = f->sun_color * seen.x * .28 + half4_of(p.lamp).rgb * .22 + f->ambient * lerp(.25, 1, seen.y) * .9;
        col.rgb *= lerp(float3(1), l, saturate(k->lit));
    }
    o.color = float4(col.rgb, k->lit > 0 ? 1 : 0);
    o.k = float2(saturate(col.a) * thin * smoothstep(.1, .6, d), max(k->soft * .3, size));
    o.fog = air_at(f, mul(f->vp, float4(a.xyz, 1)));
    return o;
}
[shader("fragment")]
Over fx_trail_fs(Band v) {
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x, gap = (z <= 0 ? 1e4 : pc.f->near / z) - v.w;
    if (gap < 0 || other_side(pc.pane, v.pos.xy, v.w)) discard;
    float a = v.k.x * sq(1 - v.uv.y) * smoothstep(1, .15, abs(v.uv.x)) * saturate(gap / max(v.k.y, .003) + .3);
    if (a < .002) discard;
    float4 c = float4(v.color.rgb * a, v.color.a * a);
    c.rgb = c.rgb * v.fog.a + v.fog.rgb * c.a;
    return over(pc.f, c);
}
