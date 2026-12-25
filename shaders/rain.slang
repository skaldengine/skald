// Alles, was fällt: Regen, Hagel, Flocken, Sand, dazu Spritzer am Boden und Tropfen von Kanten. Jedes Teil entsteht
// allein aus der Zeit und dem Weg des Windes, nichts davon rechnet das Programm.
#include "ambient.slang"
#include "cloud_shade.slang"
#include "ground_maps.slang"
#include "lamp_cell.slang"
#include "lamp_shape.slang"
#include "mask.slang"
#include "math.slang"
#include "noise.slang"
#include "pane_side.slang"
#include "roof.slang"

struct Push {
    Frame* f;
    uint depth;
    uint kind; // 0 Regen, 1 Hagel, 2 Flocken, 3 Sand
    uint count;
    uint pane; // siehe pane_side.slang
};
[[vk::push_constant]] Push pc;

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] nointerpolation float4 color: COLOR;
    [[vk::location(2)]] nointerpolation float2 k: KIND; // Form, Alter
    [[vk::location(3)]] float w: W;
};
static const float2 Q[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1), float2(-1, 1) };
static const float SPAN = 3072; // der Weg läuft damit um, alle Kästen teilen es glatt

V none() {
    V o = {};
    o.pos = float4(0, 0, -1, 1);
    return o;
}
/// Licht an einem Ort: Himmel, Sonne von hinten durch den Tropfen, nahe Lampen. weiss: wie viel vom Himmel es zeigt.
/// Wasser wirft Licht nach vorn: Ein Tropfen leuchtet vor der Lampe, neben ihr ist er fast durchsichtig. Schnee streut
float3 lit(Frame* f, float3 p, float3 d, float durch, float weiss = 1.05) {
    float c = saturate(dot(d, f->sun_dir));
    float3 l = ambient_mean(f, p) * weiss + f->air->flash_color * f->air->flash * .02;
    l += f->sun_color * (.05 + durch * pow(c, 6)) * cloud_shade(f, p);
    Cell near = cell_at(f, p);
    for (uint k = 0; k < min(near.n, 6u); k++) {
        Entry e = f->lamps->entries[near.at + k];
        Light a = f->lights[e.light & 0xffff];
        if ((a.flags & LF_KEYED) != 0) continue;
        float3 q = p - a.pos;
        float d2 = dot(q, q);
        float3 weg = q / sqrt(max(d2, 1e-6));
        float vorn = sq(saturate(.5 - .5 * dot(weg, d)));
        float streut = lerp(1, .16 + 1.8 * vorn * vorn * vorn, saturate(durch));
        l += a.color * beam(a, weg, .2) * fade_out(d2, a.range) * e.weight * streut
            / (d2 + a.radius * a.radius + .2) * .22;
    }
    return l;
}
/// Rechteck zur Kamera, entlang `axis` gestreckt. Schmaler als ein Bildpunkt: breiter, dafür blasser
V card(Frame* f, float3 p, float3 axis, float len, float wide, float2 q, float4 color) {
    float3 v = f->cam - p;
    float d = length(v);
    v /= d;
    float px = wide / (pixel_size(f) * d), dicker = max(1, 1.2 / max(px, 1e-3));
    float3 s = cross(axis, v);
    if (dot(s, s) < 1e-6) return none();
    V o;
    o.pos = mul(f->vp, float4(p + normalize(s) * q.x * wide * dicker + axis * q.y * len, 1));
    o.uv = q;
    o.w = o.pos.w;
    o.color = float4(color.rgb, color.a / dicker);
    o.k = 0;
    return o;
}
/// Fester Platz im Kasten um die Kamera, der mit `path` durch ihn hindurchzieht
float3 place(Frame* f, float3 r, float3 box, float3 path) {
    float3 p = r * box + path, c = f->cam - f->origin;
    return f->cam + (frac((p - c) / box) - .5) * box;
}

[shader("vertex")]
V fall_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    Air* a = f->air;
    uint n = vi / 6, s = pcg(n * 7919 + 31 + pc.kind * 977);
    float3 r = float3(rnd(s), rnd(s), rnd(s));
    float z = rnd(s), ph = rnd(s) * 6.283;
    float2 q = Q[vi % 6];
    if (pc.kind == 2) {
        float3 box = n % 4 == 0 ? float3(6, 6, 6) : float3(24, 12, 24);
        float t = f->time;
        float3 p = place(f, r, box, a->snow_path * (.75 + .5 * float(n % 3) * .5));
        p.xz += .18 * float2(sin(t * 1.1 + ph), cos(t * .9 + ph * 1.7));
        float d = length(p - f->cam), size = lerp(.0022, .0068, z * z);
        float nah = smoothstep(.0, .5, d - .25) * smoothstep(box.x * .5, box.x * .36, d);
        if (nah <= 0 || other_side(f, pc.pane, p) || open_sky(f, p) < .5) return none();
        float3 v = float3(a->wind.x, -1, a->wind.y);
        float l = length(v);
        float3 hell = lit(f, p, normalize(p - f->cam), .25);
        return card(f, p, v / l, size * (1 + l * .10), size, q, float4(hell, nah * .9));
    }
    if (pc.kind == 3) {
        float3 box = n % 3 == 0 ? float3(8, 6, 8) : float3(32, 12, 32);
        float3 p = place(f, r, box, a->snow_path * (2.4 + z));
        float d = length(p - f->cam), nah = smoothstep(.3, 1, d) * smoothstep(box.x * .5, box.x * .3, d);
        if (nah <= 0 || other_side(f, pc.pane, p)) return none();
        float3 v = normalize(float3(a->wind.x, sin(ph + f->time * 3) * 1.2, a->wind.y));
        float3 l = lit(f, p, normalize(p - f->cam), .3) * a->sand_color;
        return card(f, p, v, .02 + .05 * z, .0012 + .0012 * z, q, float4(l, nah * .55));
    }
    // Regen und Hagel: drei Kästen, die fernen zeigen Schleier aus vielen Tropfen
    uint lage = n % 8 < 4 ? 0 : n % 8 < 7 ? 1 : 2;
    float3 box = lage == 0 ? float3(12, 12, 12) : lage == 1 ? float3(32, 24, 32) : float3(96, 48, 96);
    float3 p = place(f, r, box, a->rain_path * (lage == 0 ? 1 : 1));
    float d = length(p - f->cam);
    float nah = smoothstep(.25, .9, d) * smoothstep(box.x * .5, box.x * .38, d);
    if (nah <= 0 || other_side(f, pc.pane, p) || open_sky(f, p) < .5) return none();
    float3 dir = a->rain_dir, blick = normalize(p - f->cam);
    if (pc.kind == 1) {
        float g = lerp(.0025, .0062, z * z);
        V o = card(f, p, dir, g * 5, g, q, float4(lit(f, p, blick, .2), nah * .6));
        o.k = float2(1, 0);
        return o;
    }
    // Belichtungszeit mal Geschwindigkeit
    float len = a->rain_speed * (lage == 2 ? .050 : .016) * (.6 + .6 * z);
    float wide = lerp(.0006, .0013, z) * (1 + lage * 1.5);
    float stark = lage == 0 ? .17 : lage == 1 ? .19 : .15;
    return card(f, p, dir, len, wide, q, float4(lit(f, p, blick, .9, .5), nah * stark));
}

/// Spritzer, wo Regen auftrifft. Die Karte von oben kennt jede Fläche, auch Dächer und Geländer
[shader("vertex")]
V splash_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    Air* a = f->air;
    uint n = vi / 6, s = pcg(n * 6007 + 5);
    float takt = f->time * (pc.kind == 1 ? 1.6 : 4.2) + rnd(s) * 40;
    uint wurf = uint(floor(takt));
    float t = frac(takt);
    s = pcg(n + pcg(wurf));
    float box = n % 3 == 0 ? 7 : 22;
    float2 c = roof_plane(a, f->cam), r = float2(rnd(s), rnd(s));
    float2 q = c + (r - .5) * box;
    float y = roof_top(a, q), z = rnd(s);
    if (y < -5e3) return none();
    // Wo es steil ist, etwa auf einer Frontscheibe, läuft der Tropfen ab und wirft keine Krone
    float2 h = float2(roof_top(a, q + float2(.13, 0)), roof_top(a, q + float2(0, .13))) - y;
    if (pc.kind != 1 && dot(h, h) > .005) return none();
    float3 p = roof_place(a, q, y);
    float wasser = water_at(f, p.xz);
    bool nass = wasser > y;
    p.y = max(y, wasser);
    float d = length(p - f->cam);
    float nah = smoothstep(.7, 1.8, d) * smoothstep(box * .5, box * .35, d);
    if (nah <= 0 || other_side(f, pc.pane, p)) return none();
    float2 e = Q[vi % 6];
    float3 l = lit(f, p, normalize(p - f->cam), .5, .7);
    if (pc.kind == 1) {
        // Hagelkorn springt zweimal
        float w = t * 1.5, hoch = abs(sin(min(w, 1) * PI * 1.6)) * .22 * (1 - t) * (.4 + z);
        float2 weg = (float2(rnd(s), rnd(s)) - .5) * .5 * t;
        float g = lerp(.005, .010, z);
        V o = card(f, p + float3(weg.x, hoch + g, weg.y), float3(0, 1, 0), g, g, e, float4(l * 1.4, nah * (1 - t * t)));
        o.k = float2(1, 0);
        return o;
    }
    // Nach der Hälfte des Takts liegen alle Tröpfchen wieder am Boden
    if (t > .55) return none();
    float g = lerp(.014, .034, z * z);
    V o = card(f, p + float3(0, g * .9, 0), float3(0, 1, 0), g, g, e, float4(l, nah * (nass ? .5 : .8)));
    o.k = float2(2 + rnd(s) * .99, t);
    return o;
}

/// Tropfen, die sich an Dachkanten, Ästen und Felsnasen lösen: dort, wo die Karte von oben eine Stufe hat
[shader("vertex")]
V drip_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    Air* a = f->air;
    uint n = vi / 6, s = pcg(n * 3571 + 77);
    float box = 24, takt = f->time * (.55 + .5 * rnd(s)) + rnd(s) * 60;
    float2 r = float2(rnd(s), rnd(s)) * box, c = roof_plane(a, f->cam) - roof_plane(a, f->origin);
    float2 q = roof_plane(a, f->cam) + (frac((r - c) / box) - .5) * box;
    float y0 = roof_top(a, q);
    if (y0 < -5e3) return none();
    float y1 = y0, e = .22;
    y1 = min(y1, min(roof_top(a, q + float2(e, 0)), roof_top(a, q - float2(e, 0))));
    y1 = min(y1, min(roof_top(a, q + float2(0, e)), roof_top(a, q - float2(0, e))));
    if (y0 - y1 < .5 || y1 < -5e3 || rnd(s) > a->drip) return none();
    float t = frac(takt) / .8, y = y0 - .04 - 4.9 * t * t;
    if (y < y1) return none();
    float3 p = roof_place(a, q, y0);
    p.y = y;
    float d = length(p - f->cam), nah = smoothstep(.3, .8, d) * smoothstep(box * .5, box * .35, d);
    if (nah <= 0 || other_side(f, pc.pane, p)) return none();
    float3 l = lit(f, p, normalize(p - f->cam), 1.2, .6);
    return card(f, p, float3(0, 1, 0), .008 + .10 * t, .0030, Q[vi % 6], float4(l * 1.2, nah * .75));
}

/// Ein Aufprall: kurz ein Wulst am Boden, dann fünf Tröpfchen auf Wurfbahnen, 1 bis 2 mm dick und vom Flug verwischt.
/// u: Ort im Viereck, der Boden liegt bei y = -.9; t: Zeit im Takt; same: Zufall des Aufpralls
float crown(float2 u, float t, float same) {
    float2 p = float2(u.x, u.y + .9);
    float a = smoothstep(.34, .08, length(p * float2(1, 2.2))) * saturate(1 - t * 6) * .6;
    // Dünner als ein Bildpunkt: breiter, dafür blasser
    float dick = .055, breit = max(dick, fwidth(u.x) * .8);
    uint s = uint(same * 65536) + 1;
    for (uint k = 0; k < 5; k++) {
        s = pcg(s);
        float hoch = lerp(.45, 1.7, rnd(s)), w = (float(k) + rnd(s)) * .36 - .9;
        float2 j = min(t * 1.9 / sqrt(hoch) * 1.3 + float2(0, .10), 1.05);
        if (j.x >= 1) continue;
        float2 von = float2(w * j.x, 4 * hoch * j.x * (1 - j.x)), bis = float2(w * j.y, 4 * hoch * j.y * (1 - j.y));
        float2 b = bis - von, c = p - von;
        float weit = length(c - b * saturate(dot(c, b) / max(dot(b, b), 1e-6)));
        a += smoothstep(breit, breit * .35, weit) * (1 - j.x * j.x);
    }
    return saturate(a) * dick / breit;
}

[shader("fragment")]
Over fall_fs(V v) {
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    float sd = z <= 0 ? 1e4 : pc.f->near / z;
    if (sd < v.w) discard;
    // Spritzer sind klares Wasser: Sie glänzen, verdecken aber kaum etwas
    float a, deckt = v.k.x > 1.5 ? .4 : .85;
    float r = length(v.uv);
    if (v.k.x > 1.5)
        a = crown(v.uv, v.k.y, frac(v.k.x));
    else if (v.k.x > .5)
        a = smoothstep(1, .75, r);
    else if (pc.kind == 2)
        a = smoothstep(1, .35, r);
    else
        a = smoothstep(1, .1, abs(v.uv.x)) * smoothstep(1, .3, abs(v.uv.y));
    a = saturate(a * v.color.a * saturate((sd - v.w) * 12 + .2));
    return over(pc.f, float4(v.color.rgb * a, a * deckt));
}
