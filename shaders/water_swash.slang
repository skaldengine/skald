// Das Fenster vor der Kamera: Spiegel und Strömung des gerechneten Wassers in feiner Auflösung, Schaum, der mit ihm
// treibt und vergeht, und die Nässe, die es zurücklässt. Dazu die Karte aller Wasserstände für die Materialien.
#pragma once
#include "math.slang"
#include "noise.slang"
#include "water_live.slang"

struct Swash {
    Frame* f;
    Tide* t;
    float4* drops; // x, z, Radius, Stärke
    float2 shift; // Zellen seit dem letzten Bild
    uint drops_n;
    uint fresh;
    uint a, b, c, d;
    float2 corner; // Karte aller Wasserstände
    float step;
    uint n;
    float dt; // 0, solange das Spiel steht
};
[[vk::push_constant]] Swash pc;

/// Gewichte einer kubischen B-Spline: glatt genug, dass Lichter nicht an Zellkanten knicken
float4 spline(float f) {
    float g = 1 - f;
    return float4(g * g * g, 3 * f * f * f - 6 * f * f + 4, 3 * g * g * g - 6 * g * g + 4, f * f * f) / 6;
}
LiveCell cell_at(Live* l, int2 c) {
    c = clamp(c, int2(0), int2(l->nx, l->nz) - 1);
    return l->cells[c.y * int(l->nx) + c.x];
}
/// Spiegel aus 16 Zellen. Hinter einer Wand liegt anderes Wasser: Es zählt nur, was über nasse Zellen zu erreichen ist
Pond smooth_pond(Live* l, float2 p) {
    Pond o = {};
    p = side_of(l, p);
    float2 u = (p - l->corner) / l->cell - .5;
    int2 c = int2(floor(u));
    float2 f = u - float2(c);
    float4 wx = spline(f.x), wz = spline(f.y);
    int2 own = int2(round(u));
    LiveCell[16] z;
    for (int k = 0; k < 16; k++) z[k] = cell_at(l, c + int2(k & 3, k >> 2) - 1);
#define DEEP(q) halves(z[clamp(q.y, 0, 3) * 4 + clamp(q.x, 0, 3)].deep).x
    int2 me = own - c + 1;
    bool dry = DEEP(me) <= 0;
    float w = 0;
    for (int k = 0; k < 16; k++) {
        float2 deep = halves(z[k].deep);
        if (deep.x <= 0) continue;
        int2 q = int2(k & 3, k >> 2), way = q - me;
        if (!dry && max(abs(way.x), abs(way.y)) > 1 && DEEP((me + way / 2)) <= 0) continue;
        float a = wx[q.x] * wz[q.y];
        w += a;
        o.y += z[k].level * a;
        o.depth += deep.x * a;
        o.churn += deep.y * a;
        o.flow += halves(z[k].flow) * a;
    }
#undef DEEP
    o.wet = w;
    if (w < .002) {
        o.y = -1e4;
        return o;
    }
    o.y /= w;
    o.flow /= w;
    return o;
}

/// Offenes Meer bis an den Strand: Im Flachen schiebt jeder Kamm das Wasser vor sich her. y: Spiegel ohne seine Wellen
Pond coast(Live* l, float2 p, float y) {
    Ocean* o = l->ocean;
    Pond r = {};
    float h = ocean_at(o, l->level, p), deep = ocean_depth(o, l->level, p);
    r.y = y + h;
    r.depth = deep + r.y - l->level;
    r.wet = 1;
    if (r.depth <= 0) {
        r.y = -1e4;
        r.depth = 0;
        r.wet = 0;
        return r;
    }
    float push = h * sqrt(9.81 / max(r.depth, .4)) * smoothstep(3 * o->height, .8 * o->height, deep);
    r.flow = o->wind * clamp(push, -2.5, 2.5);
    // Zu steil für die Tiefe: Der Kamm bricht
    r.churn = smoothstep(1.7, .6, deep / max(o->height, .05)) * smoothstep(.08, .30, h / max(o->height, .05))
        * smoothstep(.1, .5, o->height);
    return r;
}

/// a: Spiegel, b: Strömung
[shader("compute")] [numthreads(8, 8, 1)]
void swash_level(uint3 id: SV_DispatchThreadID) {
    Tide* t = pc.t;
    Live* l = t->list + t->main;
    float2 p = t->corner + (float2(id.xy) + .5) * t->size / float(t->n);
    Pond o = {};
    o.y = -1e4;
    float s = share(l, p);
    if (in_cells(l, p)) {
        o = smooth_pond(l, p);
    } else if (all(p > l->lo) && all(p < l->hi)) {
        o.y = l->level + swell_at(l, p);
        o.depth = 9;
        o.wet = 1;
        if (l->ocean != nullptr) o = coast(l, p, o.y);
    }
    RW[pc.a][id.xy] = float4(o.y, o.depth, 0, 0);
    RW[pc.b][id.xy] = float4(o.flow, o.churn, s);
}

/// Schaum treibt mit. a: Spiegel, b: Strömung, c: Schaum alt, d: neu
[shader("compute")] [numthreads(8, 8, 1)]
void swash_foam(uint3 id: SV_DispatchThreadID) {
    Tide* t = pc.t;
    int2 p = int2(id.xy);
    float n = float(t->n), m = t->size / n, dt = pc.dt;
    float2 at = t->corner + (float2(p) + .5) * m;
    float2 lv = T2[pc.a].Load(int3(p, 0)).xy;
    float4 st = T2[pc.b].Load(int3(p, 0));
    float2 o = float2(p) + round(pc.shift);
    float2 q = o - st.xy * dt / m;
    bool known = pc.fresh == 0 && all(o > 1) && all(o < n - 2);
    float4 old = known ? T2[pc.c].Load(int3(int2(o), 0)) : float4(0, 0, -99, 0);
    bool wet = lv.y > .004;
    // Was gerade erst ins Bild kommt, sieht aus, als wäre dort schon länger Brandung
    float fleck = smoothstep(.25, .75, fbm3(float3(at * .35, 3), 3)) * saturate(smoothstep(2.2, .3, lv.y) * .75 + st.z);
    float2 guess = float2(st.z * .6, fleck) * saturate(length(st.xy) * 1.5) * float(wet);
    float2 foam = known ? T2[pc.c].SampleLevel(S_LINEAR, (q + .5) / n, 0).xy : guess;

    float src = st.z * 9;
    if (wet) {
        // Wasser, das gegen Stein prallt
        for (int k = 0; k < 4; k++) {
            int2 e = int2(k < 2 ? 1 - 2 * k : 0, k < 2 ? 0 : 5 - 2 * k);
            float4 g = T2[pc.a].Load(int3(clamp(p + e * 2, 0, int(n) - 1), 0));
            if (g.y <= 0 || g.x < -9000) src += saturate(dot(st.xy, float2(e)) * .8 - .5) * 5;
        }
        // Was schon über den Strand leckt, trägt Schaum am Saum
        src += smoothstep(.10, .02, lv.y) * smoothstep(.35, 1.2, length(st.xy)) * 1.6;
        for (uint k = 0; k < pc.drops_n; k++) {
            float2 r = (at - pc.drops[k].xy) / (pc.drops[k].z * 1.3);
            src += exp(-dot(r, r)) * saturate(abs(pc.drops[k].w) * 22 - .25) * 8;
        }
        // Unter Wasserfällen
        for (uint k = 0; k < pc.f->falls_n; k++) {
            Fall a = pc.f->falls[k];
            float2 r = at - a.base.xz - a.dir * .5;
            float2 e = float2(dot(r, float2(-a.dir.y, a.dir.x)) / (a.width * .55 + .4), dot(r, a.dir) / 1.3);
            src += exp(-dot(e, e) * 1.2) * 9;
        }
        // Kämme auf offener See, siehe swell_slope
        if (st.w > .5) {
            Live* l = t->list + t->main;
            if (l->trains_n > 0) src += smoothstep(.52, .20, swell_slope(l, at, m).z) * 5;
        }
    }
    src *= .45 + 1.1 * vnoise(float3(at * 1.7, pc.f->time * .8));
    foam.x += src * dt;
    float gone = foam.x * (1 - exp(-dt / 1.1));
    foam.x = min(foam.x - gone, 1.4);
    foam.y = min(foam.y + gone * .85, 1.2) * exp(-dt / (6 + 5 * saturate(foam.y)));
    if (!wet) foam *= exp(-dt * 2.5);

    float top = old.z, damp = old.w * exp(-dt / 38);
    if (lv.y > .001) {
        float y = lv.x - t->base;
        top = max(y, lerp(y, top, smoothstep(.15, .6, damp)));
        damp = 1;
    }
    float4 r = float4(foam, top, damp);
    RW[pc.d][p] = select(isfinite(r), r, float4(0, 0, -99, 0));
}

/// Alle Wasserstände dieser Szene, wie sie jetzt sind. a: Karte aus der Szene, b: neu, c: Spiegel im Fenster
[shader("compute")] [numthreads(8, 8, 1)]
void swash_map(uint3 id: SV_DispatchThreadID) {
    Tide* t = pc.t;
    float2 p = pc.corner + (float2(id.xy) + .5) * pc.step;
    float y = T2[pc.a].Load(int3(id.xy, 0)).x;
    for (uint k = 0; k < pc.n; k++) {
        Live* l = t->list + k;
        // Der Stand aus der Szene verrät, wem die Stelle gehört
        if (any(p < l->lo - 3) || any(p > l->hi + 3) || y < -9000 || abs(y - l->rest) > .002) continue;
        if (k == t->main && covers(t, p)) {
            float2 s = T2[pc.c].Load(int3(int2(in_window(t, p) * float(t->n)), 0)).xy;
            y = s.y > 0 ? s.x : -1e4;
        } else if (in_cells(l, p)) {
            Pond o = pond_at(l, p);
            y = o.wet > .001 ? o.y : -1e4;
        } else {
            y = l->level;
        }
        break;
    }
    RW[pc.b][id.xy] = y;
}
