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
/// Licht an einem Ort: Himmel, Sonne von hinten durch den Tropfen, nahe Lampen. weiss: wie viel vom Himmel es zeigt
float3 lit(Frame* f, float3 p, float3 d, float durch, float weiss = 1.05) {
    float c = saturate(dot(d, f->sun_dir));
    float3 l = ambient_mean(f, p) * weiss + f->air->flash_color * f->air->flash * .02;
    l += f->sun_color * (.05 + durch * pow(c, 6)) * cloud_shade(f, p);
    Cell near = cell_at(f, p);
    for (uint k = 0; k < min(near.n, 6u); k++) {
        Entry e = f->lamps->entries[near.at + k];
        Light a = f->lights[e.light & 0xffff];
        float3 q = p - a.pos;
        float d2 = dot(q, q);
        l += a.color * beam(a, q / sqrt(max(d2, 1e-6)), .2) * fade_out(d2, a.range) * e.weight
            / (d2 + a.radius * a.radius + .2) * .22;
    }
    return l;
}
/// Rechteck zur Kamera, entlang `axis` gestreckt. Schmaler als ein Bildpunkt: breiter, dafür blasser
V card(Frame* f, float3 p, float3 axis, float len, float wide, float2 q, float4 color) {
    float3 v = f->cam - p;
    float d = length(v);
    v /= d;
    float px = wide * f->lod_px / d * 2.2, dicker = max(1, 1.2 / max(px, 1e-3));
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
    float g = lerp(.018, .045, z) * (.35 + t);
    float4 farbe = float4(l, nah * .55 * (1 - t) * (nass ? .6 : 1));
    V o = card(f, p + float3(0, g * .55, 0), float3(0, 1, 0), g * .8, g, e, farbe);
    o.k = float2(2, t);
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

[shader("fragment")]
Over fall_fs(V v) {
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    float sd = z <= 0 ? 1e4 : pc.f->near / z;
    if (sd < v.w) discard;
    float a;
    float r = length(v.uv);
    if (v.k.x > 1.5) {
        // Krone: ein Ring aus Tröpfchen, der aufsteigt und zerfällt
        float2 u = v.uv;
        float rand = abs(length(float2(u.x, (u.y + .75) * 1.5)) - .82);
        float korn = vnoise(float3(u * 7 + v.color.a * 40, v.k.y * 3));
        a = smoothstep(.22, .02, rand) * smoothstep(.30, .72, korn + .25 * (1 - v.k.y)) * step(-.8, u.y);
        a += smoothstep(.16, 0, length(u - float2(0, .55 - v.k.y))) * .8;
    } else if (v.k.x > .5)
        a = smoothstep(1, .75, r);
    else if (pc.kind == 2)
        a = smoothstep(1, .35, r);
    else
        a = smoothstep(1, .1, abs(v.uv.x)) * smoothstep(1, .3, abs(v.uv.y));
    a = saturate(a * v.color.a * saturate((sd - v.w) * 12 + .2));
    return over(pc.f, float4(v.color.rgb * a, a * .85));
}
