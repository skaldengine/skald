// Moospolster und Flechten auf Stein, Holz und Boden.
#pragma once
#include "material_layers.slang"

/// Wie fbm3(), nur ohne die Größen unter einem Bildpunkt: An ihre Stelle tritt ihr Mittel. Sonst flimmern sie von
/// weitem und kosten dort so viel wie nah. foot: Breite eines Bildpunkts, gemessen wie p
float fbm_seen(float3 p, int o, float foot) {
    float s = 0, a = .5;
    for (int i = 0; i < o; i++) {
        float k = smoothstep(1.1, .45, foot);
        s += a * (k > 0 ? lerp(.5, vnoise(p), k) : .5);
        p = p * 2.03 + 17.1;
        foot *= 2.03;
        a *= .5;
    }
    return s;
}
/// Moospolster aus der mitgelieferten Textur, von weitem durch Polster und Flecken gegliedert
Surf moss_at(Frame* f, float3 p, float3 n, float3 dx, float3 dy, float dist, float mid) {
    Layer l;
    l.base = f->moss_base;
    l.norm = f->moss_norm;
    l.orm = f->moss_orm;
    // Überall dieselbe Größe. Gegen die Wiederholung hilft `hex`: Weit weg ein gröberes Muster machte aus Blättchen
    // Brocken
    l.tile = 1.9;
    l.tint = 1;
    l.rough = 1;
    l.metal = 0;
    l.bump = 1.2;
    l.pom = 0;
    l.hex = 1;
    Surf q = biplanar(l, p, n, dx, dy, P_FREE);
    float near = smoothstep(34, 16, dist);
    if (near > 0) { // Polster: Buckel von Handgröße
        float3 c = p * 4.1 + (fbm3(p * 1.7, 2) - .5) * 5;
        float h = fbm3(c, 3);
        float3 g =
            float3(fbm3(c + float3(.25, 0, 0), 3), fbm3(c + float3(0, .25, 0), 3), fbm3(c + float3(0, 0, .25), 3)) - h;
        q.n = normalize(q.n - g * 2.4 * near);
        q.ao *= lerp(.75, .35 + .85 * h, near);
        q.height = lerp(q.height, saturate(q.height * .75 + h * .3), near);
    } else
        q.ao *= .75;
    float w = vnoise(p * 1.3 + 31), z = fbm_seen(p * 2.9 + 17, 3, max(length(dx), length(dy)) * 2.9);
    q.base *= lerp(float3(.30, .40, .30), float3(.66, .64, .42), saturate(z * 1.6 - .35)) * (.45 + 1.0 * mid)
        * lerp(float3(1), float3(1.15, .80, .55), smoothstep(.66, .84, w) * .7)
        * lerp(1, .25 + 1.5 * q.height * q.height, .75);
    return q;
}

/// Moos sitzt in Fugen und auf Absätzen, Flechten als Krusten auf offenen Flächen
void grow(
    Frame* f, inout Surf s, float3 p, float3 n, float3 dx, float3 dy, float ao, float amount, float dist, float braun) {
    float foot = max(length(dx), length(dy));
    float big = fbm3(p * .55 + 3, 3), mid = fbm_seen(p * 5.5 + 9, 3, foot * 5.5);
    float k = (big - .52) * 3.4 + (1 - ao) * 1.0 + (1 - s.ao) * .6 + (s.n.y - .1) * .55 + (mid - .5) * 1.5
        + (amount - .5) * 1.5 - .15;
    if (k > .02) {
        Surf q = moss_at(f, p, n, dx, dy, dist, mid);
        q.base *= lerp(float3(1), float3(1.5, .85, .8), braun * smoothstep(.55, .75, vnoise(p * 1.7 + 31)));
        // Einzelne Triebe laufen über den Rand hinaus. Von weitem sieht man sie nicht mehr, dort wäre ein scharfer Rand
        // nur eine Kante um einen Klumpen
        k = height_blend(s.height, q.height, saturate(k), lerp(7, 2, smoothstep(.015, .06, foot)));
        s.base = lerp(s.base, q.base, k * .96);
        s.rough = lerp(s.rough, q.rough, k);
        s.metal *= 1 - k;
        s.ao = lerp(s.ao, q.ao, k);
        s.n = normalize(lerp(s.n, q.n, k));
        s.height = lerp(s.height, q.height, k);
    } else
        k = 0;
    // Flechten: Krusten mit hellem, ausgefranstem Rand, dazu viele kleine Tupfer. Wo keine hinkommen, rechnet auch
    // niemand ihren Rand aus
    float room = (1 - k) * saturate(amount * 1.4);
    if (room <= .01) return;
    float wo = smoothstep(.47, .60, vnoise(p * .8 + 60)) * room;
    float wt = dist < 26 ? smoothstep(.42, .6, vnoise(p * 1.9 + 21)) * smoothstep(26, 12, dist) * room : 0;
    if (max(wo, wt) <= .01) return;
    float fr = dist < 20 ? (vnoise(p * 47) - .5) * .05 + (vnoise(p * 113) - .5) * .03 : 0;
    float c0 = wo > .01 ? fbm_seen(p * 7.5 + 40, 4, foot * 7.5) + fr : .5;
    // Von weitem ist der Rand einer Kruste schmaler als ein Bildpunkt
    float soft = .012 + .06 * saturate(foot * 7.5 - .3);
    float cr = smoothstep(.578 - soft, .578 + soft, c0) * wo;
    if (wt > .01) cr = max(cr, smoothstep(.70, .74, vnoise(p * 23 + 5) + fr * 2) * wt * .8);
    if (cr > .01) {
        float w = vnoise(p * 1.1 + 5), korn = dist < 20 ? .72 + .56 * vnoise(p * 85) : 1;
        float3 c = w > .62 ? float3(.36, .235, .045) : w > .3 ? float3(.33, .35, .29) : float3(.17, .20, .10);
        s.base = lerp(s.base, c * korn * lerp(1.15, .85, smoothstep(.59, .66, c0)), cr * .78);
        s.rough = lerp(s.rough, .92, cr);
        if (dist < 14)
            s.n = normalize(s.n + (float3(vnoise(p * 70), vnoise(p * 70 + 7), vnoise(p * 70 + 13)) - .5) * .8 * cr);
    }
}
