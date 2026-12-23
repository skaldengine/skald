// Die Teile des Lichts an einem Bildpunkt: Sonne, eine Lampe, Indirektes, Spiegelung. Je ein Strahl.
#pragma once
#include "brdf.slang"
#include "cloud_shade.slang"
#include "common.slang"
#include "ground_maps.slang"
#include "math.slang"
#include "noise.slang"
#include "rays.slang"
#include "rt_face.slang"
#include "sky.slang"
#include "trace.slang"
#include "view.slang"

struct Push {
    Frame* f;
    uint depth, normal, material, motion, prev_hdr, prev_depth, out_diff, out_spec, out_sun, quality;
};
[[vk::push_constant]] Push pc;

/// Eine Stelle der Oberfläche
struct Lit {
    float3 p, v, n, ng;
    float3 nd; // Normale für gestreutes Licht: beim Auge die der Iris
    float3 o; // Startpunkt der Strahlen
    float dist;
    float4 mt; // Rauheit, Metall, Streuung, Sonderform
    float a;
};
/// false: Himmel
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
    // Startpunkt anheben: das Raytracing-Netz ist gröber als das gezeichnete, und Spuren im Schnee kennt es nicht
    s.o = s.p + s.ng * ((is_kind(s.mt.w, K_FUR) ? .009 : .0025) + s.dist * .0012);
    if (s.ng.y > .3) s.o.y += trail(f, s.p.xz).x * 1.05;
    return true;
}
/// Sonne oder Mond, 1 = frei
float sun_ray(Frame* f, Lit s, uint2 px) {
    if (dot(s.n, f->sun_dir) <= 0 && s.mt.z <= 0) return 0;
    float2 u = blue2(f, px, 0);
    float3 t, b;
    basis(f->sun_dir, t, b);
    float r = sqrt(u.x) * f->sun_radius, k = 2 * PI * u.y;
    // Blätter sind von beiden Seiten beleuchtet: Der Strahl beginnt auf der Seite der Sonne
    float3 so = abs(s.mt.w - LEAF) < .02 && dot(s.ng, f->sun_dir) < 0 ? s.p - s.ng * (.004 + s.dist * .0012) : s.o;
    // Unter einem berechneten Himmel werfen auch ferne Berge Schatten
    float far = (f->air->on & AIR_SKY) != 0 ? 7000 : 300;
    float3 d = normalize(f->sun_dir + t * r * cos(k) + b * r * sin(k));
    return shadowed(f, so, d, .0005, far, 1) ? 0 : cloud_shade(f, s.p);
}
/// Lagerfeuer, Runen, Funkenschlag
void lamp_ray(Frame* f, Lit s, uint2 px, inout uint r, inout float3 diff, inout float3 spec) {
    Light l;
    float3 ld, e;
    float di;
    float nv = max(dot(s.n, s.v), .02);
    if (!pick_light(f, s.p, s.n, r, l, ld, di, e, blue2(f, px, 1))) return;
    float nl = saturate(dot(s.n, ld));
    if (nl <= 0 || shadowed(f, s.o, ld, .0005, di - max(.03, l.radius * 1.2), 1)) return;
    e *= through(f, s.o, ld, di);
    diff += e * saturate(dot(s.nd, ld)) / max(nl, .2) / PI;
    float3 h = normalize(s.v + ld);
    float aw = saturate(s.a + l.radius / (2.5 * di));
    // Auf dem nassen Auge zählt die Lampe selbst, nicht nur ihr Schein
    float keep = is_kind(s.mt.w, K_EYE) ? 1 : sq(s.a / aw);
    spec += limit(e * d_ggx(saturate(dot(s.n, h)), aw) * v_smith(nv, nl, aw) * keep, f, 60 / max(keep, .02));
}
/// Was ein Strahl sieht. Trifft er etwas außerhalb des letzten Bildes, geht es dort auf Wunsch noch einmal weiter
float3 seen(Frame* f, float3 o, float3 d, float reach, float cone, float rough, inout uint r, out float t) {
    Hit h = trace(f, o, d, reach, cone);
    t = h.t;
    float3 c = shade(f, h, d, r);
    if (f->bounces >= 2 && FRESH) {
        float3 e = cosine_dir(h.n, float2(rnd(r), rnd(r)));
        Hit g = trace(f, h.pos + h.n * (.004 + h.t * .001), e, reach * .5, .2);
        // An die Stelle des geschätzten Himmelslichts tritt das gefundene
        float3 guess = lerp(f->ambient * .30, f->ambient, h.n.y * .5 + .5) * .6;
        c = max(c + (shade(f, g, e, r) - guess) * lerp(h.albedo, h.albedo * .6, h.metal), 0);
    }
    return behind_glass(f, o, d, t, rough, c);
}
/// Indirektes Licht. a: Weg bis zum Treffer
float4 indirect_ray(Frame* f, Lit s, float2 u, float reach, inout uint r) {
    float3 d = cosine_dir(s.nd, u);
    if (dot(d, s.ng) < 0) d = reflect(d, s.ng);
    float t;
    float3 c = seen(f, s.o, d, reach, .08, 2, r, t);
    return float4(limit(c, f, 12), t);
}
float3 mirror_ray(Frame* f, Lit s, float2 u, float reach, inout uint r) {
    float3 t, b;
    basis(s.n, t, b);
    float3 vt = float3(dot(s.v, t), dot(s.v, b), max(dot(s.v, s.n), .02));
    float3 dt = reflect(-vt, sample_vndf(vt, s.a, u));
    float3 d = normalize(t * dt.x + b * dt.y + s.n * dt.z);
    if (dot(d, s.ng) < 0) d = reflect(d, s.ng);
    float way;
    return limit(seen(f, s.o, d, reach, .003 + s.mt.x * .15, s.mt.x * 5, r, way), f, 40);
}
/// Ersatz ohne Strahl: Umgebungslicht, und Himmel als Spiegelbild
float3 plain_light(Frame* f, float3 n) { return lerp(f->ambient * .30, f->ambient, n.y * .5 + .5); }
float3 plain_mirror(Frame* f, Lit s, float3 diff) {
    float3 q = reflect(-s.v, s.n);
    return lerp(sky_map(f, q, 5) * smoothstep(-.4, .5, q.y), diff, .55);
}
void write_light(uint2 px, float4 diff, float3 spec, float sun) {
    RW[pc.out_diff][px] = float4(select(isfinite(diff.rgb), diff.rgb, float3(0)), diff.a);
    RW[pc.out_spec][px] = float4(select(isfinite(spec), spec, float3(0)), 0);
    RW[pc.out_sun][px] = sun;
}
/// Haut und Haar haben eigene Strahlen. false: nichts davon
bool write_flesh(Frame* f, Lit s, uint2 px, inout uint r) {
    bool hair = is_kind(s.mt.w, K_HAIR);
    if (!hair && !is_kind(s.mt.w, K_SKIN)) return false;
    FaceRays q = face_rays(f, px, s.p, hair ? s.n : s.ng, s.mt, hair, pc.quality > 0, r);
    write_light(px, float4(q.diff, q.hit), q.lit, q.sun);
    return true;
}
