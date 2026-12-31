#pragma once
#include "brdf.slang"
#include "lamp_shape.slang"
#include "leaf_light.slang"

struct LampSurf {
    float3 p, n, v;
    float3 nd;
    float a;
    float matt, blank;
    bool eye, paint, mirrors;
    float thin;
    bool card;
    float3 seen;
    float metal, base;
    uint channels;
};
float gloss_share(Light l, float a, bool mirrors) {
    bool traced = l.kind > L_SPOT && l.shine > 0 && (mirrors || (l.flags & LF_HIDDEN) == 0);
    return traced ? smoothstep(.015, .10, a) : 1;
}

void lamp_on(LampSurf s, Light l, Ray2Lamp r, out float3 diff, out float3 spec) {
    diff = 0;
    spec = 0;
    float k = facing(l, s.p, s.n, r.dir);
    k += s.thin * (.45 * from_behind(s.n, s.seen, r.dir) + .04 - .2 * k);
    if (k <= 0) return;
    float3 e = r.e * k;
    float nl = saturate(dot(s.n, r.dir));
    diff = e / PI;
    if (s.eye) diff *= saturate(dot(s.nd, r.dir)) / max(nl, .2);
    if (nl <= 0) return;
    float3 h = normalize(s.v + r.dir);
    float nv = max(dot(s.n, s.v), .02);
    if (s.paint) {
        float ab = saturate(s.base + (l.kind <= L_SPOT ? l.radius / (2.5 * r.dist) : 0));
        diff *= lerp(1, PI * d_ggx(saturate(dot(s.n, h)), ab) * v_smith(nv, nl, ab), s.metal);
    }
    float aw = l.kind <= L_SPOT ? saturate(s.a + l.radius / (2.5 * r.dist)) : max(s.a, .01);
    float share = s.eye ? 1 : sq(s.a / aw) * gloss_share(l, s.a, s.mirrors);
    spec = e * d_ggx(saturate(dot(s.n, h)), aw) * v_smith(nv, nl, aw) * share;
}
LampSurf face_of(float3 p, float3 n, float3 v, float3 alb, float4 m) {
    LampSurf s;
    s.p = p;
    s.n = n;
    s.v = v;
    s.a = max(m.x * m.x, .002);
    s.matt = max(lum(alb) * (1 - m.y), .08);
    s.blank = lum(env_brdf(lerp(float3(.04), alb, m.y), m.x, max(dot(n, v), .02)));
    s.thin = abs(m.w - LEAF) < .02 ? leaf_thin(m.z) : 0;
    s.card = s.thin > 0 || is_kept(m.w);
    s.seen = n;
    s.eye = is_kind(m.w, K_EYE);
    s.paint = is_paint(m.w);
    s.metal = m.y;
    s.base = max(m.z * m.z, .02);
    if (s.paint) {
        s.matt = max(lum(alb), .08);
        s.blank = lum(env_brdf(float3(coat_of(m.w).f0), m.x, max(dot(n, v), .02)));
    }
    s.nd = n;
    s.mirrors = false;
    s.channels = 255;
    return s;
}
