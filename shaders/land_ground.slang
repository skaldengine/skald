// Die Böden einer Stelle: höchstens drei, jeder ohne sichtbare Wiederholung, über die Höhe ihrer Steine ineinander
// gemischt. Rechnet in der Welt, nicht in der Ebene der Textur.
#pragma once
#include "land_turf.slang"
#include "land_types.slang"
#include "material_hex.slang"
#ifdef OWN
#include "own_material.slang"
#endif

/// Von oben gesehen, Normale danach in der Welt
Surf land_flat(Layer l, Work w, float3 p, float tile) {
    float3 vt = float3(w.view.x, w.view.z, w.view.y);
    Surf s = hex_surf(l, p.xz * tile, w.wx.xz * tile, w.wy.xz * tile, vt, w.dist);
    float3 tx = normalize(float3(1, 0, 0) - w.n * w.n.x), bz = cross(tx, w.n);
    s.n = normalize(tx * s.n.x + bz * s.n.y + w.n * s.n.z);
    // Von oben projiziert zieht sich die Höhe am Hang zu Streifen: dort zählt sie nicht mehr
    s.height = lerp(s.height, .5, smoothstep(.93, .74, w.n.y));
    return s;
}
/// Zweites blaues Rauschen des Bildpunkts, setzt land_pixel(). DITHER wählt schon die Zelle der Textur
static float LEAN = .5;
/// Von oben, an steilen Stellen von der Seite: Eine Böschung zöge sonst alles zu Streifen. Dazwischen würfelt jeder
/// Bildpunkt, statt beides zu lesen: Bis rund 35 Grad zeigen beide Wege dieselbe Textur an derselben Stelle
Surf land_side(Layer l, Work w, float3 p, bool sides) {
    if (sides || LEAN < smoothstep(.9, .78, w.n.y)) return biplanar(l, p, w.n, w.wx, w.wy, P_FREE);
    return land_flat(l, w, p, l.tile);
}
/// Ein Boden. In der Ferne dieselbe Textur viel größer, sonst sieht man ihre Kacheln als Raster
Surf land_layer(Layer l, Work w, float3 p, bool sides) {
    float far = smoothstep(45, 130, w.dist * l.tile * 2);
    Surf s = {};
    if (far < .99) {
        s = land_side(l, w, p, sides);
        // Körner und Risse, wo man davorsteht. detail() endet bei 38 m, hier soll es schon bei 24 auslaufen
        if (w.dist < 24) detail(s, l, p + 5, w.n, w.wx, w.wy, max(w.dist + 6, w.dist * 1.584), sides ? 1 : .5);
    }
    if (far > .01) {
        Layer q = l;
        q.tile *= .17;
        q.pom = 0;
        Surf t = land_side(q, w, p, sides);
        if (far < .99)
            s = mix_surf(s, t, far);
        else
            s = t;
    }
    return s;
}
/// Fels: Schichten, dunkle Wasserbahnen. foot: Breite eines Bildpunkts in Metern. Ferne Wände flimmerten sonst
void land_rock(inout Surf s, float3 p, float3 n, float foot) {
    float bend = fbm3(p * .011, 3) * 9;
    float band = vnoise_seen(float3(p.xz * .02, p.y * .31 + bend), foot * .4) * .6
        + vnoise_seen(float3(p.xz * .05, p.y * 1.3 + bend * 3), foot * 1.6) * .4;
    s.base *= lerp(.74, 1.24, band);
    float run = smoothstep(.52, .70, fbm_seen(p * float3(.32, .03, .32), 3, foot * .32)) * smoothstep(.75, .5, n.y);
    s.base *= lerp(1, .58, run * .75);
    s.rough = lerp(s.rough, .55, run * .4);
}
/// Schreibt Oberfläche, Material des stärksten Bodens und dessen Eigenheiten in `w`. Rückgabe: wie gern Wasser steht
float land_ground(inout Work w, VOut v, View<LandLook> l, float part[8], float moist) {
    // Die drei stärksten. Vom vierten wird sein Anteil allen abgezogen, dann sieht niemand ihn gehen
    uint k[3] = { 0, 0, 0 };
    float a[4] = { 0, 0, 0, 0 };
    for (uint i = 0; i < 8; i++) {
        float x = part[i];
        if (x > a[0]) {
            a[3] = a[2]; a[2] = a[1]; a[1] = a[0]; a[0] = x;
            k[2] = k[1]; k[1] = k[0]; k[0] = i;
        } else if (x > a[1]) {
            a[3] = a[2]; a[2] = a[1]; a[1] = x;
            k[2] = k[1]; k[1] = i;
        } else if (x > a[2]) {
            a[3] = a[2]; a[2] = x;
            k[2] = i;
        } else if (x > a[3])
            a[3] = x;
    }
    float3 p = v.place;
    w.m = w.f.materials[l.ids[k[0]]];
    float sum = 0, wet = 0;
    // Zwischen zwei Ecken der Kachel ginge ein Boden gleichmäßig in den anderen über: nah zerfällt der Rand in Flecken
    // von der Größe eines Schritts und einer Hand
    float torn = 0;
    if (a[1] > a[3] && w.dist < 90) {
        torn = (vnoise(float3(p.xz * 1.9, 3)) * .6 + vnoise(float3(p.xz * 5.7, 8)) * .4 - .5)
            * 2.4 * smoothstep(90, 45, w.dist);
        // Wo zwei die Plätze tauschen, darf nichts springen
        torn *= saturate((a[1] - a[2]) / (a[1] - a[3]) * 3) * (k[1] > k[0] ? 1 : -1);
    }
    w.sparkle = w.sss = 0;
    for (uint i = 0; i < 3; i++) {
        float x = a[i] - a[3];
        if (i > 0 && x < .03) break;
        MaterialView m = view(w.f.materials, l.ids[k[i]]);
        float4 g = l.ground[k[i]];
        sum += x;
        // In der Mitte des Übergangs am stärksten, an seinen Enden gar nicht
        float q = x / sum;
        if (i == 1) q = saturate(q + torn * q * (1 - q));
        if (i > 0 && !peeks(w.s.height, q, 1 / g.x)) continue;
        Surf s = land_layer(m.a, w, p, g.z > 0);
        if (g.z > 0) land_rock(s, p, w.n, foot_of(w.wx, w.wy));
#ifdef OWN
        float3 glow = own_ground(w, v.world, l.ids[k[i]], s);
#endif
        float turf = far_turf(s, w, l, k[i]);
        float t = i == 0 ? 1 : height_blend(w.s.height, s.height, q, 1 / g.x);
        if (i == 0)
            w.s = s;
        else
            w.s = mix_surf(w.s, s, t);
        w.sparkle = lerp(w.sparkle, m.sparkle * s.mask, t);
        w.sss = lerp(w.sss, lerp(m.sss, .35, turf), t);
#ifdef OWN
        w.emissive = lerp(w.emissive, glow, t);
#endif
        wet = lerp(wet, g.y, t);
    }
    // Große Flecken: nichts ist über hundert Meter gleich. Feuchtes ist dunkler und satter
    float big = fbm3(float3(p.xz * .0065, 1), 3), mid = fbm3(float3(p.xz * .052, 6), 3);
    bool snow = w.m.sparkle > 0;
    w.s.base *= lerp(snow ? .92 : .72, snow ? 1.04 : 1.26, saturate(big * .7 + mid * .55));
    if (!snow) {
        w.s.base *= lerp(float3(1.08, 1.01, .86), float3(.84, .92, .82), saturate(moist * 1.2 + (mid - .45) * .6));
        float film = wet * smoothstep(.45, .9, moist + (mid - .45) - (w.s.height - .5) * .5);
        w.s.base *= lerp(1, .5, film);
        w.s.rough = lerp(w.s.rough, .22, film);
    }
    return saturate(wet);
}
