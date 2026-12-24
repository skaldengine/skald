// Je Bildpunkt genau einmal das Material ausrechnen, aus der Nummer des Dreiecks.
#pragma once
#include "geometry_corner.slang"
#include "material.slang"
#include "relief.slang"
#include "view.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void resolve(uint3 id: SV_DispatchThreadID) {
    RICH = false;
    STUCK = false;
    pixel(id);
}
/// Dasselbe für Bildpunkte, deren Material Lack, `fabric` oder weitere Lagen hat, siehe SPLIT
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_rich(uint3 id: SV_DispatchThreadID) {
    RICH = true;
    STUCK = false;
    pixel(id);
}
/// Beide noch einmal, solange Aufkleber oder der Übergang zum Boden im Bild sein können
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_marked(uint3 id: SV_DispatchThreadID) {
    RICH = false;
    STUCK = true;
    pixel(id);
}
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_rich_marked(uint3 id: SV_DispatchThreadID) {
    RICH = true;
    STUCK = true;
    pixel(id);
}
/// Dreht sich die Normale innerhalb eines Bildpunkts, spiegelt er in viele Richtungen zugleich: Er ist rauer. Sonst
/// blitzten Schuppen, Nieten und Kanten in der Ferne in jedem Bild anders auf. x, y: Zuwachs der Normale je Bildpunkt.
/// Nach Tokuyoshi und Kaplanyan. Was die Normalen einer Textur streuen, steckt schon in ihren kleineren Stufen
float blunt(Frame* f, float rough, float3 x, float3 y) {
    if ((f->tests & T_SHINE) != 0) return rough;
    // Hochskaliert zählt der Bildpunkt der Ausgabe, wie bei den Texturen
    float spread = .5 * (dot(x, x) + dot(y, y)) * exp2(2 * f->mip_bias);
    return sqrt(sqrt(min(sq(sq(rough)) + min(spread, .18), 1)));
}
/// Rechnet der andere Durchgang dieses Cluster?
bool theirs(Instance* i, Cluster c) {
    return ((pc.f->materials[i->materials[c.counts >> 16]].flags & M_RICH) != 0) != RICH;
}
/// Rechnet das resolve_own? Ein Ding trägt oft nur an einer Stelle einen Shader des Spiels, und dessen
/// Durchgang ist für jeden Bildpunkt teuer. Wo Ecken verschoben sind, macht er das ganze Ding
bool owned(Instance* i, Cluster c) {
    return (i->flags & I_OWN) != 0
        && (!saves(pc.f, T_MATERIALS_OWN) || (i->flags & I_MOVED) != 0
            || (pc.f->materials[i->materials[c.counts >> 16]].flags & M_OWN) != 0);
}
/// GeoPush.phase: Beide Durchgänge laufen, und jeder lässt aus, was der andere rechnet
static const uint SPLIT = 2;
/// Material einmal je Pixel: Das Dreieck steht im Bild, seine Ecken werden hier noch einmal ausgerechnet
void pixel(uint3 id) {
    if (any(id.xy >= pc.size)) return;
    uint n = TU[pc.vis].Load(int3(id.xy, 0));
    // Einzeln, nicht als Schleife: Mit laufendem Index in den Push-Konstanten schreibt der Treiber von Intel in
    // fremde Bilder
#ifdef OWN
    if (n == 0) return; // den Himmel macht schon resolve
#endif
    bool split = (pc.phase & SPLIT) != 0;
    if (n == 0) {
        if (split && RICH) return;
        RW[pc.dst[0]][id.xy] = 0;
        RW[pc.dst[1]][id.xy] = 0;
        RW[pc.dst[2]][id.xy] = 0;
        // Der Himmel liegt unendlich weit: Nur die Drehung der Kamera bewegt ihn
        float2 uv = (float2(id.xy) + .5) * pc.f->res_inv;
        float4 h = mul(pc.f->vp_prev, float4(ray_dir(pc.f, uv), 0));
        float2 mv = h.w > 1e-6 ? h.xy / h.w * .5 + .5 - (uv - pc.f->jitter * pc.f->res_inv) : 0;
        RW[pc.dst[3]][id.xy] = float4(mv, 0, 0);
        RW[pc.dst[4]][id.xy] = 0;
        return;
    }
    Frame* f = pc.f;
    uint at = (n - 1) >> 7;
    if (at >= pc.w->max_clusters + pc.w->max_patches) return; // macht resolve_portrait
    uint2 c = pc.w->visible[at];
    bool raised = at >= pc.w->max_clusters;
    c.x = thing_of(c);
    Instance* i = f->instances + c.x;
#ifndef OWN
    if ((i->flags & I_LAND) != 0) return; // macht resolve_land
#endif
    Mesh* m = f->meshes + i->mesh;
    Slab sl;
    uint3 k = 0;
    // Eine Schleife statt dreier Aufrufe: Sonst übersetzt der Treiber von Intel eine halbe Minute daran
    Point e[3];
    float3 now[3], old[3];
#ifdef OWN
    float3 calm[3]; // ohne Verschiebung
#endif
    if (raised) {
        Shard p = open_patch(f, pc.w->visible[at]);
        sl = p.s;
#ifndef OWN
        if (owned(i, sl.c)) return;
#endif
        if (split && theirs(i, sl.c)) return;
        [loop]
        for (uint n0 = 0; n0 < 3; n0++) {
            e[n0] = patch_corner(p, grid_corner(n - 1 & 127, n0), now[n0], old[n0]);
#ifdef OWN
            calm[n0] = now[n0];
#endif
        }
    } else {
        sl = slab_drawn(f, m, pc.w->visible[at]);
#ifndef OWN
        if (owned(i, sl.c)) return;
#endif
        if (split && theirs(i, sl.c)) return;
        k = slab_tri(m, sl, n - 1 & 127);
        [loop]
        for (uint n0 = 0; n0 < 3; n0++) {
            e[n0] = drawn_point(m, sl, k[n0]);
            corner(f, i, m, sl, k[n0], e[n0].pos, e[n0].color, now[n0], old[n0]);
#ifdef OWN
            calm[n0] = OWN_FLAT;
#endif
        }
    }
    Point a = e[0], b = e[1], d = e[2];
    float3 p0 = now[0], p1 = now[1], p2 = now[2], q0 = old[0], q1 = old[1], q2 = old[2];
    Cluster cl = sl.c;
    // Sehstrahl gegen die Ebene des Dreiecks, dazu sein Zuwachs je Pixel
    VOut v;
    v.pixel = float2(id.xy) + .5;
    v.ids = uint2(c.x, i->materials[cl.counts >> 16]);
    float2 uv = v.pixel * f->res_inv;
    float4 h0 = mul(f->inv_vp, float4(uv * 2 - 1, 1e-3, 1));
    float iw = 1 / h0.w;
    float3 d0 = h0.xyz * iw - f->cam;
    float3 dx = mul(f->inv_vp, float4(2 * f->res_inv.x, 0, 0, 0)).xyz * iw;
    float3 dy = mul(f->inv_vp, float4(0, 2 * f->res_inv.y, 0, 0)).xyz * iw;
    float3 e1 = p1 - p0, e2 = p2 - p0, g = cross(e1, e2);
    float gg = max(dot(g, g), 1e-24), nd = dot(g, d0);
    nd = abs(nd) < 1e-14 ? 1e-14 : nd;
    float t = dot(g, p0 - f->cam) / nd;
    float3 P = d0 * t + f->cam - p0;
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
#define MIX(x, y, z) ((x) * b0 + (y) * b1 + (z) * b2)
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
    if ((f->materials[v.ids.y].flags & (M_GRAIN | M_UV_A)) == M_GRAIN)
        v.uv = b0 >= max(b1, b2) ? a.uv : b1 >= b2 ? b.uv : d.uv;
    v.geo = g / sqrt(gg) * (nd < 0 ? 1 : -1);
    v.color = MIX(unpack_u8(a.color), unpack_u8(b.color), unpack_u8(d.color));
    if (f->debug == 7) {
        uint h = (c.y * 2654435761u) ^ (c.x * 40503u);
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
    if (i->skinned != nullptr) {
        SkinnedVertex* s = i->skinned;
        uint3 vi = uint3(figure_vertex(m, cl, k.x), figure_vertex(m, cl, k.y), figure_vertex(m, cl, k.z));
        r0 = unpack_n(s[vi.x].normal);
        r1 = unpack_n(s[vi.y].normal);
        r2 = unpack_n(s[vi.z].normal);
        nn = MIX(r0, r1, r2);
        tg = MIX(unpack_n(s[vi.x].tangent & ~1u), unpack_n(s[vi.y].tangent & ~1u), unpack_n(s[vi.z].tangent & ~1u));
        hand = s[vi.x].tangent & 1;
    }
    v.normal = xform_n(i->m0, i->m1, i->m2, nn);
    v.tangent =
        float4(normalize(float3(dot(i->m0.xyz, tg), dot(i->m1.xyz, tg), dot(i->m2.xyz, tg))), hand != 0 ? -1 : 1);
#ifdef OWN
    OWN_SLOT = cl.counts >> 16;
    OWN_BASE = MIX(calm[0], calm[1], calm[2]);
#endif
    GOut o = shade(v);
    r1 -= r0;
    r2 -= r0;
    o.material.x = blunt(f, o.material.x, r1 * bx.x + r2 * bx.y, r1 * by.x + r2 * by.y);
    // Speicherbilder kennen kein sRGB: hier von Hand
    float3 al = o.albedo.rgb;
    al = select(al <= .0031308, al * 12.92, 1.055 * pow(max(al, 1e-5), 1 / 2.4) - .055);
    RW[pc.dst[0]][id.xy] = float4(al, o.albedo.a);
    RW[pc.dst[1]][id.xy] = o.normal;
    RW[pc.dst[2]][id.xy] = o.material;
    RW[pc.dst[3]][id.xy] = float4(o.motion, 0, 0);
    RW[pc.dst[4]][id.xy] = o.emissive;
}
