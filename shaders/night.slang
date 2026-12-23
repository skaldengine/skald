// Nachthimmel und Gestirne: Milchstraße, Mondscheibe mit Phase, Sonnenscheibe. Sterne zeichnet stars.slang.
#pragma once
#include "air.slang"
#include "noise.slang"

/// Richtung im Koordinatennetz der Sterne: x Frühlingspunkt, z Himmelspol
float3 to_stars(Air* a, float3 d) { return float3(dot(d, a->star_x), dot(d, a->star_y), dot(d, a->star_z)); }

float3 milky_way(Frame* f, float3 d) {
    Air* a = f->air;
    float3 e = to_stars(a, d);
    static const float3 pol = float3(-.8676, -.1981, .4560), mitte = float3(-.0549, -.8734, -.4838);
    float b = asin(clamp(dot(e, pol), -1, 1)), c = dot(normalize(e - pol * dot(e, pol)), mitte);
    float kern = pow(saturate(c * .5 + .5), 5);
    float breit = lerp(.13, .24, kern);
    float wolken = fbm3(e * 5.5 + 3, 5), fein = fbm3(e * 19 + 9, 4);
    float band = exp(-sq((b + (wolken - .5) * .10) / breit)) * (.30 + 1.25 * kern) * (.45 + 1.1 * wolken * fein * 2);
    // Dunkelwolken teilen das Band der Länge nach
    float staub = smoothstep(.40, .62, fbm3(e * float3(8, 8, 8) + 21, 5)) * exp(-sq((b - .015) / .075));
    band *= 1 - .86 * staub * (.35 + .65 * kern);
    float3 ton = lerp(float3(.62, .74, 1), float3(1, .82, .62), saturate(kern * 1.3 - staub * .2));
    // Sternenstaub knapp über der Wahrnehmung
    float3 q = floor(e * 620);
    float korn = pow(hash31(q), 40) * 1.6;
    return ton * band * (.9 + korn);
}
/// Krater und Meere auf dem Mond, n: Ort auf der Kugel
float moon_face(float3 n) {
    float meer = smoothstep(.40, .60, fbm3(n * 2.1 + float3(4.2, 1.7, 9.1), 5));
    float strahl = fbm3(n * 11 + 5, 4);
    return lerp(1.05, .50, meer) * (.72 + .56 * strahl);
}
/// Mond mit dem Schatten, den die Sonne auf ihm macht. w: dessen Deckung vor den Sternen
float3 moon_disc(Frame* f, float3 d, out float w) {
    Air* a = f->air;
    float3 t, b;
    basis(a->moon_dir, t, b);
    float2 q = float2(dot(d, t), dot(d, b)) / a->moon_size;
    float r = length(q);
    w = dot(d, a->moon_dir) > 0 ? smoothstep(1.03, .97, r) : 0;
    if (w <= 0) return 0;
    float z = sqrt(max(1 - r * r, 0));
    float3 n = t * q.x + b * q.y - a->moon_dir * z;
    // Der Mond hat kein Licht aus der Luft: harte Grenze. Dahinter schwach der Widerschein der Erde
    float hell = smoothstep(-.02, .16, dot(n, a->sun_dir)) * .92 + .012;
    float3 e = to_stars(a, n);
    return float3(1, .96, .88) * hell * moon_face(e) * lerp(.42, 5.5, a->night) * w;
}
/// Sonne: am Rand dunkler und röter
float3 sun_disc(Frame* f, float3 d) {
    float s = f->sun_radius, c = length(d - f->air->sun_dir) / max(s, 1e-4);
    if (c > 1.4 || dot(d, f->air->sun_dir) < 0) return 0;
    float r = saturate(1 - c * c);
    float3 rand = pow(float3(max(r, 1e-3)), float3(.20, .27, .36));
    float3 l = f->air->sun_light * light_through(f->air, eye_r(f), d.y);
    return l * rand * 45 * smoothstep(1.04, .96, c);
}
/// Alles hinter Luft und Wolken
float3 sky_behind(Frame* f, float3 d) {
    Air* a = f->air;
    if (d.y < -.05) return 0;
    float3 tr = T2[a->trans].SampleLevel(S_LINEAR, trans_uv(eye_r(f), d.y), 0).rgb;
    float w;
    float3 c = moon_disc(f, d, w);
    if (a->stars > .001) c += milky_way(f, d) * a->stars * .020 * (1 - w);
    return c * tr + (dot(a->sun_dir, f->sun_dir) > .999 ? sun_disc(f, d) : float3(0));
}
