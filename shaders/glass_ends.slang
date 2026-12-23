// Wo ein Blick durch Glas endet: im fertigen Bild, an etwas Festem, im Himmel. Dazu der Glanz der vordersten Fläche.
#pragma once
#include "brdf.slang"
#include "glass_body.slang"
#include "view.slang"

/// Nebel zwischen Kamera und Glas, vom Einstieg gesetzt
static float4 HAZE;
/// Bild ohne Glas, vom Nebel davor befreit. blur: Radius in Bildpunkten
float3 behind(Frame* f, float2 uv, float blur) {
    float k = clamp(log2(max(blur, 1)), 0, pc.s->back_mips - 1);
    float2 e = .5 * f->res_inv * exp2(k);
    // In groben Stufen vier versetzte Proben, sonst sieht man ihre Kästchen
    uv = clamp(uv, e, 1 - e);
    if (k < .5) return max(T2[pc.s->back].SampleLevel(S_LINEAR, uv, k).rgb - HAZE.rgb, 0) / HAZE.a;
    float2 r = e * .8;
    float3 c = .25
        * (T2[pc.s->back].SampleLevel(S_LINEAR, uv + r, k).rgb + T2[pc.s->back].SampleLevel(S_LINEAR, uv - r, k).rgb
            + T2[pc.s->back].SampleLevel(S_LINEAR, uv + float2(r.x, -r.y), k).rgb
            + T2[pc.s->back].SampleLevel(S_LINEAR, uv - float2(r.x, -r.y), k).rgb);
    return max(c - HAZE.rgb, 0) / HAZE.a;
}
/// Farbe eines Undurchsichtigen am Ende des Wegs: am besten aus dem Bild, sonst nachgerechnet
float3 end_at(Frame* f, Next h, float3 o, float3 d, float cone, inout uint s) {
    float3 p = o + d * h.t;
    float4 q = mul(f->vp, float4(p, 1));
    if (q.w > f->near) {
        float2 uv = q.xy / q.w * .5 + .5;
        if (all(uv > 0) && all(uv < 1)) {
            float z = T2[pc.s->depth].SampleLevel(S_POINT, uv, 0).x;
            if (abs(f->near / max(z, 1e-7) - q.w) < q.w * .012 + .008)
                return behind(f, uv, cone * h.t * f->res.y * .8 / q.w);
        }
    }
    return shade(f, hit_at(f, h.id, h.prim, h.bc, o, d, h.t, .003 + cone), d, s);
}
/// Himmel am Ende des Wegs, mit der Sonne darin: Sie macht Kristalle funkeln
float3 sky_end(Frame* f, float3 d, float cone) {
    float3 c = cone > .1 ? sky_map(f, d, log2(1 + cone * 40)) : sky_full(f, d, false);
    float w = .012 + cone, k = saturate((dot(d, f->sun_dir) - 1) / (w * w * .5) + 1);
    return c + f->sun_color * k * k * min(.02 / (w * w), 40);
}
/// Lampen, an denen der Blick nach der Brechung vorbeizieht
float3 lamps(Frame* f, float3 o, float3 d, float tmax, float cone) {
    float3 c = 0;
    for (uint k = 0; k < min(f->light_count, 12u); k++) {
        Light l = f->lights[k];
        float3 q = l.pos - o;
        float t = dot(q, d);
        if (t < .05 || t > tmax + l.radius) continue;
        float w = max(l.radius * 1.3, .02) + cone * t, x = dot(q, q) - t * t;
        if (x < w * w) c += l.color * sq(1 - x / (w * w)) / (PI * sq(w) + .02) * .35;
    }
    return c;
}
/// Die vorderste Fläche, auf der Sonne und Lampen glänzen
struct Shine {
    float3 p, n, v, w;
    float rough, f0;
};
/// Glanz von Sonne und Lampen darauf
float3 glints(Frame* f, Shine y, inout uint s) {
    float a = clamp(sq(y.rough), .0035, .5) + f->sun_radius * .3, nv = max(dot(y.n, y.v), .03);
    // 0: Sonne, 1: eine der Lampen, nach Stärke
    float3 e[2] = { float3(0), float3(0) }, dir[2] = { f->sun_dir, float3(0, 1, 0) };
    float far[2] = { 300, 0 }, sum = 0;
    for (uint k = 0; k <= f->light_count; k++) {
        float3 q = f->sun_dir, col = f->sun_color;
        float t = 300, al = a, fall = 1;
        if (k > 0) {
            Light l = f->lights[k - 1];
            q = l.pos - y.p;
            float d2 = dot(q, q);
            if (d2 > l.range * l.range) continue;
            t = sqrt(d2);
            q /= t;
            al = saturate(a + l.radius / (2.5 * t));
            fall = sq(a / al) * sq(saturate(1 - sq(d2 / (l.range * l.range)))) / (d2 + sq(l.radius));
            if (l.cone > 0) fall *= smoothstep(l.cone, lerp(l.cone, 1, .35), dot(-q, l.dir));
            t -= max(.03, l.radius * 1.2);
            col = l.color;
        }
        float nl = dot(y.n, q);
        if (nl <= 0) continue;
        float3 h = normalize(y.v + q);
        float w = nl * d_ggx(saturate(dot(y.n, h)), al) * v_smith(nv, nl, al) * fall
            * (y.f0 + (1 - y.f0) * pow(1 - saturate(dot(y.v, h)), 5));
        float g = lum(col) * w;
        if (g <= 1e-5) continue;
        if (k == 0) {
            e[0] = col * w;
            continue;
        }
        sum += g;
        if (rnd(s) * sum < g) {
            e[1] = col * w / g;
            dir[1] = q;
            far[1] = t;
        }
    }
    e[1] *= sum;
    float3 c = 0;
    [loop] for (uint i = 0; i < 2; i++)
        if (lum(e[i]) > .001 && !shadowed(f, y.p, dir[i], .002, far[i], 1)) c += e[i] * through(f, y.p, dir[i], far[i]);
    return y.w * limit(c, f, 60);
}
