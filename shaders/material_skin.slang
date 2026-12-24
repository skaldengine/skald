// Haut aus der Nähe: Poren, feine Furchen, Blut und Talg aus `skin` im Material. Alles entsteht aus dem Ort im Modell,
// also ohne Textur und ohne Naht. Gegenstück: crates/skald-render/src/res/skin.rs. Rechnet nur im größeren Durchgang,
// siehe RICH.
#pragma once
#include "material_layers.slang"

struct Skin {
    float pores;
    float size;
    float lines;
    float mottle;
    float oil;
    float sweat;
    bool on;
};
Skin skin_of(Glass g) {
    Skin s;
    s.pores = g.absorb.x;
    s.size = g.absorb.y;
    s.lines = g.absorb.z;
    s.mottle = g.flow.x;
    s.oil = g.flow.y;
    s.sweat = g.flow.z;
    s.on = g.ragged > 0;
    return s;
}

/// Abstand zur nächsten Zelle (x) und zur zweiten (y), dazu die Wege dorthin und der Zufall der nächsten
float2 cells(float3 p, out float3 to0, out float3 to1, out float dice) {
    float3 base = floor(p - .5);
    float2 far = 9;
    to0 = 0;
    to1 = 0;
    dice = 0;
    [loop]
    for (uint k = 0; k < 8; k++) {
        float3 c = base + float3(k & 1, k >> 1 & 1, k >> 2);
        float a = hash31(c), b = hash31(c + 13.7);
        float3 d = p - c - .5 - (float3(a, b, frac(a * 57.3 + b * 31.1)) - .5) * .7;
        float l = length(d);
        if (l < far.x) {
            far = float2(l, far.x);
            to1 = to0;
            to0 = d;
            dice = frac(a * 91.7);
        } else if (l < far.y) {
            far.y = l;
            to1 = d;
        }
    }
    return far;
}

/// s.n ist im Raum der Textur, wie bei `film` in material_face.slang
void skin_detail(inout Surf s, Skin k, VOut v) {
    float foot = foot_of(v.dlx, v.dly);
    // Nase, Wangen und Rücken der Hand sind nicht gleich
    float broad = vnoise_seen(v.local * 38, foot * 38), fine = vnoise_seen(v.local * 160, foot * 160);
    float blood = ((broad - .5) * 1.2 + (fine - .5) * .8) * k.mottle;
    s.base *= lerp(float3(1), blood > 0 ? float3(1.05, .86, .85) : float3(.95, 1.03, 1.04), abs(blood));
    s.rough *= 1 - k.oil * (.15 + .45 * broad);

    float cut = k.pores * lerp(.6, 1.2, broad), seen = smoothstep(.95, .35, foot / k.size);
    // Was zu fein für das Bild ist, streut den Glanz
    s.rough = saturate(sqrt(s.rough * s.rough + (cut * .020 + k.lines * .012) * (1 - seen)));
    if (seen <= .01 || cut + k.lines <= .01) return;
    float3 to0, to1;
    float dice;
    float2 far = cells(v.local / k.size, to0, to1, dice);
    float3 n = normalize(v.rest), t = normalize(v.rest_t - n * dot(n, v.rest_t) + 1e-6), b = cross(n, t) * v.tangent.w;
    // Pore: Trichter, nicht in jeder Zelle gleich weit. Hinein kippt die Normale zur Mitte
    float r = lerp(.16, .34, dice), in_ = saturate(1 - far.x / r);
    float3 slope = -to0 / max(far.x, 1e-3) * in_ * (1 - in_) * 4 * cut * .55;
    // Furche: wo zwei Zellen gleich weit weg sind
    float edge = far.y - far.x, dip = saturate(1 - edge / .22);
    slope += (to0 / max(far.x, 1e-3) - to1 / max(far.y, 1e-3)) * dip * (1 - dip) * 1.6 * k.lines * .6;
    s.n = normalize(float3(s.n.xy + float2(dot(slope, t), dot(slope, b)) * seen, s.n.z));
    float deep = saturate(in_ * cut + dip * dip * k.lines * .35) * seen;
    s.ao *= 1 - deep * .45;
    s.base *= lerp(float3(1), float3(.86, .74, .70), deep * .7);
    s.rough = saturate(s.rough + deep * .12);
}
