// Oberfläche von bewegtem Wasser zeichnen: Kacheln, deren Ecken der Dünung, den gerechneten Zellen und den Wellen des
// offenen Meeres folgen, siehe water_ocean.slang. Gegenstück: crates/skald-render/src/frame/water/tiles.rs
#pragma once
#include "water_surface.slang"

static const uint QUADS = 16;
static const float RANGE = 2.4;

/// Brechende Kämme kippen nach vorn über
float2 lean(Tide* t, float2 p, float2 u) {
    float4 st = T2[t->stream].SampleLevel(S_LINEAR, u, 0);
    float2 e = float2(t->size / float(t->n) * 3, 0) / t->size;
    float2 g = float2(
        T2[t->level].SampleLevel(S_LINEAR, u + e.xy, 0).x - T2[t->level].SampleLevel(S_LINEAR, u - e.xy, 0).x,
        T2[t->level].SampleLevel(S_LINEAR, u + e.yx, 0).x - T2[t->level].SampleLevel(S_LINEAR, u - e.yx, 0).x);
    float l = length(g);
    if (l < .02 || l > 6) return 0;
    return -g / l * saturate(st.z) * min(l * 1.4, .7);
}

/// pc.src: Adresse der Kacheln steht in pc.h0. pc.id: Gewässer
[shader("vertex")]
WOut sea_vs(uint vi: SV_VertexID, uint ii: SV_InstanceID) {
    Frame* f = pc.f;
    Water* w = pc.w + pc.id;
    Tide* t = pc.s->tide;
    Live* l = t->list + pc.id;
    float4 tile = ((float4*)pc.h0)[ii];
    float size = tile.z;
    WOut o = {};
    o.pos = float4(0, 0, -1, 1);
    // Liegt die ganze Kachel neben dem Bild?
    float3 mid = float3(tile.x + size * .5, l->level, tile.y + size * .5);
    bool ocean = l->ocean != nullptr;
    float room = size * .72 + 6 + (ocean ? l->ocean->height * 1.2 : 0);
    for (int k = 0; k < 4; k++)
        if (dot(f->frustum[k].xyz, mid) + f->frustum[k].w < -room) return o;

    uint q = vi / 6;
    float2 c = float2(uint2(q % QUADS, q / QUADS) + Q[vi % 6]);
    float2 p = tile.xy + c / float(QUADS) * size;
    // Zur nächsten Größe hin rücken die Ecken auf das gröbere Raster
    float far = length(float3(p - f->cam.xz, tile.w)) / (size * RANGE);
    float k = saturate((far - 1.6) / .38);
    p -= frac(c * .5) * 2 / float(QUADS) * size * k;
    p = clamp(p, l->lo, l->hi);

    float dist = length(float3(p - f->cam.xz, tile.w)), px = size / float(QUADS) * .5;
    float s = share(l, p), y = l->level, wet = 1, deep = 9;
    float2 flow = 0, slope = 0, side = 0;
    bool main = pc.id == t->main && covers(t, p);
    float gate = 0;
    if (in_cells(l, p)) {
        // Ein Viereck bleibt ganz auf der Seite eines Tors, auf der seine Mitte liegt
        float2 at = p;
        if (size <= 16) {
            float2 home = tile.xy + (float2(uint2(q % QUADS, q / QUADS)) + .5) / float(QUADS) * size;
            home = side_of(l, home);
            for (int i = 1; i < 4 && gate == 0; i++) gate = barred(l, lerp(home, p, i / 3.)) ? 1 : 0;
            if (gate > 0) at = home;
        }
        Pond a = pond_at(l, at);
        y = a.y;
        wet = a.wet > .001 ? 1 : 0;
        if (y < -9000) y = l->level;
        deep = a.depth;
        flow = a.flow;
        slope = a.slope;
        if (main) {
            float2 u = in_window(t, at);
            float2 v = T2[t->level].SampleLevel(S_LINEAR, u, 0).xy;
            if (abs(v.x - y) < 3) {
                y = v.x;
                wet = 1;
                side = lean(t, p, u);
            }
        }
    }
    if (s > 0) {
        float3 a = swell(l, p, px);
        if (ocean) {
            // Eine Welle braucht mehrere Ecken. An den Fugen zur nächsten Größe sind beide Seiten gleich grob
            float gap = lerp(size, size * 2, k) / float(QUADS);
            float calm = ocean_calm(ocean_depth(l->ocean, l->level, p), l->ocean->height);
            if (calm > 0) a += ocean_move(l->ocean, p, gap) * calm;
        }
        y = lerp(y, l->level + a.y, s);
        side += a.xz * s;
    }
    o.world = float3(p.x + side.x, y, p.y + side.y);
    o.flow = float4(flow, 0, 0);
    o.uv = float4(p, wet, gate);
    o.half = s;
    o.n = normalize(float3(-slope.x, 1, -slope.y));
    // Auf dem Meer gehören die kleinen Wellen zum selben Wind, ihre Höhe sieht niemand
    if (!ocean || s < 1) o.world += displace(f, o.world, w->waves * saturate(deep * 1.5)) * wet * (ocean ? 1 - s : 1);
    o.pos = mul(f->vp, float4(o.world, 1));
    return o;
}
[shader("fragment")]
FOut sea_fs(WOut v) {
    if (v.uv.z < .6 || T2[pc.s->depth].Load(int3(int2(v.pos.xy), 0)).x > v.pos.z) discard;
    Tide* t = pc.s->tide;
    if (t->hulls_n > 0 && in_hull(t, v.world)) discard;
    // Was über das Tor hinausragt, gehört der anderen Seite
    Live* l = t->list + pc.id;
    if (v.uv.w > 0 && in_cells(l, v.world.xz)) {
        Pond a = pond_at(l, side_of(l, v.world.xz));
        if (a.wet > .001 && abs(a.y - v.world.y) > .3) discard;
    }
    FOut o;
    o.flow = v.flow;
    o.n = float4(oct_enc(normalize(v.n)), v.half, pc.id + 1);
    o.uv = float4(v.uv.xy, 0, 0);
    return o;
}
