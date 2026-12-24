// Eine Materiallage lesen: Texturen, Tiefe in der Textur, Projektion ohne UV, und wie sich zwei Lagen mischen.
#pragma once
#include "common.slang"
#include "math.slang"
#include "material_hex.slang"
#include "material_pixel.slang"
#include "noise.slang"

/// Abstand des Bildpunkts vom Auge, setzt shade(). Strahlen lassen ihn auf 0
static float AWAY = 0;
/// Texturen einer Lage lesen. dx, dy: Zuwachs je Bildpunkt
Surf fetch(Layer l, float2 uv, float2 dx, float2 dy) {
    Surf s;
    float4 b = T2[NonUniformResourceIndex(l.base)].SampleGrad(S_ANISO, uv, dx, dy);
    float2 e = T2[NonUniformResourceIndex(l.norm)].SampleGrad(S_ANISO, uv, dx, dy).xy * 2 - 1;
    float4 o = T2[NonUniformResourceIndex(l.orm)].SampleGrad(S_ANISO, uv, dx, dy);
    s.base = b.rgb * l.tint.rgb;
    s.height = b.a;
    if (l.bump_far > 0) e *= smoothstep(l.bump_far, l.bump_far * .25, AWAY);
    s.n = float3(e * l.bump, sqrt(saturate(1 - dot(e, e))));
    s.ao = o.r;
    s.rough = o.g * l.rough;
    s.metal = o.b * l.metal;
    s.mask = o.a;
    return s;
}

/// Echte Tiefe in der Textur: Sehstrahl durch das Höhenfeld verfolgen
float2 parallax(Layer l, float2 uv, float2 dx, float2 dy, float3 v, float dist) {
    float k = l.pom * l.tile * smoothstep(14, 5, dist);
    if (k <= 0) return uv;
    int n = int(lerp(20, 7, saturate(v.z)));
    float2 step = -v.xy / max(v.z, .22) * k / n;
    float h = 1, dh = 1.0 / n;
    float2 p = uv;
    float last = 1;
    float lod = max(0, .5 * log2(max(dot(dx, dx), dot(dy, dy)) * sq(tex_size(l.base))));
    for (int i = 0; i < n; i++) {
        float t = T2[NonUniformResourceIndex(l.base)].SampleLevel(S_REPEAT, p, lod).a;
        if (t >= h) {
            float w = (t - h) / max((t - h) + (h + dh - last), 1e-4);
            return p - step * w;
        }
        last = t;
        p += step;
        h -= dh;
    }
    return p;
}

static const uint P_FREE = 1; // `hex` der Lage beachten: ohne sichtbare Wiederholung
static const uint P_UPRIGHT = 2; // oben im Bild ist oben am Modell, auf jeder Wand
static const uint P_DEEP = 4; // `depth` der Lage beachten, dann gilt SIGHT. Nur im größeren Durchgang
/// Blick zur Kamera im Raum der Projektion, und wie weit sie weg ist
static float4 SIGHT = 0;
/// Eine Seite der Projektion. eye: Blick in ihrer Ebene, für P_DEEP
Surf side(Layer l, float2 uv, float2 dx, float2 dy, uint how, float3 eye) {
    bool deep = RICH && (how & P_DEEP) != 0;
    if ((how & P_FREE) != 0 && l.hex >= 0) {
        Hex h = hex_pick(l, uv);
        if (deep) uv = hex_deep(l, h, uv, dx, dy, eye, SIGHT.w);
        return hex_fetch(l, h, uv, dx, dy);
    }
    if (deep) uv = parallax(l, uv, dx, dy, eye, SIGHT.w);
    return fetch(l, uv, dx, dy);
}
/// Projektion entlang der beiden stärksten Achsen: keine UV-Nähte, halb so teuer wie drei Achsen. `how`: siehe P_
Surf biplanar(Layer l, float3 p, float3 n, float3 dpx, float3 dpy, uint how = 0) {
    float3 a = abs(n);
    int3 ma = a.x > a.y && a.x > a.z ? int3(0, 1, 2) : a.y > a.z ? int3(1, 0, 2) : int3(2, 0, 1);
    int e = (ma.x + 1) % 3, g = (ma.x + 2) % 3;
    if (a[g] > a[e]) e = g;
    int3 me = e == 0 ? int3(0, 1, 2) : e == 1 ? int3(1, 0, 2) : int3(2, 0, 1);
    float up = 1, ue = 1;
    if ((how & P_UPRIGHT) != 0) {
        // Ziegel liegen auch auf der Wand nach x waagerecht, und Rinnsale laufen hinab
        if (ma.x == 0) ma = int3(0, 2, 1);
        if (me.x == 0) me = int3(0, 2, 1);
        up = ma.z == 1 ? -1 : 1;
        ue = me.z == 1 ? -1 : 1;
    }
    Surf s = side(l, float2(p[ma.y], p[ma.z] * up) * l.tile, float2(dpx[ma.y], dpx[ma.z] * up) * l.tile,
        float2(dpy[ma.y], dpy[ma.z] * up) * l.tile, how,
        float3(SIGHT[ma.y], SIGHT[ma.z] * up, n[ma.x] < 0 ? -SIGHT[ma.x] : SIGHT[ma.x]));
    // Zeigt die Fläche fast genau eine Achse entlang, wöge die zweite unten immer null: Dann liest sie auch niemand.
    // Das sind die meisten Wände und Böden
    if (a[ma.x] > .79 && a[me.x] <= .5773) {
        float3 m = 0;
        m[ma.y] = s.n.x;
        m[ma.z] = s.n.y * up;
        s.n = normalize(n + m);
        return s;
    }
    float2 w = saturate((float2(a[ma.x], a[me.x]) - .5773) / (1 - .5773));
    w = pow(w, 1.0 / 1.5) + 1e-4;
    // Unten zählt die höhere Seite allein, sobald die andere mehr als .25 darunter liegt. Reicht dieser auch die größte
    // Höhe nicht, liest sie niemand
    if (SPARE_SIDE && 1 + w.y * 2 <= s.height + w.x * 2 - .25) {
        float3 m = 0;
        m[ma.y] = s.n.x;
        m[ma.z] = s.n.y * up;
        s.n = normalize(n + m);
        return s;
    }
    // Wo die zweite Achse nichts beiträgt, braucht sie auch keine Tiefe
    if (a[me.x] <= .5773) how &= ~P_DEEP;
    Surf t = side(l, float2(p[me.y], p[me.z] * ue) * l.tile + .37, float2(dpx[me.y], dpx[me.z] * ue) * l.tile,
        float2(dpy[me.y], dpy[me.z] * ue) * l.tile, how,
        float3(SIGHT[me.y], SIGHT[me.z] * ue, n[me.x] < 0 ? -SIGHT[me.x] : SIGHT[me.x]));
    // Höhe entscheidet mit, dadurch greifen die Flächen ineinander statt zu verschwimmen
    float hs = s.height + w.x * 2, ht = t.height + w.y * 2, mx = max(hs, ht) - .25;
    w = max(float2(hs, ht) - mx, 0);
    w /= w.x + w.y;
    // Tangenten-Normalen in die jeweilige Ebene drehen
    float3 ns = 0, nt = 0;
    ns[ma.y] = s.n.x;
    ns[ma.z] = s.n.y * up;
    nt[me.y] = t.n.x;
    nt[me.z] = t.n.y * ue;
    Surf o;
    o.base = s.base * w.x + t.base * w.y;
    o.height = s.height * w.x + t.height * w.y;
    o.n = normalize(n + ns * w.x + nt * w.y);
    o.ao = s.ao * w.x + t.ao * w.y;
    o.rough = s.rough * w.x + t.rough * w.y;
    o.metal = s.metal * w.x + t.metal * w.y;
    o.mask = s.mask * w.x + t.mask * w.y;
    return o;
}

/// Materiallage ohne UV: Projektion im Ruhezustand, dazu feine Struktur aus der Nähe und große Flecken aus der Ferne
Surf project(Layer l, uint flags, VOut v, Work w) {
    float3 dx = w.lx, dy = w.ly;
    float3 r = normalize(v.rest), p = v.local;
    float3x3 F = float3x3(1, 0, 0, 0, 1, 0, 0, 0, 1);
    bool grain = (flags & M_GRAIN) != 0 && v.uv.x > 1.5;
    if (grain) {
        // Holz: Achsen so drehen, dass die Fasern am Balken entlanglaufen.
        // Nachbarbalken bekommen andere Stellen der Textur.
        float3 g = normalize(oct_dec(v.uv - 3));
        float3 a = normalize(cross(g, abs(g.y) > .8 ? float3(1, 0, 0) : float3(0, 1, 0)));
        F = float3x3(a, cross(g, a), g);
        p = mul(F, p);
        dx = mul(F, dx);
        dy = mul(F, dy);
        r = mul(F, r);
    }
    uint deep = 0;
    if (RICH && l.pom > 0 && w.dist < 14 && w.i->skinned == nullptr) {
        float3 e = w.view.x * w.i->m0.xyz + w.view.y * w.i->m1.xyz + w.view.z * w.i->m2.xyz;
        if (grain) e = mul(F, e);
        SIGHT = float4(normalize(e), w.dist);
        deep = P_DEEP;
    }
    Surf s = biplanar(l, p, r, dx, dy, (grain ? P_FREE : P_FREE | P_UPRIGHT) | deep);
    if (grain) s.base *= lerp(1, .62, smoothstep(.6, .9, abs(r.z)));
    float near = smoothstep(5, 1.4, w.dist * l.tile) * l.tint.a;
    if (near > .02) {
        // Derselbe Satz noch einmal viel feiner: Poren und Krümel, wo die Grundlage unscharf würde
        Layer q = l;
        q.tile = l.tile * 5.3;
        q.bump = l.bump * .75;
        Surf d = biplanar(q, p + 3.7, r, dx, dy);
        s.n = normalize(s.n + (d.n - r) * near * .8);
        s.base *= lerp(1, .72 + .56 * d.height, near * .7);
        s.ao *= lerp(1, d.ao, near * .6);
        s.rough = saturate(s.rough + (d.rough - s.rough) * near * .3);
    }
    if (l.tint.a > 0) {
        float big = fbm_seen(p * l.tile * .31 + 5, 3, foot_of(dx, dy) * l.tile * .31);
        s.base *= 1 + (big - .5) * .55 * l.tint.a;
        s.rough = saturate(s.rough + (big - .5) * .16 * l.tint.a);
    }
    if (grain) {
        s.n = mul(s.n, F);
        r = mul(r, F);
    }
    if (w.i->skinned != nullptr) {
        // Aus dem Ruhezustand in die Haltung drehen
        float3 rt = normalize(v.rest_t - r * dot(r, v.rest_t)), rb = cross(r, rt);
        float s3 = v.tangent.w;
        s.n = normalize(w.t * dot(s.n, rt) + w.b * s3 * dot(s.n, rb) + w.n * dot(s.n, r));
    } else
        s.n = normalize(float3(dot(w.i->m0.xyz, s.n), dot(w.i->m1.xyz, s.n), dot(w.i->m2.xyz, s.n)));
    return s;
}

/// Zwei Oberflächen mischen, t = 1 ist b
Surf mix_surf(Surf a, Surf b, float t) {
    Surf o;
    o.base = lerp(a.base, b.base, t);
    o.height = lerp(a.height, b.height, t);
    o.n = normalize(lerp(a.n, b.n, t));
    o.ao = lerp(a.ao, b.ao, t);
    o.rough = lerp(a.rough, b.rough, t);
    o.metal = lerp(a.metal, b.metal, t);
    o.mask = lerp(a.mask, b.mask, t);
    return o;
}
/// Übergang nach Höhe: Schnee füllt zuerst Fugen, Gold bleibt auf Kanten stehen
float height_blend(float ha, float hb, float t, float sharp) {
    return saturate((t * 2 - 1 + (hb - ha) * (1 - abs(t * 2 - 1))) * sharp * .5 + .5);
}
/// Schaut die obere Lage hier überhaupt heraus? Ihre Höhe ist nie größer als 1: Reicht auch die nicht, liest niemand
/// ihre Texturen
bool peeks(float ha, float t, float sharp) { return !SPARE_HIDDEN || height_blend(ha, 1, t, sharp) > 0; }

/// Zweite, feine Struktur über einer gescannten Fläche. Farbe relativ zum Mittel der Textur: Der Scan behält seinen Ton
void detail(inout Surf s, Layer l, float3 p, float3 n, float3 dx, float3 dy, float dist, float turn) {
    float3 mean = max(T2[NonUniformResourceIndex(l.base)].SampleLevel(S_REPEAT, float2(.5), 12).rgb * l.tint.rgb, .01);
    float3 add = 0;
    float k = smoothstep(38, 14, dist) * .85;
    if (k > .01) {
        Surf q = biplanar(l, p, n, dx, dy);
        add += (q.n - n) * k * 1.9;
        float3 v = lerp(float3(lum(q.base) / lum(mean)), q.base / mean, .45);
        s.base *= lerp(float3(1), clamp(pow(v, 1.35), .22, 2.2), k);
        s.ao *= lerp(1, q.ao, k * .8);
        s.height = lerp(s.height, q.height, k * .6);
        s.rough = saturate(s.rough + (q.rough - .75) * .5 * k);
    }
    k = smoothstep(9, 2.5, dist);
    if (k > .01) {
        // Noch einmal gedreht und viel kleiner: Körner, Risse und Poren bis auf Millimeter
        l.tile *= 4.7;
        Surf q = biplanar(l, p + 3.7, n, dx, dy);
        add += (q.n - n) * k * .9;
        s.base *= lerp(1, clamp(lum(q.base) / lum(mean), .35, 1.9), k * .75);
        s.ao *= lerp(1, q.ao, k * .7);
        s.height = saturate(s.height + (q.height - .5) * .3 * k);
    }
    s.n = normalize(s.n + add * turn);
}
