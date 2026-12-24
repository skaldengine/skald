// Licht an der Oberfläche: Sonne, Brechung mit Lichtnetz am Grund, Spiegelung, Licht auf dem Schaum.
#pragma once
#include "ambient.slang"
#include "brdf.slang"
#include "noise.slang"
#include "sky.slang"
#include "trace.slang"
#include "water_dress.slang"
#include "water_foam.slang"

/// Glanz der Sonne auf glattem Wasser
float ggx_sun(float3 n, float3 v, float3 l, float a) {
    float3 h = normalize(v + l);
    float nl = saturate(dot(n, l)), nv = max(dot(n, v), .02);
    return nl * d_ggx(saturate(dot(n, h)), a) * v_smith(nv, nl, a) * (.02 + .98 * pow(1 - saturate(dot(v, h)), 5));
}

/// Wie viel Sonne ankommt. fall: Im Fall streut das Wasser das Licht, Schattenkanten laufen weich aus
float sun_on_water(Frame* f, Spot s, float3 o, float fall, float2 bl) {
    float3 tt, bb;
    basis(f->sun_dir, tt, bb);
    float rr = sqrt(bl.x) * f->sun_radius * .5;
    float3 sd = normalize(f->sun_dir + tt * rr * cos(6.2832 * bl.y) + bb * rr * sin(6.2832 * bl.y));
    float3 quer = float3(-s.flow.y, 0, s.flow.x) / max(length(s.flow), .1);
    float sun = 0, clear = cloud_shade(f, s.p);
    if (!sunny(f, clear)) return 0;
    uint sn = fall > .05 ? uint4(1, 2, 4, 4)[f->water - 1] : 1;
    for (uint i = 0; i < sn; i++) {
        float2 bs = frac(blue2(f, uint2(s.px), 12) + float2(i * .5 + .25, i * .25)) - .5;
        float3 versatz = (quer * bs.x * 1.3 + float3(0, bs.y * 2.2, 0)) * fall;
        sun += shadowed(f, o + versatz, sd, .01, 300, 1) ? 0 : 1. / sn;
    }
    return sun * clear;
}

/// Was unter der Oberfläche zu sehen ist
struct Below {
    float3 c;
    float way; // Weg des Blicks durchs Wasser
    float deep; // Tiefe unter der Oberfläche
};
/// Wellen bündeln das Sonnenlicht am Grund: Krümmung mal Tiefe sagt, wie stark
float caustics(Frame* f, Spot s, float3 at, float deep, float2 uv, float waves) {
    float2 cp = at.xz + f->sun_dir.xz / max(f->sun_dir.y, .2) * deep;
    Wave cw = flow_waves(cp, s.flow, max(s.pxm, deep * .012), max(waves, .5) * 1.25);
    float fk = clamp(1 / max(abs(1 + cw.lap * deep * .30), .16), .3, 5);
    float hell = T2[pc.s->sun].SampleLevel(S_LINEAR, uv, 0).x;
    float anteil = hell * lum(f->sun_color) * .32 / (hell * lum(f->sun_color) * .32 + lum(f->ambient) + 1e-4);
    return lerp(1, fk, anteil * smoothstep(.02, .25, deep) * exp(-deep * .25));
}
/// Dasselbe für bewegtes Wasser, aus der wirklichen Oberfläche: Jeder Strahl landet am Grund verschoben. Wie sehr sich
/// die Flächen dabei stauchen, ist die Helligkeit. h: Neigung aller Wellen an einer Stelle
float2 bend(Spot s, float2 p, float px, float waves) {
    float2 g = waves_at(p, px, waves).slope + ring_slope(p) * 1.5;
    return s.fine ? g + level_slope(p) : g;
}
float caustics_live(Frame* f, Spot s, float3 at, float deep, float2 uv, float waves) {
    float2 p = at.xz + f->sun_dir.xz / max(f->sun_dir.y, .2) * deep * .75;
    // Die Sonne ist keine Punktquelle: Je tiefer, desto weicher
    float e = max(max(s.pxm, .012), deep * .010), k = min(deep, 5) * .25;
    waves = max(waves, .35) * 1.3;
    float2 xx = (bend(s, p + float2(e, 0), e, waves) - bend(s, p - float2(e, 0), e, waves)) / (2 * e);
    float2 zz = (bend(s, p + float2(0, e), e, waves) - bend(s, p - float2(0, e), e, waves)) / (2 * e);
    float j = (1 - k * xx.x) * (1 - k * zz.y) - k * k * xx.y * zz.x;
    float hell = clamp(1 / max(abs(j), .12), .35, 6);
    float sun = T2[pc.s->sun].SampleLevel(S_LINEAR, uv, 0).x * lum(f->sun_color) * .32;
    return lerp(1, hell, sun / (sun + lum(f->ambient) + 1e-4) * smoothstep(.01, .2, deep) * exp(-deep * .16));
}
/// Brechung: das Bild dahinter, verschoben, vom Nebel davor befreit und vom Lichtnetz überzogen
Below refraction(Frame* f, Spot s, float3 n, float waves) {
    float3 rn = normalize(mul((float3x3)f->view, n - s.n));
    float2 off = rn.xy * saturate(s.thick * .8) * .13 / (1 + s.dist * .06) * smoothstep(.6, .3, s.steep);
    float2 ru = clamp(s.uv + off, f->res_inv, 1 - f->res_inv);
    float rz = T2[pc.s->depth].SampleLevel(S_POINT, ru, 0).x;
    if (rz > s.z) { // Dort liegt etwas vor dem Wasser
        ru = s.uv;
        rz = s.bed_z;
    }
    float3 rp = rz > 0 ? world_of(f, ru, rz) : s.p + s.d * 60;
    Below b;
    b.way = length(rp - s.p);
    b.deep = max(s.p.y - rp.y, 0);
    b.c = T2[pc.s->hdr_in].SampleLevel(S_LINEAR, ru, 0).rgb;
    float bvz = rz > 0 ? f->near / rz : f->fog_far;
    // Hinter einem Vorhang aus Wasser steht wieder Luft: Nur der Nebel davor kommt später noch einmal dazu
    if (s.steep > .5) bvz = min(bvz, f->near / s.z);
    float4 fb = T3[pc.s->fog].SampleLevel(S_LINEAR, float3(ru, pow(saturate(bvz / f->fog_far), 1 / 2.2)), 0);
    b.c = max(b.c - fb.rgb, 0) / max(fb.a, .05);
    if (rz > 0 && b.deep > .02 && s.steep < .4)
        b.c *= s.live ? caustics_live(f, s, rp, b.deep, ru, waves) : caustics(f, s, rp, b.deep, ru, waves);
    return b;
}

/// Farbe des Wassers selbst: verschluckt Licht auf dem Weg, streut es und trägt Luftblasen
float3 body(Frame* f, Spot s, Dress w, Below b, Foam m, float3 sun) {
    float lang = b.way + b.deep * .7;
    float3 tr = exp(-w.absorb * lang), sc = 1 - exp(-w.murk * lang);
    float ph = .6 + 1.6 * pow(saturate(dot(s.d, f->sun_dir)), 4);
    float3 innen = w.color * (sun * .30 * ph + ambient_down(f, s.p)) * (float3(.4) + .6 * tr);
    float3 c = b.c * tr * (1 - sc) + innen * sc;
    // Luftblasen unter der Oberfläche: Wildwasser ist milchig hell
    if (m.amount > .02 && s.steep < .6) {
        float3 milch = (w.color * 1.1 + float3(.115, .158, .148))
            * (sun * saturate(f->sun_dir.y) / PI + ambient_down(f, s.p));
        c = lerp(c, milch, smoothstep(0, 1, m.cloud) * smoothstep(.02, .25, m.amount) * .55 * (1 - exp(-s.thick * 5)));
    }
    return c;
}

/// Spiegelbild. rough: Neigung unsichtbarer Wellen des Meeres im Quadrat. back: Blick von unten gegen die Oberfläche
float3 mirror(Frame* f, Spot s, float3 o, float3 n, float waves, float rough, bool back, inout uint r, float2 bl) {
    // Unaufgelöste Wellen verbreitern das Spiegelbild
    float a = .02 + .09 * smoothstep(10, 160, s.dist) * waves;
    a = max(a, min(sqrt(rough) * 2.4, .4));
    float3 q = reflect(s.d, normalize(n + (bl.y - .5) * float3(a, 0, 0) + (bl.x - .5) * float3(0, 0, a)));
    if (!back && q.y < .01 && s.steep < .4) q = normalize(float3(q.x, .01 + abs(q.y) * .2, q.z));
    Hit h;
    float3 c = trace_lit(f, o, q, float4(50, 100, 160, 240)[f->water - 1], .004 + a * .2, 1, true, r, h);
    float3 shine;
    Light lamp;
    if (f->lamps->shown_n > 0 && lamp_seen(f, o, q, h.t, shine, lamp)) return limit(shine, f, 40);
    c = h.sky ? sky_full(f, q, false) : limit(c, f, 40);
    if (!h.sky) {
        float k = 1 - exp(-max(h.t - 8, 0) * f->fog_density * .5);
        c = lerp(c, sky_base(f, normalize(float3(q.x, .05, q.z))) * .8, k);
    }
    return c;
}

/// Schaum und Gischt streuen Licht nach allen Seiten
float3 light_on_foam(Frame* f, Spot s, Foam m, float3 n, float3 sun, inout uint r, float2 bl) {
    float wr = saturate(dot(m.n, f->sun_dir) * .70 + .30);
    float3 licht = sun * (wr + .55 * pow(saturate(dot(s.d, f->sun_dir)), 3)) / PI
        + ambient_down(f, s.p) * lerp(.45, 1, m.n.y * .5 + .5);
    licht *= m.grain;
    Light l;
    float3 ld, e;
    float di;
    if (pick_light(f, s.p, n, r, l, ld, di, e, bl)) licht += e / PI * .8;
    return (s.live ? float3(.84, .88, .89) : float3(.70, .77, .79)) * licht;
}
