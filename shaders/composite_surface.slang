#pragma once
#include "brdf.slang"
#include "composite_face.slang"
#include "composite_types.slang"
#include "fur_light.slang"
#include "math.slang"
#include "noise.slang"
#include "pane_kind.slang"

struct Pixel {
    float3 p, n, v;
    float3 albedo;
    float ao;
    float rough, metal, sss;
    float special;
    float3 diff, spec;
    float3 sun;
};
Pixel pixel_at(int2 px, float3 p, float3 d) {
    Pixel s;
    float4 al = T2[pc.albedo].Load(int3(px, 0));
    float4 m = T2[pc.material].Load(int3(px, 0));
    s.p = p;
    s.v = -d;
    s.n = oct_dec(T2[pc.normal].Load(int3(px, 0)).xy * 2 - 1);
    s.albedo = al.rgb;
    s.ao = al.a;
    s.rough = m.x;
    s.metal = m.y;
    s.sss = m.z;
    s.special = m.w;
    s.diff = T2[pc.diff].Load(int3(px, 0)).rgb;
    s.spec = T2[pc.spec].Load(int3(px, 0)).rgb;
    s.sun = T2[pc.sun].Load(int3(px, 0)).x;
    if (pc.f->glass_tint != NONE) {
        float3 t = T2[pc.f->glass_tint].Load(int3(px, 0)).rgb;
        s.sun *= t * t;
    }
    return s;
}

float3 leaf(Frame* f, Pixel s, float3 alb, float nl) {
    float3 through = s.albedo * float3(1.55, 1.30, .42) + s.albedo.g * float3(.03, .03, 0);
    float behind = saturate(-nl) * .62 + .08;
    float against = 1 + .8 * pow(saturate(dot(-s.v, f->sun_dir)), 6);
    return (alb * .8 * saturate(nl) + through * behind * against) * f->sun_color * s.sun * (.35 + .65 * s.ao) / PI;
}
float3 snow(Frame* f, Pixel s, float3 alb, float nl, float3 sun) {
    float w = s.sss * .45;
    float3 wr = saturate((nl + w * float3(.75, .95, 1.2)) / sq(1 + w));
    float3 c = alb * (sun * wr / PI);
    c += alb * f->sun_color * s.sun * pow(saturate(dot(-s.v, f->sun_dir)), 5) * s.sss * float3(.30, .36, .42) * .35;
    return c;
}
float3 crystals(Frame* f, Pixel s, float3 di, float3 sun) {
    float3 q = floor(s.p * 520);
    float r1 = hash31(q), r2 = hash31(q + 7.7);
    float3 cn = normalize(s.n + (float3(r1, hash31(q + 3.1), r2) - .5) * 1.5);
    float3 ls = f->lamps->count > 0 ? normalize(f->lights[f->lamps->first].pos - s.p) : f->sun_dir;
    float g = pow(saturate(dot(cn, normalize(s.v + f->sun_dir))), 420);
    float gl = pow(saturate(dot(cn, normalize(s.v + ls))), 420);
    return (s.special - .5) * 2 * (sun * g * 9 + di * gl * 60);
}

float3 fur(Frame* f, Pixel s, float3 t) {
    float deep = lerp(s.ao, 1, .25), nv = max(dot(s.n, s.v), .02);
    float3 sun = f->sun_color * s.sun * deep;
    float3 c = sun * hair_scatter(t, s.n, s.v, f->sun_dir, s.albedo, lum(s.sun) * s.ao);
    c += sun * saturate(dot(s.n, f->sun_dir) * 1.6 + .5) * hair_shine(t, s.v, f->sun_dir, s.albedo, s.rough, .6 * s.ao);
    c += s.albedo * s.diff * lerp(s.ao, 1, .3 * s.albedo.g);
    float3 q = normalize(s.v - t * dot(s.v, t));
    c += s.spec * env_brdf(float3(.0465), max(s.rough, .45), max(dot(q, s.v), .02)) * s.ao * .6;
    return c + s.diff * lerp(s.albedo, float3(1), .15) * pow(saturate(1 - nv), 3) * .35 * s.ao;
}

float3 flesh(Frame* f, Pixel s, int2 px) {
    Flesh q;
    q.p = s.p;
    q.n = s.n;
    q.g = oct_dec(T2[pc.normal].Load(int3(px, 0)).zw * 2 - 1);
    q.v = s.v;
    q.albedo = s.albedo;
    q.ao = s.ao;
    q.rough = s.rough;
    q.y = s.metal;
    q.sun = lum(s.sun);
    q.diff = s.diff;
    q.spec = s.spec;
    return is_kind(s.special, K_SKIN) ? skin_surface(f, q, px)
        : is_kind(s.special, K_HAIR)  ? hair_surface(f, q)
                                      : eye_surface(f, q);
}

float3 surface(Frame* f, Pixel s) {
    float nv = max(dot(s.n, s.v), .02), nl = dot(s.n, f->sun_dir);
    float a = max(s.rough * s.rough, .002);
    float3 f0 = lerp(float3(.04), s.albedo, s.metal);
    float3 alb = s.albedo * (1 - s.metal);
    float3 di = s.diff;
    bool foliage = abs(s.special - LEAF) < .02;
    float3 sun = f->sun_color * s.sun * saturate(abs(nl) * 1.35 + 2.1 * s.ao * s.ao - 1);
    float3 c;
    if (foliage) {
        c = leaf(f, s, alb, nl);
    } else if (s.sss > 0 && !is_kind(s.special, K_PANE)) {
        c = snow(f, s, alb, nl, sun);
        di *= lerp(float3(1), float3(.94, 1.0, 1.08), s.sss);
    } else
        c = alb * sun * (nl > 0 ? nl : is_kind(s.special, K_PANE) ? -nl * s.sss : 0) / PI;
    c += alb * di * lerp(float3(s.ao), float3(1), s.albedo * .45 * (1 - s.ao));
    bool cloth = s.special > .1 && s.special < .3;
    float rim = pow(saturate(1 - nv), 3.5);
    if (cloth)
        c += (di * lerp(s.ao, 1, .3) + sun * saturate(nl + .3) / PI) * lerp(s.albedo, float3(1), .15) * rim * .5;
    float so = saturate(pow(nv + s.ao, exp2(-16 * s.rough - 1)) - 1 + s.ao);
    float gloss = cloth ? lerp(1, .2, smoothstep(.50, .85, s.rough)) : 1;
    c += s.spec * env_brdf(f0, s.rough, nv) * so * gloss;
    if (nl > 0) {
        float3 h = normalize(s.v + f->sun_dir);
        float as = max(a, .012);
        c += sun * (foliage ? .3 : gloss) * nl * d_ggx(saturate(dot(s.n, h)), as) * v_smith(nv, nl, as)
            * f_schlick(f0, dot(s.v, h));
    }
    if (s.special > .5) c += crystals(f, s, di, sun);
    return c;
}
