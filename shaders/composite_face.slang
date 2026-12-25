// Haut, Haar und Augen zusammensetzen: gestreutes Licht aus skin_light.slang, Glanz mit scharfen Poren.
#pragma once
#include "common.slang"
#include "face_light.slang"

/// Blick und Fläche eines Bildpunkts auf einem Lebewesen
struct Flesh {
    float3 p, n, g, v; // g: glatte Normale, Haarrichtung oder Normale für gestreutes Licht
    float3 albedo;
    float ao, rough, y, sun;
    float3 diff, spec;
};

float3 skin_surface(Scene f, Flesh s, int2 px) {
#ifdef RASTER
    float3 l = on_skin(f, s.p, s.n, s.g, s.ao, s.diff, s.spec, s.sun);
#else
    float3 l = pc.skin != NONE ? map(pc.skin).Load(int3(px, 0)).rgb
                               : on_skin(f, s.p, s.n, s.g, s.ao, s.diff, s.spec, s.sun);
#endif
    float nv = max(dot(s.n, s.v), .02), f0 = .028;
    float3 c = s.albedo * l, got = arrives(f, s.p, s.g, WRAP_SKIN, s.spec), sum = 0, d;
    float di, so = saturate(pow(nv + s.ao, exp2(-16 * s.rough - 1)) - 1 + s.ao);
    Cell near = cell_at(f, s.p);
    for (uint k = 0; k < near.n; k++) {
        float3 e = lamp(f, near.at + k, s.p, d, di);
        sum += e * skin_gloss(s.n, s.v, d, s.rough, di * .4, f0);
    }
    c += sum * got * so;
    if (dot(s.g, f.sun_dir) > 0) c += f.sun_color * s.sun * so * skin_gloss(s.n, s.v, f.sun_dir, s.rough, .004, f0);
    c += s.diff * env_brdf(float3(f0), s.rough, nv) * so;
    // Flaum: feinste Härchen fangen Licht am Rand
    float rand = pow(1 - saturate(dot(s.g, s.v)), 4);
    return c + (l * .35 + s.diff * .3) * rand * .22 * s.ao;
}

float3 hair_surface(Scene f, Flesh s) {
    float3 got = arrives(f, s.p, s.n, WRAP_HAIR, s.spec), c = 0, d;
    float di, rough = clamp(s.rough, .12, .8), open = lerp(.35, 1, s.ao);
    // Jede Strähne kippt ein wenig anders: Der Glanz bricht auf
    float3 t = normalize(s.g + s.n * (s.y - .5) * .16);
    Cell near = cell_at(f, s.p);
    for (uint k = 0; k < near.n; k++) {
        float3 e = lamp(f, near.at + k, s.p, d, di) * got;
        if (lum(e) <= 0) continue;
        c += e * (strand(t, s.v, d, s.albedo, rough, saturate(di) * .35, open)
            + strand_glow(t, s.n, s.v, d, s.albedo, lum(got)));
    }
    if (s.sun > .001)
        c += f.sun_color * s.sun * (strand(t, s.v, f.sun_dir, s.albedo, rough, .01, open)
            + strand_glow(t, s.n, s.v, f.sun_dir, s.albedo, s.sun));
    c *= lerp(.45, 1, s.ao);
    float3 env = s.diff * s.ao;
    return c + env * (lerp(s.albedo, sqrt(s.albedo), .35) * .9 + .05);
}

float3 eye_surface(Scene f, Flesh s) {
    float nv = max(dot(s.n, s.v), .02), nl = dot(s.g, f.sun_dir);
    float3 white = float3(.42, .22, .16) * (1 - s.y); // Das Weiße streut wie Haut
    float3 c = s.albedo * f.sun_color * s.sun * saturate((nl + white) / ((1 + white) * (1 + white))) / PI;
    // Die Hornhaut bündelt Licht auf der gegenüberliegenden Seite der Iris
    c *= 1 + s.y * 1.4 * pow(saturate(nl), 6);
    c += s.albedo * s.diff * lerp(float3(s.ao), float3(1), s.albedo * .4 * (1 - s.ao));
    float3 f0 = float3(.026);
    c += s.spec * env_brdf(f0, s.rough, nv) * lerp(.35, 1, s.ao);
    float k = saturate(dot(s.n, f.sun_dir));
    if (k > 0) {
        float3 h = normalize(s.v + f.sun_dir);
        c += f.sun_color * s.sun * k * d_ggx(saturate(dot(s.n, h)), .012) * v_smith(nv, k, .012)
            * f_schlick(f0, dot(s.v, h));
    }
    return c;
}
