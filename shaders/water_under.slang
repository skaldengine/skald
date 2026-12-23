// Unter Wasser: Licht, das in Bündeln durch die Oberfläche fällt, Schwebteilchen, Farbe nach Tiefe, der Blick von
// unten durch die Oberfläche und die Wasserlinie auf der Linse.
#pragma once
#include "water_light.slang"

/// So weit vor dem Auge liegt die Linse, in Metern
static const float LENS = .11;

/// Höhe des Wassers über einem Ort nahe der Kamera
float level_near(float3 p) {
    Tide* t = pc.s->tide;
    float y = pc.s->eye_level;
    if (t != nullptr && pc.s->above == t->main && covers(t, p.xz)) {
        float2 v = T2[t->level].SampleLevel(S_LINEAR, in_window(t, p.xz), 0).xy;
        if (v.x > y - 9) y = v.x;
    }
    float2 h = 0;
    [unroll] for (int c = 1; c < 3; c++)
        h += T2[NonUniformResourceIndex(pc.s->wave_a[c])].SampleLevel(S_REPEAT, p.xz / PATCH[c], 1).z;
    return y + h.x * .06 * pc.w[pc.s->above].waves;
}
/// Wie tief die Linse an diesem Bildpunkt unter Wasser steht, negativ = darüber
float dip(Frame* f, float3 d) {
    if (pc.s->eye_level < -9000) return -1;
    float3 fore = -float3(f->view[2].xyz);
    float3 p = f->cam + d * LENS / max(dot(d, fore), .3);
    return level_near(p) - p.y;
}

/// Kleine Teilchen, die im Licht schweben. Drei Schalen vor der Kamera
float motes(Frame* f, float3 d, float way) {
    float s = 0;
    for (int k = 0; k < 4; k++) {
        float r = .55 + k * .75 + k * k * .3;
        if (r > way) break;
        float cell = .10 + .05 * k;
        float3 p = f->cam + d * r + float3(.05, .02, .03) * f->time + vnoise(float3(f->time * .2, k, 0)) * .1;
        float3 c = floor(p / cell);
        float h = hash31(c + k * 17);
        if (h < .86) continue;
        float3 m = (c + .25 + .5 * float3(hash31(c + 3), hash31(c + 7), hash31(c + 11))) * cell;
        float3 q = m - f->cam;
        float e = length(q - d * dot(q, d)), size = .0011 + .002 * frac(h * 91);
        float px = r / f->lod_px / 2.2;
        s += smoothstep(max(size, px) * 1.6, size * .3, e) * saturate(size / px) * (.4 + frac(h * 37)) * exp(-r * .3);
    }
    return s;
}

/// Weg vom Auge bis zu dem, was man sieht: Das Wasser verschluckt Licht und streut die Sonne, die bis hierher kommt
float3 murky(Frame* f, Water* w, float3 c, float3 d, float way, uint2 px, bool sky) {
    float level = pc.s->eye_level;
    float3 sd = f->sun_dir;
    float slant = 1 / max(sd.y, .25);
    float reach = min(way, 6 / max(w->murk, .05));
    const int M = 10;
    float3 sum = 0;
    float j = blue2(f, px, 14).x;
    float ph = .25 + 1.9 * pow(saturate(dot(d, sd) * .5 + .5), 6);
    for (int k = 0; k < M; k++) {
        // Nahe Stücke kurz, ferne lang
        float a = sq(float(k) / M), b = sq(float(k + 1) / M), r = lerp(a, b, j) * reach, ds = (b - a) * reach;
        float3 p = f->cam + d * r;
        float deep = max(level - p.y, 0);
        float3 in_ = exp(-w->absorb * (r + deep * slant)) * exp(-w->murk * r * .6);
        float2 e = p.xz + sd.xz * slant * deep;
        // Die Krümmung der Wellen bündelt das Licht zu Schäften
        float lap = waves_at(e, .10 + deep * .02, max(w->waves, .5) * 1.4).lap;
        float shaft = clamp(1 / max(1 + lap * min(deep, 4) * .5, .22), .25, 4);
        float sun = shadowed(f, p, sd, .02, 200, 1) ? 0 : 1;
        sum += (f->sun_color * sun * shaft * ph * .30 * saturate(sd.y * 3) + ambient_down(f, f->cam) * .75
                   * exp(-w->absorb * deep)) * in_ * ds;
    }
    float3 col = c * exp(-w->absorb * way) * exp(-w->murk * way * .8);
    float3 tone = w->color / max(lum(w->color), .02) * .5 + w->color * 2;
    col += sum * w->murk * tone;
    float m = motes(f, d, way);
    return col + m * (ambient_down(f, f->cam) + f->sun_color * .25 * ph) * tone * .5;
}

/// Von unten durch die Oberfläche: Im Kegel von 97° liegt der ganze Himmel, daneben spiegelt sie völlig
float3 through(Frame* f, float3 o, float3 d, float3 n, float a, inout uint r) {
    float3 q = refract(d, n, 1.333);
    if (dot(q, q) < .5) return 0;
    Hit h;
    float3 c = trace_lit(f, o - n * .03, q, 200, .01 + a, 1, false, r, h);
    return h.sky ? sky_full(f, q, true) : limit(c, f, 40);
}
/// Anteil der Spiegelung beim Blick aus dem Wasser
float inside(float nv) {
    float s2 = 1.777 * (1 - nv * nv);
    if (s2 >= 1) return 1;
    float ct = sqrt(1 - s2);
    float a = (1.333 * nv - ct) / (1.333 * nv + ct), b = (nv - 1.333 * ct) / (nv + 1.333 * ct);
    return (a * a + b * b) * .5;
}
/// Wasserlinie auf der Linse: Ein dünner Wulst bricht das Licht, darüber dunkel, darunter hell
float3 meniscus(Frame* f, float3 c, float h) {
    float k = h / (.0035 + .0015 * vnoise(float3(f->time * 3, h * 40, 2)));
    float dark = exp(-sq(k + .9) * 1.4), light = exp(-sq(k - .8) * 2.2);
    return c * (1 - .65 * dark) + light * (ambient_down(f, f->cam) * .35 + c * .4);
}
