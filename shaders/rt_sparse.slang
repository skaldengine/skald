// Licht mit weniger oder mehr als einem Strahl je Bildpunkt. In jeder Gruppe von 8 × 8 Punkten bekommen nur manche
// einen Strahl, jedes Bild andere, die übrigen fragen ihre Nachbarn. Die Arbeit liegt dicht am Anfang der Gruppe:
// So rechnen auf der Karte keine leeren Bahnen mit.
// MANY: mehrere Proben je Strahl. Eine eigene Fassung, denn schon die Schleife um einen Strahl macht ihn auf einer
// Arc A750 zwei- bis dreimal so teuer, auch wenn sie nur einmal läuft.
#ifndef WITH_CLEAR
#define NO_CLEAR
#endif
#include "rt_parts.slang"
#include "rt_sure.slang"

groupshared float4 G_AT[64]; // Normale, Abstand. a < 0: Himmel
groupshared float4 G_SUN[64]; // Sonne. a: 1 = eigener Strahl
groupshared float4 G_IND[64];
groupshared float4 G_REF[64];

/// Welcher Punkt der Gruppe den k-ten Strahl bekommt, wenn sich `stride` Punkte einen teilen
uint2 slot(uint k, uint stride, uint turn) {
    if (stride <= 1) return uint2(k & 7, k >> 3);
    if (stride == 2) {
        uint y = k >> 2;
        return uint2((k & 3) * 2 + ((y + turn) & 1), y);
    }
    static const uint2 O[4] = { uint2(0, 0), uint2(1, 1), uint2(1, 0), uint2(0, 1) };
    return uint2(k & 3, k >> 2) * 2 + O[turn & 3];
}
/// Mittel der Nachbarn mit eigenem Strahl, die auf derselben Fläche liegen
float4 borrow(groupshared float4 all[64], uint2 at) {
    float4 me = G_AT[at.y * 8 + at.x], sum = 0, any_ = 0;
    float w = 0, n = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) {
            int2 q = int2(at) + int2(x, y);
            if (any(q < 0) || any(q > 7)) continue;
            uint i = q.y * 8 + q.x;
            float4 c = all[i], g = G_AT[i];
            if (c.a <= 0 || g.a < 0) continue;
            float k = pow(saturate(dot(me.xyz, g.xyz)), 8) * exp(-abs(g.a - me.a) / (me.a * .02 + .01)) + 1e-4;
            sum += c * k;
            w += k;
            any_ += c;
            n++;
        }
    return w > 1e-3 ? sum / w : n > 0 ? any_ / n : float4(0);
}

[shader("compute")] [numthreads(8, 8, 1)]
void lighting_sparse(uint3 id: SV_DispatchThreadID, uint3 group: SV_GroupID, uint k: SV_GroupIndex) {
    Frame* f = pc.f;
    PREV_HDR = pc.prev_hdr;
    PREV_DEPTH = pc.prev_depth;
    uint2 base = group.xy * 8;
    Lit s, g;
    bool here = all(float2(id.xy) < f->res) && lit_at(f, id.xy, s);
    G_AT[k] = here ? float4(s.n, s.dist) : float4(0, 0, 0, -1);
    G_SUN[k] = 0;
    G_IND[k] = 0;
    G_REF[k] = 0;
    GroupMemoryBarrierWithGroupSync();

    uint r = seed_of(id.xy, f->number, 0);
    uint3 every = f->rays.xyz;
#ifdef MANY
    uint n = f->rays.w;
#endif
    if (k < 64 / every.x) {
        uint2 q = slot(k, every.x, f->number);
        if (all(float2(base + q) < f->res) && lit_at(f, base + q, g)) {
            float sun;
            // Nur mit einem Strahl je Bildpunkt: Sonst fielen beide Muster aufeinander
            if (every.x > 1 || !sun_sure(f, g, base + q, sun)) sun = sun_ray(f, g, base + q);
            G_SUN[q.y * 8 + q.x] = float4(sun, 0, 0, 1);
        }
    }
    if (every.y > 0 && k < 64 / every.y) {
        uint2 q = slot(k, every.y, f->number), px = base + q;
        if (all(float2(px) < f->res) && lit_at(f, px, g)) {
#ifdef MANY
            float3 c = 0;
            for (uint i = 0; i < n; i++) c += indirect_ray(f, g, blue2(f, px + i * 29, 2), f->reach.x, r).rgb;
            G_IND[q.y * 8 + q.x] = float4(c / n, 1);
#else
            G_IND[q.y * 8 + q.x] = float4(indirect_ray(f, g, blue2(f, px, 2), f->reach.x, r).rgb, 1);
#endif
        }
    }
    if (every.z > 0 && k < 64 / every.z) {
        uint2 q = slot(k, every.z, f->number + 1), px = base + q;
        if (all(float2(px) < f->res) && lit_at(f, px, g) && mirrors(f, g)) {
#ifdef MANY
            float3 c = 0;
            // Glatte Spiegel brauchen keine zweite Probe
            uint m = g.mt.x < .1 ? 1 : n;
            for (uint i = 0; i < m; i++) c += mirror_ray(f, g, blue2(f, px + i * 29, 3), f->reach.y, r);
            G_REF[q.y * 8 + q.x] = float4(c / m, 1);
#else
            G_REF[q.y * 8 + q.x] = float4(mirror_ray(f, g, blue2(f, px, 3), f->reach.y, r), 1);
#endif
        }
    }
    GroupMemoryBarrierWithGroupSync();

    if (any(float2(id.xy) >= f->res)) return;
    if (!here) {
        write_light(id.xy, 0, 0, 1);
        return;
    }
    if (write_flesh(f, s, id.xy, r)) return;
    float3 diff = 0, spec = 0;
    lamp_ray(f, s, id.xy, r, diff, spec);
    float4 sun = G_SUN[k].a > 0 ? G_SUN[k] : borrow(G_SUN, id.xy - base);
    float4 ind = G_IND[k].a > 0 || every.y == 0 ? G_IND[k] : borrow(G_IND, id.xy - base);
    diff += ind.a > 0 ? ind.rgb : plain_ambient(f, s, r);
    float4 mir = G_REF[k].a > 0 || every.z == 0 || !mirrors(f, s) ? G_REF[k] : borrow(G_REF, id.xy - base);
    spec += mir.a > 0 ? mir.rgb : plain_mirror(f, s, diff);
    write_light(id.xy, float4(diff, 0), spec, sun.x);
}
