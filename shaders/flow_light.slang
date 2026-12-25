// Licht im Rauch eines Strömungsgitters: Wie viel Sonne, Himmel, Lampen und eigenes Feuer kommt in jedem Würfel aus
// zwei mal zwei mal zwei Zellen an? Strahlen fragen die Welt nach Schatten, kurze Wege durch das Gitter den Rauch.
#include "ambient.slang"
#include "cloud_shade.slang"
#include "composite_fire.slang"
#include "flow_types.slang"
#include "lights.slang"
#include "math.slang"
#include "noise.slang"
#include "rays.slang"

/// Lichtweg je Meter bei vollem Ruß
float thick(FlowGrid g) { return g.density * 3 * g.share; }
/// Hitze und Rauch, p in Zellen
float2 inside(FlowGrid g, float3 p) {
    float3 n = float3(g.n);
    if (any(p < 0) || any(p > n)) return 0;
    return T3[pc.c].SampleLevel(S_LINEAR, p / n, 0).xy;
}
/// Anteil Licht, der aus Richtung d bis p kommt. far: so weit ist es bis zur Lampe, in Zellen
float gets_in(FlowGrid g, float3 p, float3 d, float far, int steps, float j) {
    float sum = 0, st = min(far, g.n.x * .7) / steps;
    for (int i = 0; i < steps; i++) sum += inside(g, p + d * ((i + j) * st)).y;
    return exp(-sum * st * g.cell * thick(g));
}
/// Alle Lampen ringsum, die eine, die das Los trifft, mit Schatten. Wie lamps_in in composite_fog.slang
float3 lamps_on(FlowGrid g, float3 at, float3 p, inout uint s) {
    Frame* f = pc.f;
    Draw lots = Draw(cell_at(f, at), 8, rnd(s));
    float3 won = 0;
    float sum = 0, w;
    Ray2Lamp way = {};
    bool bare = false;
    uint id;
    while (lots.next(f->lamps, id, w)) {
        Light l = f->lights[id];
        if ((l.flags & LF_KEYED) != 0) continue;
        Ray2Lamp r = to_lamp(l, at, float2(rnd(s), rnd(s)));
        // Ein Würfel ist kein Punkt: Eine Lampe in seiner Nähe trifft nur einen Teil von ihm
        float d2 = sq(r.dist);
        float3 c = r.e * w * d2 / (d2 + sq(g.cell * 2) + .02);
        float b = lum(c);
        if (b <= 0) continue;
        sum += b;
        if (rnd(s) * sum < b) {
            won = c / b;
            way = r;
            bare = (l.flags & LF_BARE) != 0;
        }
    }
    if (sum <= 0) return 0;
    if (!bare && way.free > .1 && shadowed(f, at, way.dir, .03, way.free, 1)) return 0;
    return won * sum * gets_in(g, p, way.dir, way.dist / g.cell, 5, rnd(s));
}
/// c: Hitze und Rauch, a: Licht von vorhin, b: Licht neu. In w steht die Sonne
[shader("compute")] [numthreads(4, 4, 4)]
void flow_light(uint3 id: SV_DispatchThreadID) {
    FlowGrid g = *pc.g;
    Frame* f = pc.f;
    uint3 size = g.n / 2;
    if (any(id >= size)) return;
    uint s = seed_of(id.xy + id.z * 131, f->number, 23);
    float3 q = (float3(id) + .5) / float3(size), p = q * float3(g.n);
    p += (float3(rnd(s), rnd(s), rnd(s)) - .5) * 1.4;
    float3 at = g.lo + p * g.cell;
    float sun = 0;
    if (f->sun_dir.y > -.05 && lum(f->sun_color) > 0) {
        sun = gets_in(g, p, f->sun_dir, 1e3, 8, rnd(s)) * cloud_shade(f, at);
        if (sun > .01 && shadowed(f, at, f->sun_dir, .04, 200, 1)) sun = 0;
    }
    static const float3 D[6] = { float3(.8, .5, .3), float3(-.8, .5, -.3), float3(.3, .4, -.9), float3(-.3, .4, .9),
        float3(.4, -.9, .1), float3(-.2, .95, -.2) };
    float sky = 0, glow = 0;
    for (int i = 0; i < 6; i++) {
        if (i != 4) sky += gets_in(g, p, D[i], 1e3, 3, .5) * .2;
        for (int k = 1; k <= 3; k++) {
            float hot = inside(g, p + D[i] * (k * k * .035 * g.n.x)).x;
            glow += max(hot - .12, 0) / (1 + k * 1.5);
        }
    }
    glow = saturate(glow / 4);
    float3 c = ambient_mean(f, at) * sky * .9 + lamps_on(g, at, p, s) * .2;
    c += fire_color(.75, g.tint) * (.10 * g.heat * g.share * glow * .62 / max(f->exposure, .01));
    float4 now = float4(min(c, F16_MOST), sun);
    if (g.fresh != 1) {
        float3 old = (g.lo + q * float3(g.n) * g.cell - g.was) / g.was_cell / float3(g.n);
        if (all(old > 0) && all(old < 1)) now = lerp(T3[pc.a].SampleLevel(S_LINEAR, old, 0), now, .3);
    }
    RW3[pc.b][id] = all(isfinite(now)) ? now : float4(0);
}
