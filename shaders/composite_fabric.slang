// Stoff beleuchten. Fasern stehen kreuz und quer: Er verteilt Licht flacher als eine glatte Wand, glänzt kaum, und der
// Flaum darauf leuchtet am Rand. Schein des Flaums nach Estevez und Kulla, Production Friendly Microfacet Sheen BRDF
// (Imageworks 2017), Abschattung nach Ashikhmin und Premoze.
#pragma once
#include "composite_surface.slang"

/// sheen: Farbe und Stärke des Flaums, siehe fabric_done()
float3 fabric(Frame* f, Pixel s, float3 sheen) {
    float soft = saturate((s.special - K_FABRIC) / (K_FABRIC_SOFT - K_FABRIC));
    float nv = max(dot(s.n, s.v), .02), nl = dot(s.n, f->sun_dir);
    // Was der Flaum fängt, kommt unten nicht mehr an
    float rim = pow(saturate(1 - nv), lerp(5, 3.5, soft)); // nv kann gerundet knapp über 1 liegen
    float3 below = 1 - sheen * rim * .6;
    float3 c = s.albedo * s.diff * lerp(float3(s.ao), float3(1), s.albedo * .45 * (1 - s.ao)) * below;
    c += sheen * s.diff * rim * lerp(s.ao, 1, .3);
    // Wolle und Filz spiegeln gar nicht, Seide fast wie eine glatte Fläche
    float gloss = max(sq(1 - soft), .7 * smoothstep(.32, .12, s.rough)); // nass glänzt jeder
    float3 f0 = lerp(float3(.04), s.albedo, s.metal);
    float so = saturate(pow(nv + s.ao, exp2(-16 * s.rough - 1)) - 1 + s.ao);
    c += s.spec * env_brdf(f0, s.rough, nv) * so * gloss;
    if (nl <= 0) return c;
    float3 sun = f->sun_color * s.sun * saturate(nl * 1.35 + 2.1 * s.ao * s.ao - 1);
    // Flacher als Lambert, im Mittel über alle Richtungen gleich hell
    float e = 1 - .45 * soft;
    c += s.albedo * (1 - s.metal) * sun * pow(nl, e) * (e + 1) * .5 / PI * below;
    float3 h = normalize(s.v + f->sun_dir);
    float nh = saturate(dot(s.n, h)), r = lerp(7, 4.5, soft);
    float fluff = (2 + r) * pow(max(1 - nh * nh, 1e-4), r * .5) / (2 * PI) / (4 * (nl + nv - nl * nv));
    c += sun * nl * sheen * fluff;
    float a = max(s.rough * s.rough, .012);
    return c + sun * nl * d_ggx(nh, a) * v_smith(nv, nl, a) * f_schlick(f0, dot(s.v, h)) * gloss;
}
