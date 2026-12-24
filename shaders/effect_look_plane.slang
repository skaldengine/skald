// Was in der Ebene seiner Quelle liegt oder am Boden haftet: Risse, Flecken, Zauberkreise, Strudel, Ringe.
// `put` in effect_draw.slang legt in `key_dir`, wo das Auge in dieser Ebene steht, siehe `on_ground`.
#pragma once
#include "effect_look.slang"

/// Wo der Blick auf die Fläche dahinter trifft, in der Ebene des Teilchens: xy wie uv, z Höhe darüber, in Größen.
/// Entlang des Blicks ändert sich beides gleichmäßig, deshalb genügt das Verhältnis der Entfernungen
float3 on_ground(Look v) {
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    if (z <= 0) return float3(v.uv, 1e3);
    float s = pc.f->near / z / v.w;
    return float3(v.key_dir.xy + (v.uv - v.key_dir.xy) * s, v.key_dir.z * (1 - s));
}
/// So dick ist die Schicht um die Ebene, in der etwas haftet, in Größen
float layer(Look v) { return .05 / max(v.size, .02) + .12; }
/// Haftet am Boden, auch an unebenem. 0: Hier ist keiner, oder es ist etwas, das darauf steht
float on_floor(Look v, out float2 u) {
    float3 g = on_ground(v);
    u = g.xy;
    float rise = length(float2(ddx(g.z), ddy(g.z)));
    float slope = rise / max(length(float4(ddx(g.xy), ddy(g.xy))), 1e-6);
    return smoothstep(1, .4, abs(g.z) / layer(v)) * smoothstep(.9, .55, slope);
}
/// Schwebt. Nur wo es knapp im Boden steckt, legt es sich darauf
float hover(Look v, out float2 u) {
    u = v.uv;
    if (room(v) >= 0) return 1;
    float3 g = on_ground(v);
    u = g.xy;
    return smoothstep(1, .5, abs(g.z) / layer(v));
}
float2 rand2(float2 c) {
    return frac(sin(float2(dot(c, float2(127.1, 311.7)), dot(c, float2(269.5, 183.3)))) * 43758.5453);
}
/// Abstand zur nächsten Grenze zwischen Schollen
float split(float2 p) {
    float2 g = floor(p), f = p - g, to = 0;
    float best = 8, e = 8;
    for (int i = 0; i < 9; i++) {
        float2 c = float2(i % 3 - 1, i / 3 - 1), o = c + rand2(g + c) - f;
        if (dot(o, o) < best) {
            best = dot(o, o);
            to = o;
        }
    }
    for (int i = 0; i < 9; i++) {
        float2 c = float2(i % 3 - 1, i / 3 - 1), o = c + rand2(g + c) - f, q = o - to;
        if (dot(q, q) > 1e-4) e = min(e, dot((to + o) * .5, normalize(q)));
    }
    return max(e, 0);
}
/// Aufgerissener Boden: Strahlen vom Einschlag weg, um ihn herum Schollen. Die Farbe ist die Glut darin, die
/// Deckkraft bleibt als dunkler Spalt, auch wenn `colors` die Glut längst gelöscht hat
float4 crack(Look v) {
    float2 u;
    float a = on_floor(v, u), r = length(u);
    float px = max(length(ddx(u)), length(ddy(u)));
    if (a < .004 || r > 1) discard;
    float s = v.k.y * 83, th = atan2(u.x, u.y);
    float2 warp = float2(vnoise(float3(u * 6, s)), vnoise(float3(u * 6 + 31, s))) - .5;
    // Es reißt nach außen auf, in den ersten Hundertsteln des Lebens
    float grown = 1 - pow(1 - saturate(v.k.z * 14), 3), rag = vnoise(float3(u / max(r, 1e-3) * 2.3, s + 5));
    float left = saturate(1 - r / max((.55 + .5 * rag) * grown, .01));
    float ray = th / 6.2832 * 7 + (vnoise(float3(r * 5, s, 2)) - .5) * .9 + s;
    float d = abs(frac(ray) - .5) * .9 * r + .004;
    d = min(d, split(u * 3.6 + warp * .7 + s) / 3.6 + saturate(.3 - left) * .2);
    float wide = .034 * pow(left, .8) + .001, thin = min(wide / max(px, 1e-5), 1);
    wide = max(wide, px);
    float gap = smoothstep(wide, wide * .35, d) * thin * smoothstep(0, .08, left), warm = exp(-d * 34) * left;
    float3 c = v.color.rgb * (gap * (.4 + 1.6 * left) + warm * .14);
    a *= saturate(v.color.a);
    return float4(c * a, gap * .88 * a);
}
/// Fleck am Boden: Ruß, Reif, Blut, Schleim. Er nimmt Licht wie der Boden
float4 stain(Look v) {
    float2 u;
    float a = on_floor(v, u), r = length(u);
    if (a < .004 || r > 1) discard;
    float s = v.k.y * 71;
    float3 way = float3(u / max(r, 1e-3), s);
    float edge = .34 + .62 * fbm3(way * float3(1.9, 1.9, 1), 3) + .26 * sq(vnoise(way * float3(7, 7, 1) + 9));
    edge = min(edge, .97);
    float body = smoothstep(edge, edge * .3, r), rough = fbm3(float3(u * 5, s + 3), 3);
    float o = saturate(body * lerp(.55, 1.5, rough)) * saturate(v.color.a) * a;
    float3 c = lerp(float3(1), v.sun * .32 + v.lamp * .32 + v.sky * .9, saturate(v.lit));
    return float4(v.color.rgb * lerp(.8, 1.2, rough) * c * o, o);
}
/// Strich mit sauberer Kante und einem Schein darum. d: Abstand, w: halbe Breite, px: ein Bildpunkt
float ink(float d, float w, float px) { return smoothstep(w + px, w, d) + exp(-d * 42) * .2; }
float seg(float2 p, float2 a, float2 b) {
    float2 d = b - a;
    p -= a;
    return length(p - d * saturate(dot(p, d) / max(dot(d, d), 1e-4)));
}
/// Ein Zeichen aus vier Strichen zwischen neun Punkten
float glyph(float2 p, float s) {
    float d = 9;
    for (uint i = 0; i < 4; i++) {
        float q = s * 7.31 + i * 3.17;
        float2 a = round(float2(hash1(q), hash1(q + 1.7)) * 2) - 1;
        float2 b = round(float2(hash1(q + 4.1), hash1(q + 5.3)) * 2) - 1;
        d = min(d, seg(p, a * .68, b * .68));
    }
    return d;
}
/// Abstand zu einem Vieleck mit n Ecken auf dem Kreis mit Radius o. turn: gedreht, in Umdrehungen
float gon(float2 u, float n, float o, float turn) {
    float a = (frac((atan2(u.x, u.y) / 6.2832 + turn) * n) - .5) * 6.2832 / n;
    return abs(length(u) * cos(a) - o * cos(3.1416 / n));
}
/// Zauberkreis. Er zeichnet sich im ersten Sechstel seines Lebens selbst
float4 rune(Look v) {
    float2 u;
    float a = hover(v, u), r = length(u), px = max(length(ddx(u)), length(ddy(u)));
    if (a < .004 || r > 1) discard;
    float t = pc.f->time * .02, n = 3 + floor(v.k.y * 3.99), th = atan2(u.x, u.y) / 6.2832 + .5;
    float d = min(abs(r - .95), min(abs(r - .72), abs(r - .30)));
    d = min(d, min(gon(u, n, .72, t), gon(u, n, .72, .5 / n - t)));
    float cell = frac(th + t * 1.6) * 26;
    float2 g = float2((frac(cell) - .5) * 2.1, (r - .835) / .092);
    float k = ink(d, .005, px);
    if (abs(g.y) < 1) k = max(k, ink(glyph(g, floor(cell) + floor(v.k.y * 64)) * .092, .007, px));
    float order = frac(th + v.k.y) * .72 + r * .2, drawn = smoothstep(order, order + .08, v.k.z * 6);
    k *= drawn * (1 + 9 * drawn * (1 - drawn)) * (.85 + .15 * sin(pc.f->time * 3 - r * 9));
    a *= saturate(v.color.a);
    float3 c = lerp(v.color.rgb, v.color.rgb * .5 + lum(v.color.rgb) * .7, saturate(k - .7));
    return float4(c * k * a, saturate(k) * .2 * a);
}
/// Strudel: Arme, die nach innen ziehen, in der Mitte dunkel. Für Portale und Sog
float4 vortex(Look v) {
    float2 u;
    float a = hover(v, u), r = length(u), t = pc.f->time;
    if (a < .004 || r > 1) discard;
    float2 way = u / max(r, 1e-3);
    r += (vnoise(float3(way * 2.7, t * .7)) - .5) * .10;
    float w = atan2(u.x, u.y) - log(max(r, 0) + .06) * 2.1 + t * 1.1;
    float n = fbm3(float3(float2(cos(w), sin(w)) * 1.7, r * 2.4 + t * .8 + v.k.y * 31), 4);
    float arm = pow(saturate(n * 1.75), 4), rim = exp(-sq((r - .86) / .05)), out_ = smoothstep(1, .84, r);
    float k = arm * smoothstep(.02, .4, r) * out_ * 1.2 + rim * (.5 + n) + exp(-r * r * 30) * .35;
    float o = saturate(v.color.a) * a;
    return float4(v.color.rgb * k * o, out_ * .8 * o);
}
/// Dünner Ring aus Licht, der eine zerfaserte Schleppe nach innen zieht
float4 ring(Look v) {
    float2 u;
    float a = hover(v, u), r = length(u), px = max(length(ddx(u)), length(ddy(u)));
    if (a < .004 || r > 1) discard;
    float2 way = u / max(r, 1e-3);
    float s = v.k.y * 47, q = v.k.z, n = vnoise(float3(way * 3.1, s + q * 3));
    float fine = vnoise(float3(way * 12, s + r * 3 - q * 5));
    float x = r - .87 - (n - .5) * .07, thin = max(.014, px);
    float edge = exp(-sq(x / thin)) * (.014 / thin), soft = exp(-sq(x / .055)) * (.25 + .5 * fine);
    float wake = x < 0 ? pow(saturate(1 + x / .55), 3) * fine * fine * .55 : 0;
    float k = (edge * 1.5 + soft + wake) * smoothstep(1, .97, r) * saturate(v.color.a) * a;
    float3 c = lerp(v.color.rgb, v.color.rgb * .4 + lum(v.color.rgb) * .8, saturate(edge) * .6);
    return float4(c * k, saturate(k) * .1);
}
