// FSR 3.1: neues Bild in Ausgabegröße aus den neuen Proben und dem mitgewanderten Verlauf.
// Copyright (C) 2024 Advanced Micro Devices, Inc. MIT License, siehe fsr_types.slang
#pragma once
#include "fsr_types.slang"

#define COLOR T2[pc.src[0]]
#define MOTION T2[pc.src[1]]
#define MASKS T2[pc.src[2]]
#define FLICKER T2[pc.src[3]]
#define FAR T2[pc.src[4]]
#define HISTORY T2[pc.src[5]]

/// Lanczos mit zwei Bögen, angenähert. x2: Abstand zum Quadrat
float lanczos(float x2) {
    x2 = min(x2, 4);
    float a = .4 * x2 - 1, b = .25 * x2 - 1;
    return (25.0 / 16 * a * a - 9.0 / 16) * (b * b);
}
/// Verlauf scharf lesen. Überschwinger bleiben im Bereich der vier nächsten Punkte
float4 history(float2 uv) {
    float2 p = uv * output() - .5, k = frac(p);
    int2 b = int2(floor(p));
    float4 wx, wy;
    for (int i = 0; i < 4; i++) {
        wx[i] = lanczos(sq(i - 1 - k.x));
        wy[i] = lanczos(sq(i - 1 - k.y));
    }
    wx /= dot(wx, 1);
    wy /= dot(wy, 1);
    float4 r = 0, lo = 1e30, hi = -1e30;
    for (int y = 0; y < 4; y++)
        for (int x = 0; x < 4; x++) {
            float4 c = HISTORY.Load(int3(clamp_px(b + int2(x - 1, y - 1), int2(output())), 0));
            r += c * wx[x] * wy[y];
            if ((x == 1 || x == 2) && (y == 1 || y == 2)) {
                lo = min(lo, c);
                hi = max(hi, c);
            }
        }
    return clamp(r, lo, hi);
}

/// Kleines Bild rings um eine Kachel, von ihren 64 Punkten gemeinsam gelesen. Größer wird die Umgebung nie: acht
/// Punkte, einer für das Runden und je einer ringsum
static const uint WIDE = 11;
groupshared float3 DOTS[WIDE * WIDE];
/// Ohne Ausreißer nach unten und so hell, wie das fertige Bild sein wird
float3 dot_at(int2 q) { return max(COLOR.Load(int3(clamp_px(q, int2(render())), 0)).rgb, 0) * exposure(); }
/// Punkt im kleinen Bild unter einem Punkt der Ausgabe
int2 under(uint2 px) { return int2(floor((float2(px) + .5) * (render() / output()))); }
/// Was die Kachel gelesen hat: ihre linke obere Ecke und wie viel. Breite 0 = jeder liest selbst
struct Pool {
    int2 first;
    uint2 size;
};

/// Neue Proben um den Zielpunkt, dazu Mitte und Streuung der Nachbarschaft
struct Fresh {
    float3 c;
    float w;
    float3 mid, dev;
};
Fresh fresh(int2 px, bool start, float bias, Pool p) {
    float2 down = render() / output(), goal = (float2(px) + .5) * down;
    int2 at = under(uint2(px));
    float2 rest = float2(at) + .5 - jit() - goal;
    Fresh r = {};
    float3 lo = 1e30, hi = -1e30, sum = 0, sum2 = 0;
    float ws = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) {
            int2 o = int2(x, y), q = at + o;
            uint2 k = min(uint2(q - p.first), p.size - 1);
            float3 c;
            if (p.size.x > 0) c = DOTS[k.y * p.size.x + k.x];
            else c = dot_at(q);
            c = to_ycc(start ? press(c) : c);
            float on = on_screen(q, int2(render())) ? 1 : 0;
            float d2 = dot(rest + float2(o), rest + float2(o));
            float w = lanczos(d2 * bias * bias) * on, g = exp(-2.3 * d2) * on;
            r.c += c * w;
            r.w += w;
            sum += c * g;
            sum2 += c * c * g;
            ws += g;
            lo = min(lo, c);
            hi = max(hi, c);
        }
    ws = max(ws, 1e-9);
    r.mid = sum / ws;
    r.dev = sqrt(abs(sum2 / ws - r.mid * r.mid));
    if (start) {
        r.c = to_ycc(unpress(to_rgb(r.mid)));
        r.w = 1;
    } else if (r.w > FP16_MIN) {
        r.c = clamp(r.c / r.w, lo, hi);
        r.w *= LANCZOS_FRAME;
    } else
        r.w = 0;
    return r;
}

[shader("compute")] [numthreads(8, 8, 1)]
void fsr_accumulate(uint3 id: SV_DispatchThreadID, uint3 tile: SV_GroupID, uint index: SV_GroupIndex) {
    int2 px = int2(id.xy);
    Pool pool = {};
    if (saves(pc.f, T_UPSCALE_GROUP)) {
        pool.first = under(tile.xy * 8) - 1;
        pool.size = min(uint2(floor(7 * render() / output())) + 4, uint2(WIDE));
        for (uint k = index; k < pool.size.x * pool.size.y; k += 64)
            DOTS[k] = dot_at(pool.first + int2(k % pool.size.x, k / pool.size.x));
    }
    GroupMemoryBarrierWithGroupSync();
    if (any(px >= int2(output()))) return;
    float2 uv = (float2(px) + .5) / output(), lr = uv + jit() / render();
    float2 mv = MOTION.Load(int3(int2(uv * render()), 0)).xy;
    float v4 = speed4k(mv), e = exposure();
    float4 m = saturate(MASKS.SampleLevel(S_LINEAR, lr, 0)); // Mischstärke, aufgedeckt, neues Licht, Vertrauen
    if (round(m.w * 100) <= 1) m.w = 0;
    bool fresh_only = !inside(uv + mv) || pc.i->first != 0;
    float4 h = fresh_only ? 0 : history(uv + mv);
    h.rgb = to_ycc(max(h.rgb, 0) * e);

    // Dünne Linien halten: h.a zählt, wie lange der Punkt schon als Linie gilt
    float loss = max(m.z, max(m.x, m.y));
    float hold = max(0, h.a - loss * 2), keep = saturate(hold - 1);
    hold = min(hold + rw_load(pc.dst[1], px).x * (1 - m.x), 2);
    hold = max(0, hold - .1 / pc.i->phases * (1 - loss));
    if (!inside(uv - mv)) hold = 0;

    float w = min(m.w, lerp(m.w, .15, saturate(v4 / .5)));
    float kmax = min(1.99, output().x / render().x), kmin = max(1, (1 + kmax) * .3);
    float bias = lerp(kmin, kmax, min(min(1 - m.y * .5, 1 - m.z), saturate(w * 5)));
    bool start = m.w == 0;
    Fresh n = fresh(px, start, bias, pool);
    if (start) w = 0;

    // Verlauf auf die Farben der Nachbarschaft begrenzen, außer er ist nur ein Flimmern oder eine dünne Linie
    float far = FAR.SampleLevel(S_LINEAR, lr, 0).x;
    float tight = max(max(saturate(v4 / 20), saturate(.75 - far / 20)), max(1 - m.w, max(sqrt(m.x), m.z)));
    float3 box = n.dev * float3(1.7, 1, 1) * lerp(3, 1, tight);
    float3 mid = start ? n.c : n.mid, off = (h.rgb - mid) / max(box, 1.193e-7);
    if (length(off) > 1) {
        float trust = max(FLICKER.SampleLevel(S_LINEAR, uv, 0).x, keep) * m.w * (1 - m.y);
        h.rgb = lerp(normalize(off) * box + mid, h.rgb, saturate(trust));
    }
    w = max(FP16_MIN, (w > FP16_MIN ? w : 0) + n.w);
    float3 a = to_ycc(press(to_rgb(h.rgb))), b = to_ycc(press(to_rgb(n.c)));
    float3 c = unpress(to_rgb(lerp(a, b, saturate(n.w / w)))) / e;
    RW[pc.dst[0]][px] = float4(select(isfinite(c), max(c, 0), float3(0)), hold);
    RW[pc.dst[1]][px] = 0;
}
