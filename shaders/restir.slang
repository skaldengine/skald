#pragma once
#include "brdf.slang"
#include "lights.slang"

struct Reservoir {
    uint light;
    uint u;
    float w;
    uint dark;
};
static const uint NO_LAMP = 0xffff;

float2 spot_of(uint u) { return float2(u & 0xffff, u >> 16) / 65535.0; }
uint pack_spot(float2 u) {
    uint2 v = uint2(saturate(u) * 65535);
    return v.x | v.y << 16;
}

struct LampSurf {
    float3 p, n, v;
    float3 nd;
    float a;
    float matt, blank;
    bool leaf, eye, paint;
    float metal, base;
    uint channels;
};
float gloss_share(Light l, float a) { return l.kind > L_SPOT && l.shine > 0 ? smoothstep(.015, .10, a) : 1; }

void lamp_on(LampSurf s, Light l, Ray2Lamp r, out float3 diff, out float3 spec) {
    diff = 0;
    spec = 0;
    float k = facing(l, s.p, s.n, r.dir);
    if (s.leaf) k = k * .8 + .45 * saturate(-dot(s.n, r.dir)) + .04;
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
    float share = s.eye ? 1 : sq(s.a / aw) * gloss_share(l, s.a);
    spec = e * d_ggx(saturate(dot(s.n, h)), aw) * v_smith(nv, nl, aw) * share;
}
float worth(LampSurf s, Light l, Ray2Lamp r) {
    float3 d, g;
    if ((l.flags & s.channels) == 0) return 0;
    lamp_on(s, l, r, d, g);
    return lum(d) * s.matt + min(lum(g) * s.blank, 1e4);
}
float worth(Frame* f, LampSurf s, uint light, uint u) {
    if (light == NO_LAMP) return 0;
    Light l = f->lights[light];
    return worth(s, l, to_lamp(l, s.p, spot_of(u)));
}
bool any_spot(Light l) { return l.kind <= L_SPOT; }

LampSurf face_of(float3 p, float3 n, float3 v, float3 alb, float4 m) {
    LampSurf s;
    s.p = p;
    s.n = n;
    s.v = v;
    s.a = max(m.x * m.x, .002);
    s.matt = max(lum(alb) * (1 - m.y), .08);
    s.blank = lum(env_brdf(lerp(float3(.04), alb, m.y), m.x, max(dot(n, v), .02)));
    s.leaf = abs(m.w - LEAF) < .02;
    s.eye = is_kind(m.w, K_EYE);
    s.paint = is_kind(m.w, K_PAINT);
    s.metal = m.y;
    s.base = max(m.z * m.z, .02);
    if (s.paint) {
        s.matt = max(lum(alb), .08);
        s.blank = lum(env_brdf(float3(.04), m.x, max(dot(n, v), .02)));
    }
    s.nd = n;
    s.channels = 255;
    return s;
}
