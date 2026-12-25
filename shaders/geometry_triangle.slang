#pragma once
#include "cluster.slang"
#include "common.slang"
#include "math.slang"

/// Alles, was ein Material über seinen Pixel wissen muss
struct VOut {
    float2 pixel;
    float3 world, dwx, dwy; // Ort und sein Zuwachs je Pixel
    float3 place; // Ort für Texturen und Rauschen, siehe Frame.origin
    float3 local, dlx, dly; // dasselbe im Modell
    float2 uv, dux, duy;
    float3 geo, normal;
    float4 tangent;
    float4 color;
    float bend; // Krümmung im Modell, 1/m: groß an Kanten, unter 0 in Kehlen
    float3 shift; // Weg seit dem letzten Bild
    float3 rest, rest_t; // Normale im Ruhezustand: wählt bei Figuren die Projektionsachsen
    uint2 ids;
};

struct Spread {
    float3 weight;
    float3 normal[3];
    float2 x, y;
};
#define MIX(x, y, z) ((x) * b0 + (y) * b1 + (z) * b2)

[ForceInline]
VOut surface_at(Scene f, InstanceView i, MeshView m, Slab slab, inout uint2 at, uint3 k, uint2 px, inout Point e[3],
    inout float3 now[3], inout float3 old[3], out Spread o) {
    VOut v;
    Point a = e[0], b = e[1], d = e[2];
    float3 p0 = now[0], p1 = now[1], p2 = now[2], q0 = old[0], q1 = old[1], q2 = old[2];
    Cluster cl = slab.c;
    // Sehstrahl gegen die Ebene des Dreiecks, dazu sein Zuwachs je Pixel
    v.pixel = float2(px) + .5;
    v.ids = uint2(at.x, i.materials[cl.counts >> 16]);
    float2 uv = v.pixel * f.res_inv;
    float4 h0 = mul(f.inv_vp, float4(uv * 2 - 1, 1e-3, 1));
    float iw = 1 / h0.w;
    float3 d0 = h0.xyz * iw - f.cam;
    float3 dx = mul(f.inv_vp, float4(2 * f.res_inv.x, 0, 0, 0)).xyz * iw;
    float3 dy = mul(f.inv_vp, float4(0, 2 * f.res_inv.y, 0, 0)).xyz * iw;
    float3 e1 = p1 - p0, e2 = p2 - p0, g = cross(e1, e2);
    float gg = max(dot(g, g), 1e-24), nd = dot(g, d0);
    nd = abs(nd) < 1e-14 ? 1e-14 : nd;
    float t = dot(g, p0 - f.cam) / nd;
    float3 P = d0 * t + f.cam - p0;
    v.dwx = t * (dx - d0 * (dot(g, dx) / nd));
    v.dwy = t * (dy - d0 * (dot(g, dy) / nd));
    float3 g1 = cross(e2, g) / gg, g2 = cross(g, e1) / gg;
    float b1 = saturate(dot(g1, P)), b2 = saturate(dot(g2, P));
    if (b1 + b2 > 1) {
        float s = 1 / (b1 + b2);
        b1 *= s;
        b2 *= s;
    }
    float b0 = 1 - b1 - b2;
    float2 bx = float2(dot(g1, v.dwx), dot(g2, v.dwx)), by = float2(dot(g1, v.dwy), dot(g2, v.dwy));
    v.world = p0 + e1 * b1 + e2 * b2;
    v.shift = MIX(q0 - p0, q1 - p1, q2 - p2);
    float3 l1 = b.pos - a.pos, l2 = d.pos - a.pos;
    v.local = a.pos + l1 * b1 + l2 * b2;
    v.dlx = l1 * bx.x + l2 * bx.y;
    v.dly = l1 * by.x + l2 * by.y;
    float2 u1 = b.uv - a.uv, u2 = d.uv - a.uv;
    v.uv = a.uv + u1 * b1 + u2 * b2;
    v.dux = u1 * bx.x + u2 * bx.y;
    v.duy = u1 * by.x + u2 * by.y;
    // Bei Holz stehen in den UV Faserrichtungen, siehe `project`. Zwischen zwei Brettern gibt es keine mittlere: Die
    // Maserung verdrehte sich dort zu Knitterfalten, in der Ferne über ganze Dächer. Es gilt die der nächsten Ecke
    if ((f.materials[v.ids.y].flags & (M_GRAIN | M_UV_A)) == M_GRAIN)
        v.uv = b0 >= max(b1, b2) ? a.uv : b1 >= b2 ? b.uv : d.uv;
    v.geo = g / sqrt(gg) * (nd < 0 ? 1 : -1);
    v.color = MIX(unpack_u8(a.color), unpack_u8(b.color), unpack_u8(d.color));
    if (f.debug == 7) {
        uint h = (at.y * 2654435761u) ^ (at.x * 40503u);
        h ^= h >> 15;
        h *= 2246822519u;
        h ^= h >> 13;
        v.color = float4(unpack_u8(h).rgb, 0);
    }
    v.rest = MIX(a.normal, b.normal, d.normal);
    // Wie schnell sich die Normale dreht: An einer Kante schnell, auf der Fläche gar nicht
    float3 l3 = l2 - l1;
    v.bend = max(dot(b.normal - a.normal, l1) / max(dot(l1, l1), 1e-12),
        max(dot(d.normal - a.normal, l2) / max(dot(l2, l2), 1e-12),
            dot(d.normal - b.normal, l3) / max(dot(l3, l3), 1e-12)));
    v.rest_t = MIX(a.tangent, b.tangent, d.tangent);
    float3 nn = v.rest, tg = v.rest_t, r0 = a.normal, r1 = b.normal, r2 = d.normal;
    uint hand = a.left;
    if (given(i.skinned)) {
        Ref<SkinnedVertex> w = i.skinned;
        uint3 vi = uint3(figure_vertex(m, cl, k.x), figure_vertex(m, cl, k.y), figure_vertex(m, cl, k.z));
        r0 = unpack_n(w[vi.x].normal);
        r1 = unpack_n(w[vi.y].normal);
        r2 = unpack_n(w[vi.z].normal);
        nn = MIX(r0, r1, r2);
        tg = MIX(unpack_n(w[vi.x].tangent & ~1u), unpack_n(w[vi.y].tangent & ~1u), unpack_n(w[vi.z].tangent & ~1u));
        hand = w[vi.x].tangent & 1;
    }
    v.normal = xform_n(i.m0, i.m1, i.m2, nn);
    v.tangent =
        float4(normalize(float3(dot(i.m0.xyz, tg), dot(i.m1.xyz, tg), dot(i.m2.xyz, tg))), hand != 0 ? -1 : 1);
    o.weight = float3(b0, b1, b2);
    o.normal[0] = r0;
    o.normal[1] = r1;
    o.normal[2] = r2;
    o.x = bx;
    o.y = by;
    return v;
}
#undef MIX
