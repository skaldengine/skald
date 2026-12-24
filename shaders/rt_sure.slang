// Sonne ohne Strahl: Wo ringsum im letzten Bild nichts als Licht oder nichts als Schatten lag, fragt je Bild nur jeder
// zweite Bildpunkt nach. Zieht ein Schatten herein, sehen ihn die anderen, und im nächsten Bild fragen wieder alle.
#pragma once
#include "rt_parts.slang"

/// Weiß der Bildpunkt schon, wie viel Sonne ankommt?
bool sun_sure(Frame* f, Lit s, uint2 px, out float sun) {
    sun = 0;
    if (!saves(f, T_LIGHT_SURE) || f->reset != 0 || ((px.x + px.y + f->number) & 1) != 0) return false;
    float2 q = float2(px) + T2[pc.motion].Load(int3(px, 0)).xy * f->res;
    int2 b = int2(floor(q));
    if (any(b < 0) || any(float2(b) + 1 >= f->res)) return false;
    // Zwischen den vier Nachbarn der Stelle im letzten Bild
    float2 mid = (float2(b) + 1) * f->res_inv;
    float4 noise = T2[pc.hist_sun].GatherGreen(S_POINT, mid);
    if (any(noise > 1e-6)) return false;
    float4 was = T2[pc.hist_sun].GatherRed(S_POINT, mid);
    float clear = cloud_shade(f, s.p);
    bool lit = all(abs(was - clear) < .01), dark = all(was < .01);
    if (!lit && !dark) return false;
    // Lag dort dieselbe Fläche?
    float w = mul(f->vp_prev, float4(s.p, 1)).w;
    float4 z = T2[pc.prev_depth].GatherRed(S_POINT, mid);
    if (any(abs(f->near / max(z, 1e-7) - w) > w * .03 + .01)) return false;
    // Was der Sonne den Rücken kehrt, war dunkel und bleibt es: sun_ray() weiß das ohne Strahl
    sun = dark ? 0 : clear;
    return !lit || dot(s.n, f->sun_dir) > .02;
}
