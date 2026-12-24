// Fläche, auf der Haare aus `groom` wachsen. Nahe ist sie der dunkle Grund zwischen ihnen. In der Ferne, wo keine mehr
// gezeichnet werden, ist sie selbst das Fell: gleiche Farbe, gleiches Licht, Strähnen als Muster.
#pragma once
#include "face.slang"
#include "groom_spots.slang"
#include "material_pixel.slang"
#include "math.slang"
#include "noise.slang"

/// Zwischen so vielen Bildpunkten Länge kommen die Haare. Gegenstück: `SHOWS` in frame/hair/plan.rs
float groom_shows(Frame* f, float long_px) { return smoothstep(2, 6, long_px) * f->hair; }

/// Die Kugeln stehen in der Zeile, die sonst Glas beschreibt: Was Haare hat, ist keines
float grows_at(Glass g, float3 p) {
    float4 spots[4];
    spots[0] = float4(g.haze_color, g.haze);
    spots[1] = float4(g.ior, g.rough, g.dispersion, g.thick);
    spots[2] = float4(g.dirt, g.scratches, g.flaws, g.flaw_size);
    spots[3] = float4(g.wavy, g.scale, g.opacity, g.rim);
    return spots_at(spots, float4(g.rim_power, g.soft, g.edge, g.distort), p);
}
/// Ist der Bildpunkt Fell? way: dann die Richtung der Haare. Die Zeile von Lack trägt hier Werte aus `groom`, siehe
/// crates/skald-render/src/res/groom
bool groom_of(inout Work w, VOut v, inout float3 way) {
    if ((w.m.flags & M_GROOM) == 0) return false;
    Paint g = w.m.paint;
    uint mask = uint(g.flake_size + .5);
    float4 pick = select(mask == uint4(1, 2, 3, 4), float4(1), float4(0));
    float grows = mask == 0 ? 1 : saturate(dot(v.color, pick));
    grows *= grows_at(w.m.glass, v.local);
    // Wie groß die Figur ist, verrät der Zuwachs je Bildpunkt in der Welt und im Modell
    float size = length(v.dwx) / max(length(v.dlx), 1e-9);
    float focal = length(float3(w.f->vp_clean[1].xyz)) * w.f->res.y * .5;
    float there = groom_shows(w.f, g.metal * grows * size * focal / max(w.dist, .01));
    // Zwischen Haaren kommt wenig Licht an
    if ((w.m.flags & M_BODY) != 0) {
        w.s.ao *= lerp(1, .75, there * grows);
        return false;
    }
    if (grows < .02 + .3 * DITHER) return false;
    float3 n0 = normalize(v.rest), t0 = normalize(v.rest_t - n0 * dot(n0, v.rest_t) + 1e-6), b0 = cross(n0, t0);
    float3 comb = normalize(g.flip), lay = comb - n0 * dot(comb, n0);
    lay = dot(lay, lay) > .0025 ? normalize(lay) : t0;
    // Strähnen quer zum Strich, so fein, wie man sie noch sieht
    float3 across = cross(n0, lay);
    float2 q = float2(dot(v.local, across), dot(v.local, lay));
    float foot = foot_of(v.dlx, v.dly);
    float streak = vnoise_seen(float3(q.x * 420, q.y * 28, 3.1), foot * 420) * .6
        + vnoise_seen(float3(q.x * 90, q.y * 14, 9.7), foot * 90) * .4;
    float3 mean = float3(g.rough, g.coat_rough, g.flakes);
    w.s.base *= mean * lerp(lerp(.7, 1.3, streak), .55, there);
    w.s.ao *= lerp(lerp(.75, 1, streak), .4, there);
    way = w.t * dot(lay, t0) + cross(w.n, w.t) * dot(lay, b0) + w.n * .3 + across * (streak - .5) * .3;
    w.special = K_FUR * 4;
    w.geo = w.n;
    w.s.metal = 0;
    w.sparkle = 0;
    return true;
}
