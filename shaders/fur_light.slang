// Licht auf Haaren: Glanz auf der Oberfläche (R), Licht durch das Haar hindurch (TT), farbiger Glanz von innen
// (TRT) und das, was viele Haare untereinander weiterreichen. Nach Karis 2016, die Zahlen für n = 1.55.
#pragma once
#include "brdf.slang"
#include "math.slang"

float hair_lobe(float b, float x) { return exp(-.5 * sq(x / b)) / (sqrt(2 * PI) * b); }
float hair_fresnel(float c) { return .0465 + .9535 * pow(saturate(1 - c), 5); }

/// Glanz und Durchlicht. t: Richtung der Strähne, v: zur Kamera, l: zum Licht, back: Anteil des Lichts von hinten
float3 hair_shine(float3 t, float3 v, float3 l, float3 base, float rough, float back) {
    float vl = dot(v, l), sl = clamp(dot(t, l), -.999, .999), sv = clamp(dot(t, v), -.999, .999);
    float cd = cos(.5 * abs(asin(sv) - asin(sl)));
    float3 lp = l - sl * t, vp = v - sv * t;
    float cp = dot(lp, vp) / sqrt(dot(lp, lp) * dot(vp, vp) + 1e-4);
    float half_ = sqrt(saturate(.5 + .5 * cp));
    float n = 1.19 / cd + .36 * cd, b = sq(rough);
    // R: Schuppen kippen den Glanz zur Wurzel hin
    float sa = sin(-.07), ca = cos(-.07);
    float shift = 2 * sa * (ca * half_ * sqrt(1 - sv * sv) + sa * sv);
    float3 c = hair_lobe(max(b * 1.414 * half_, .02), sl + sv - shift) * .25 * half_
        * hair_fresnel(sqrt(saturate(.5 + .5 * vl)));
    // TT: nur gegen das Licht
    float a = 1 / n, h = half_ * (1 + a * (.6 - .8 * cp));
    float f = hair_fresnel(cd * sqrt(saturate(1 - h * h)));
    c += hair_lobe(b * .5, sl + sv - .035) * exp(-3.65 * cp - 3.98) * sq(1 - f) * back
        * pow(base, float3(.5 * sqrt(saturate(1 - sq(h * a))) / cd));
    // TRT
    f = hair_fresnel(cd * .5);
    c += hair_lobe(b * 2, sl + sv - .14) * exp(17 * cp - 16.78) * sq(1 - f) * f * pow(base, float3(.8 / cd));
    // Zwischen den Haaren geht ein Teil davon verloren
    return max(c, 0) * .6;
}
/// Streuung von Haar zu Haar: ein weicher Schein, im Schatten satter gefärbt. n: Normale der Haut darunter
float3 hair_scatter(float3 t, float3 n, float3 v, float3 l, float3 base, float lit) {
    float3 q = normalize(v - t * dot(v, t));
    float nl = saturate((dot(normalize(lerp(n, q, .35)), l) + .55) / sq(1.55));
    float3 tint = pow(base / max(lum(base), 1e-3), float3(1 - lit));
    return base * tint * nl / PI;
}
