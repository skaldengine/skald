#pragma once
#include "noise.slang"
#include "water_spot.slang"

static const float2 FINE_WAY = -float2(.9292, .3697);

Wave ocean_fine(Ocean* o, float2 p, float px, float amount) {
    float2 r = float2(dot(FINE_WAY, o->wind), FINE_WAY.x * o->wind.y - FINE_WAY.y * o->wind.x);
    float2 q = float2(p.x * r.x + p.y * r.y, p.y * r.x - p.x * r.y);
    Wave w = waves_fine(q, px, amount);
    if (pc.f->water > 1) {
        float2 z = float2(q.x * .94 - q.y * .34, q.x * .34 + q.y * .94) * 1.37 + 9;
        Wave v = waves_fine(z, px * 1.37, amount);
        w.slope = (w.slope + float2(v.slope.x * .94 + v.slope.y * .34, v.slope.y * .94 - v.slope.x * .34)) * .707;
        w.lap = (w.lap + v.lap) * .707;
        w.fold = min(w.fold, v.fold);
    }
    w.slope = float2(w.slope.x * r.x - w.slope.y * r.y, w.slope.x * r.y + w.slope.y * r.x);
    return w;
}

struct OpenSea {
    float2 slope;
    float rough;
    float lift;
    float2 wash;
    float far;
};
OpenSea open_sea(Live* l, Spot s, float rain) {
    Ocean* o = l->ocean;
    OpenSea r;
    float px = s.pxm * clamp(.12 / max(abs(s.d.y), .04), 1, 3);
    float deep = ocean_depth(o, l->level, s.rest), k = ocean_calm(deep, o->height), y;
    float gust = .75 + .5 * vnoise(float3(s.p.xz * .012 - o->wind * pc.f->time * .06, pc.f->time * .03));
    r.slope = ocean_slope(o, s.rest, px, k, y);
    float lost = saturate(log(max(px * 4, .03) / .03) / log(max(o->peak, .1) / .03));
    r.rough = o->rough * lost * gust * lerp(.4, 1, k) + rain * .012;

    float high = y / max(o->height * .25, .01);
    r.lift = saturate(high * .5) * k * sqrt(saturate(o->height * .6));
    float gate = lerp(.25, 1.3, smoothstep(-.8, 1.5, high)) * k * gust;
    float4 foam = ocean_map(o->foam, o->edge.y, s.rest, px);
    r.wash = foam.xy * gate;
    r.far = foam.z * gate;
    if (!s.fine && deep > 0) {
        float surf = smoothstep(1.7, .6, deep / max(o->height, .05)) * smoothstep(.1, 1.2, high)
            * smoothstep(.1, .5, o->height);
        r.wash += surf * float2(.5, .6);
        r.far = max(r.far, surf * .7);
    }
    if (o->wake != NONE) {
        float2 u = (s.p.xz - o->wake_at) / OCEAN_WAKE;
        if (all(u > 0) && all(u < 1)) {
            float4 w = T2[o->wake].SampleLevel(S_LINEAR, u, 0);
            r.wash += w.xy;
            r.far = saturate(r.far + w.x * .7 + w.y * .4);
            r.slope += w.zw * smoothstep(2.5, .6, s.pxm);
        }
    }
    return r;
}

float ocean_shine(float nv, float rough) {
    float s = sqrt(rough);
    return .02 + .98 * pow(1 - nv, 5 * exp(-2.69 * s)) / (1 + 22.7 * s * sqrt(s));
}
float ocean_glint(float rough) { return min(sqrt(.002 + rough), .45); }
float3 crest_light(Frame* f, float3 d, float3 n, float lift, float3 color, float3 sun) {
    float against = pow(saturate(dot(normalize(float3(d.x + 1e-4, 0, d.z)), f->sun_dir)), 3);
    float across = saturate(.5 - .5 * dot(n, normalize(float3(f->sun_dir.x, .2, f->sun_dir.z))));
    return color * sun * against * sq(across) * sq(lift) * 1.4;
}
