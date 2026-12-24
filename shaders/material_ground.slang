// Boden: Neuschnee, Harsch, Eis, festgetretener Schnee, Erde und Asche, Moosteppich, Fels an Steilhängen.
#pragma once
#include "ground_maps.slang"
#include "ground_plan.slang"
#include "material_hex.slang"
#include "material_moss.slang"
#include "material_snow.slang"

/// Grundlage ohne sichtbare Wiederholung
void ground_base(inout Work w, float2 p, float2 px, float2 py, float3 vt) {
    w.s = hex_surf(w.m.a, p * w.m.a.tile, px * w.m.a.tile, py * w.m.a.tile, vt, w.dist);
    w.s.n = normalize(w.s.n);
    w.s.base *= .94 + .12 * fbm3(float3(p * .9, 9), 2);
}
/// Kein Schnee ist überall gleich: alter und frischer Schnee, vom Wind geriffelter Harsch, vereiste Stellen
void ground_weather(inout Work w, float2 p, bool schnee) {
    if (w.m.wear <= 0) return;
    float alt = fbm3(float3(p * .045, 1), 3), fl = fbm3(float3(p * .19, 5), 4);
    float3 fleck = lerp(schnee ? float3(.74, .80, .90) : float3(.86, .80, .72),
        schnee ? float3(1.03, 1.01, .98) : float3(1.08, 1.05, .96), smoothstep(.30, .62, alt * .6 + fl * .4));
    w.s.base *= lerp(float3(1), fleck, w.m.wear);
    float harsch = !schnee ? 0 : smoothstep(.50, .60, fbm3(float3(p * .13 + 7, 2), 4) + (fl - .5) * .25) * w.m.wear;
    if (harsch > .01) {
        float2 wd = float2(.93, .37);
        float ph = dot(p, wd) * 21 + fbm3(float3(p * 1.3, 4), 3) * 13, sharp = sin(ph + .7 * sin(ph));
        float fade = smoothstep(38, 9, w.dist) * harsch;
        w.s.n.xy += wd * sharp * .20 * fade;
        w.s.base *= 1 - .10 * fade * (.5 - .5 * sin(ph + 1.2));
        w.s.rough = lerp(w.s.rough, .46, harsch * .6);
        w.sparkle *= 1 - harsch * .6;
    }
    float eis = !schnee ? 0 : smoothstep(.605, .66, fbm3(float3(p * .33 + 23, 3), 4));
    eis *= smoothstep(.80, .93, w.n.y) * w.m.wear;
    if (eis > .01) {
        float g = eis * smoothstep(.65, .35, w.s.height);
        w.s.base = lerp(w.s.base, float3(.50, .63, .74), g * .75);
        w.s.rough = lerp(w.s.rough, .16, g);
        w.s.n = normalize(lerp(w.s.n, float3(0, 0, 1), g * .7));
    }
}
/// Festgetretener Schnee
void ground_packed(inout Work w, float2 p, float2 px, float2 py, float pack) {
    if (!peeks(w.s.height, pack * .85, 3)) return;
    Layer pk = snow_layer(w.f->packed_base, w.f->packed_norm, w.f->packed_orm, .62);
    Surf q = fetch(pk, p * pk.tile, px * pk.tile, py * pk.tile);
    float k = height_blend(w.s.height, q.height, pack * .85, 3);
    w.s = mix_surf(w.s, q, k);
    w.sparkle *= 1 - k * .7;
}
/// Zweite Lage: Erde, Pflaster oder Asche mit Glut
void ground_second(inout Work w, VOut v, float2 p, float2 px, float2 py, float3 vt, bool schnee) {
    float under = w.s.height * .7 + .3, k = 0;
    Surf q = w.s;
    if (peeks(under, v.color.g, 4)) {
        q = hex_surf(w.m.b, p * w.m.b.tile, px * w.m.b.tile, py * w.m.b.tile, vt, w.dist);
        k = height_blend(under, q.height, v.color.g, 4);
    }
    // Am Rand taut der Schnee: dunkler und nasser
    float wet = saturate(v.color.g * 2.2) * (1 - k);
    w.s.base *= lerp(float3(1), schnee ? float3(.62, .70, .80) : float3(.72, .66, .58), wet);
    w.s.rough = lerp(w.s.rough, schnee ? .22 : .6, wet * .8);
    w.s = mix_surf(w.s, q, k);
    w.sss *= 1 - k;
    w.sparkle *= 1 - k;
    if (v.color.a > 0 && k > 0) {
        float gl =
            q.mask * k * v.color.a * (.55 + .45 * sin(w.f->time * 1.7 + vnoise(float3(p * 9, w.f->time * .5)) * 9));
        w.emissive += float3(9, 1.9, .16) * gl * w.i->glow;
    }
}
/// Moosteppich: wächst zuerst in den Mulden der Textur
void ground_moss(inout Work w, VOut v) {
    float mid = fbm_seen(v.place * 4.3 + 11, 3, foot_of(w.wx, w.wy) * 4.3);
    float k = height_blend(w.s.height, .52, saturate(v.color.b * 1.15 + (mid - .5) * .8), 4) * w.m.moss
        * (1 - smoothstep(.2, .7, v.color.g));
    if (k > .01 && peeks(w.s.height, saturate(k), 5)) {
        Surf q = moss_at(w.f, v.place, w.n, w.wx, w.wy, w.dist, mid);
        float3 mx = normalize(float3(1, 0, 0) - w.n * w.n.x), md = q.n - w.n;
        k = height_blend(w.s.height, q.height, saturate(k), 5);
        w.s.base = lerp(w.s.base, q.base * 1.15, k);
        w.s.rough = lerp(w.s.rough, q.rough, k);
        w.s.ao = lerp(w.s.ao, q.ao, k);
        w.sss = max(w.sss, .35 * k);
        w.s.height = lerp(w.s.height, q.height, k);
        w.s.n = normalize(lerp(w.s.n, float3(dot(md, mx), dot(md, cross(mx, w.n)), max(dot(q.n, w.n), .1)), k));
    }
}
/// Steile Stellen: Fels bricht durch, auf seinen Absätzen bleibt Schnee liegen
void ground_rock(inout Work w, VOut v, bool schnee, float steep) {
    if (!peeks(w.s.height, steep, 3)) return;
    Surf q = biplanar(w.m.c, v.place, w.n, w.wx, w.wy);
    if (w.dist < 38) {
        Layer l = w.m.c;
        l.tile *= 3.7;
        detail(q, l, v.place + 5, w.n, w.wx, w.wy, w.dist, 1);
    }
    // Dunkle Wasserbahnen und Bewuchs
    float bahn = smoothstep(.52, .70, fbm_seen(v.place * float3(.9, .07, .9), 3, foot_of(w.wx, w.wy) * .9));
    q.base *= lerp(1, .52, bahn * .8);
    q.rough = lerp(q.rough, .5, bahn * .5);
    // Die Verdeckung sitzt an den Ecken des Höhenfelds und zieht sich am Hang in die Länge: hier zählt sie kaum
    if (w.m.moss > 0 && w.dist < 160)
        grow(w.f, q, v.place, w.n, w.wx, w.wy, lerp(.8, v.color.r, .2), w.m.moss, w.dist, schnee ? .75 : .12,
            smoothstep(160, 110, w.dist));
    float ledge = smoothstep(.62, .80, q.n.y + (q.height - .5) * -.3);
    float k = height_blend(w.s.height, q.height, steep, 3) * (1 - ledge * .92);
    w.s = mix_surf(w.s, q, k);
    w.sss *= 1 - k;
    w.sparkle *= 1 - k;
}
/// Alle Schichten übereinander, zuerst die Spuren im Schnee
void ground(inout Work w, VOut v) {
    float2 p = v.world.xz;
    float2 tr = trail(w.f, p);
    float e = .035;
    float2 g = float2(trail(w.f, p + float2(e, 0)).x - trail(w.f, p - float2(e, 0)).x,
                   trail(w.f, p + float2(0, e)).x - trail(w.f, p - float2(0, e)).x)
        / (2 * e);
    w.n = normalize(w.n + float3(g.x, 0, g.y));
    p = v.place.xz;
    float2 px = w.wx.xz, py = w.wy.xz;
    float3 vt = float3(w.view.x, w.view.z, w.view.y);
    ground_base(w, p, px, py, vt);
    w.sparkle = w.m.sparkle * w.s.mask;
    bool schnee = w.m.sparkle > 0; // Wiese und Erde bekommen weder Harsch noch Eis
    ground_weather(w, p, schnee);
    float pack = schnee ? max(tr.y, v.color.b) : 0;
    if (pack > .01) ground_packed(w, p, px, py, pack);
    ground_plan(w, v);
    if (v.color.g > .01) ground_second(w, v, p, px, py, vt, schnee);
    // Von oben projiziert zieht sich die Höhe am Hang zu Streifen: dort zählt sie nicht mehr
    w.s.height = lerp(w.s.height, .5, smoothstep(.93, .74, w.n.y));
    if (!schnee && v.color.b > .02) ground_moss(w, v);
    w.s.n = normalize(w.s.n);
    // Ebene xz: Tangente x, Bitangente z
    float3 tx = normalize(float3(1, 0, 0) - w.n * w.n.x), bz = cross(tx, w.n);
    w.s.n = normalize(tx * w.s.n.x + bz * w.s.n.y + w.n * w.s.n.z);
    float steep = 0;
    if (w.m.c.tile > 0)
        steep = smoothstep(.86, .60, w.n.y + (fbm_seen(v.place * .55, 3, foot_of(w.wx, w.wy) * .55) - .5) * .22);
    if (steep > .01) ground_rock(w, v, schnee, steep);
    w.s.ao *= v.color.r;
    ground_colors(w, v);
    w.s.base *= lerp(1, .9, tr.y);
    w.s.ao *= pit_open(w.f, v.world.xz, tr.x);
}
