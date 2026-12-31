#pragma once
#include "ambient.slang"
#include "brdf.slang"
#include "cloud_shade.slang"
#include "common.slang"
#include "ground_maps.slang"
#include "lamp_light.slang"
#include "math.slang"
#include "noise.slang"
#include "rays.slang"
#include "roof.slang"
#include "rt_face.slang"
#include "sky.slang"
#include "trace.slang"
#include "view.slang"
#include "wind_way.slang"

struct Push {
    Frame* f;
    Reservoir* now;
    Reservoir* last;
    uint2* visible;
    uint depth, normal, material, albedo, vis, prev_hdr, prev_depth, out_diff, out_spec, out_sun, quality;
    uint plain;
    uint motion, hist_sun, clusters, prev_normal;
};
[[vk::push_constant]] Push pc;

struct Lit {
    float3 p, v, n, ng;
    float3 rest;
    float3 nd;
    float3 o;
    float sunk;
    float lift;
    float dist;
    float4 mt;
    float a;
};
float3 rest_of(uint2 px, float3 p) {
    return p - blown_from(T2[pc.motion].Load(int3(px, 0)).zw);
}
bool lit_at(Frame* f, uint2 px, out Lit s) {
    s = {};
    float z = T2[pc.depth].Load(int3(px, 0)).x;
    if (z <= 0) return false;
    float2 uv = (float2(px) + .5) * f->res_inv;
    s.p = world_of(f, uv, z);
    s.v = normalize(f->cam - s.p);
    s.dist = length(f->cam - s.p);
    float4 nn = T2[pc.normal].Load(int3(px, 0));
    s.n = oct_dec(nn.xy * 2 - 1);
    s.ng = oct_dec(nn.zw * 2 - 1);
    s.mt = T2[pc.material].Load(int3(px, 0));
    s.nd = s.n;
    if (is_kind(s.mt.w, K_EYE)) {
        s.nd = s.ng;
        s.ng = s.n;
    }
    s.a = max(s.mt.x * s.mt.x, .002);
    float sunk = trail(f, s.p.xz).x;
    bool ground = s.ng.y > .3;
    if (f->lifts != 0 || sunk > 0 && !ground) {
        uint n = TU[pc.vis].Load(int3(px, 0));
        if (n > 0) s.lift = f->instances[thing_at(pc.visible, n)].lift;
        if (n > 0 && !ground) ground = (f->instances[thing_at(pc.visible, n)].flags & I_TERRAIN) != 0;
    }
    s.rest = rest_of(px, s.p);
    s.o = s.rest + s.ng * max(lift_at(f, s.dist) + (is_kind(s.mt.w, K_FUR) ? .0065 : 0), s.lift);
    s.sunk = ground ? sunk : 0;
    s.o.y += s.sunk * 1.05;
    return true;
}
float sun_ray(Frame* f, Lit s, uint2 px) {
    if (dot(s.n, f->sun_dir) <= 0 && (s.mt.z <= 0 || is_paint(s.mt.w) || is_fabric(s.mt.w)))
        return 0;
    float through = cloud_shade(f, s.p);
    if (!sunny(f, through)) return 0;
    float2 u = blue2(f, px, 0);
    float3 t, b;
    basis(f->sun_dir, t, b);
    float r = sqrt(u.x) * f->sun_radius, k = 2 * PI * u.y;
    float3 so = s.o;
    bool pane = is_kind(s.mt.w, K_PANE);
    if (dot(s.ng, f->sun_dir) < 0 && (pane || abs(s.mt.w - LEAF) < .02))
        so = s.rest - s.ng * (pane ? PANE : lift_at(f, s.dist) + .0015);
    float far = (f->air->on & AIR_SKY) != 0 ? 7000 : 300;
    float3 d = normalize(f->sun_dir + t * r * cos(k) + b * r * sin(k));
    if (pit_wall(f, s.p.xz, s.sunk, d) || shadowed(f, so, d, .0005, far, 1)) return 0;
    if (!pane && !is_kind(s.mt.w, K_FUR) && touched(f, pc.depth, s.p, s.ng, d, far, u.x)) return 0;
    return through;
}
float pane_side(inout Lit s, inout uint r) {
    if (!is_kind(s.mt.w, K_PANE)) return 1;
    if (rnd(r) < .5) return 2;
    s.p -= s.ng * PANE;
    s.rest -= s.ng * PANE;
    s.o = s.rest;
    s.n = -s.n;
    s.nd = -s.nd;
    s.ng = -s.ng;
    return 2 * s.mt.z;
}
float3 plain_ambient(Frame* f, Lit s, inout uint r) {
    float k = pane_side(s, r);
    return ambient_at(f, s.p, s.n) * k;
}
bool mirrors(Frame* f, Lit s) {
    if (is_pool(s.mt.w)) return true;
    if (s.mt.x >= f->reach.z) return false;
    if (is_stay(s.mt.w)) return true;
    return f->air->wet <= .01 || s.mt.x < f->reach.z * (1 - .45 * f->air->wet) || open_sky(f, s.p + s.n * .05) < .5;
}
void lamp_ray(Frame* f, Lit s, uint2 px, bool traced, inout uint r, inout float3 diff, inout float3 spec) {
    if (f->lamps->count == 0) return;
    Sheets q = { pc.depth, pc.normal, pc.material, pc.albedo, pc.vis, pc.visible, pc.now, pc.last, pc.plain != 0 };
    LampSurf c = face_of(s.p, s.n, s.v, T2[pc.albedo].Load(int3(px, 0)).rgb, s.mt);
    c.nd = s.nd;
    c.seen = far_side_of(s.mt.w, s.n, s.ng);
    c.channels = channels_at(f, pc.vis, pc.visible, int2(px));
    bool mirror = traced && f->lamps->hidden_n > 0 && !c.eye && mirrors(f, s);
    lamp_light(f, q, int2(px), c, s.ng, s.rest, s.o, blue2(f, px, 1), r, mirror, diff, spec);
    spec = limit(spec, f, 60);
}
float3 seen(Frame* f, float3 o, float3 d, float reach, float cone, float own, inout uint r, out float t,
    out bool sky, bool mirror = false, bool sharp = false) {
    Hit h;
    float3 c = trace_lit(f, o, d, max(reach, indoor_at(f, o) * 300), cone, own, sharp, r, h, mirror);
    sky = h.sky;
    if (SEEN) c = cleared(f, h.pos, c);
    if (h.sky) c = sky_map(f, d, 1);
    t = h.t;
    if (!STEADY && f->bounces >= 2 && FRESH) {
        float3 e = cosine_dir(h.n, float2(rnd(r), rnd(r)));
        Hit g = trace(f, h.pos + h.n * (.004 + h.t * .001), e, reach * .5, .2);
        c = max(c + (shade(f, g, e, r, 0) - guess(f, h)) * lerp(h.albedo, h.albedo * .6, h.metal), 0);
    }
    return behind_glass(f, o, d, t, clamp((cone - .003) * 33, 1, 5), c);
}
float3 glossy_dir(Lit s, float a, float2 u) {
    float3 t, b;
    basis(s.n, t, b);
    float3 vt = float3(dot(s.v, t), dot(s.v, b), max(dot(s.v, s.n), .02));
    float3 dt = reflect(-vt, sample_vndf(vt, a, u));
    return normalize(t * dt.x + b * dt.y + s.n * dt.z);
}
float4 indirect_ray(Frame* f, Lit s, float2 u, float reach, inout uint r) {
    float k = pane_side(s, r);
    float3 d = cosine_dir(s.nd, u);
    bool sky, paint = is_paint(s.mt.w) && rnd(r) < s.mt.y;
    if (paint) d = glossy_dir(s, max(s.mt.z * s.mt.z, .02), u);
    if (dot(d, s.ng) < 0) d = reflect(d, s.ng);
    reach *= clamp(s.dist / 150, 1, 8);
    float t;
    float3 c = seen(f, s.o, d, reach, .08, 0, r, t, sky, paint);
    if (paint) c = in_fog(f, s.o, d, t, sky, c, r);
    return float4(limit(c, f, 12) * k, t);
}
float3 mirror_ray(Frame* f, Lit s, uint2 px, uint nr, float reach, inout uint r) {
#ifdef FAR_MIRROR
    float3 d = reflect(-s.v, s.n);
#define CONE 1 / f->lod_px + 2 * sq(s.mt.x)
#else
    float2 u = blue2(f, px + nr * 29, 3);
    float3 d = glossy_dir(s, s.a, u);
#define CONE .003 + s.mt.x * .15
#endif
    if (dot(d, s.ng) < 0) d = reflect(d, s.ng);
    bool sky;
    float way, own = 1 - smoothstep(.015, .10, s.a);
    float3 e, c = seen(f, s.o, d, reach, CONE, own, r, way, sky, true, s.mt.x < .25);
    Light l;
    if (f->lamps->shown_n > 0 && lamp_seen(f, s.o, d, way, e, l)) {
        c = e * (1 - gloss_share(l, s.a, true));
        sky = false;
    }
    c = in_fog(f, s.o, d, way, sky, limit(c, f, 40), r);
    if (f->lamps->hidden_n == 0 || is_kind(s.mt.w, K_EYE)) return c;
    return c + limit(hidden_lamps(f, s.o, d, way, s.a, channels_at(f, pc.vis, pc.visible, int2(px))), f, 60);
}
float3 plain_mirror(Frame* f, Lit s, float3 diff) {
    float3 q = reflect(-s.v, s.n);
    return lerp(sky_map(f, q, 5) * smoothstep(-.4, .5, q.y) * (1 - indoor_at(f, s.p)), diff, .55);
}
void write_light(uint2 px, float4 diff, float3 spec, float sun) {
    RW[pc.out_diff][px] = float4(min(select(isfinite(diff.rgb), diff.rgb, float3(0)), F16_MOST), diff.a);
    RW[pc.out_spec][px] = float4(min(select(isfinite(spec), spec, float3(0)), F16_MOST), 0);
    RW[pc.out_sun][px] = sun;
}
bool write_flesh(Frame* f, Lit s, uint2 px, inout uint r) {
    bool hair = is_kind(s.mt.w, K_HAIR);
    if (!hair && !is_kind(s.mt.w, K_SKIN)) return false;
    FaceRays q = face_rays(f, px, s.p, hair ? s.n : s.ng, s.mt, hair, s.lift, pc.quality > 0, r);
    write_light(px, float4(q.diff, q.hit), q.lit, q.sun);
    return true;
}
