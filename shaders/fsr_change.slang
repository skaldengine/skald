// FSR 3.1: Wo hat sich das Licht geändert? Helligkeiten beider Bilder vergleichen und über Nachbarschaften mitteln.
// Copyright (C) 2024 Advanced Micro Devices, Inc. MIT License, siehe fsr_types.slang
#pragma once
#include "fsr_types.slang"

static const int2 CROSS[5] = { int2(0, 0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };

void order(inout float v[5], int a, int b) {
    float t = min(v[a], v[b]);
    v[b] = max(v[a], v[b]);
    v[a] = t;
}
void sort(inout float v[5]) {
    order(v, 0, 3);
    order(v, 1, 4);
    order(v, 0, 2);
    order(v, 1, 3);
    order(v, 0, 1);
    order(v, 2, 4);
    order(v, 1, 2);
    order(v, 3, 4);
    order(v, 2, 3);
}
/// Kleinster Unterschied zwischen zwei Nachbarschaften, mit Vorzeichen. Gleiche Werte: keiner
float apart(float a[5], float b[5]) {
    sort(a);
    sort(b);
    if (min(a[4], b[4]) <= FP32_MIN) return 0;
    float r = FP16_MAX - 1;
    int i = 0, j = 0;
    for (int k = 0; k < 5; k++) {
        float d = a[i] - b[j];
        if (abs(d) <= FP16_MIN) return 0;
        d = sign(d) * (1 - ratio(a[i], b[j], 0));
        if (abs(d) < abs(r)) r = d;
        if (a[i] < b[j]) i++;
        else
            j++;
    }
    return r < FP16_MAX - 1 ? r : 0;
}
/// src: Bewegung, Helligkeit jetzt und zuletzt
float change_at(int2 px) {
    px = clamp_px(px, int2(render()));
    float2 uv = (float2(px) + .5) / render(), mv = T2[pc.src[0]].Load(int3(px, 0)).xy;
    float2 now = uv + jit() / render(), old = uv + pc.i->jitter_old / render() + mv;
    if (!inside(old)) return 0;
    int2 a = int2(floor(now * render())), b = int2(floor(old * render()));
    float e = exposure(), va[5], vb[5];
    for (int k = 0; k < 5; k++) {
        va[k] = max(T2[pc.src[1]].Load(int3(clamp_px(a + CROSS[k], int2(render())), 0)).x * e, FP16_MIN);
        vb[k] = max(T2[pc.src[2]].Load(int3(clamp_px(b + CROSS[k], int2(render())), 0)).x * e, FP16_MIN);
    }
    return apart(va, vb);
}

groupshared float2 CELL[4][4];
/// Drei Stufen auf einmal: Unterschied und Einigkeit über seine Richtung
[shader("compute")] [numthreads(4, 4, 1)]
void fsr_change(uint3 g: SV_GroupID, uint3 l: SV_GroupThreadID, uint3 id: SV_DispatchThreadID) {
    float2 s = 0;
    for (int k = 0; k < 4; k++) {
        float d = change_at(int2(id.xy) * 2 + CORNER[k]);
        s += float2(d, sign(d)) * .25;
    }
    CELL[l.y][l.x] = s;
    RW[pc.dst[0]][id.xy] = float4(s, 0, 0);
    GroupMemoryBarrierWithGroupSync();
    if (any(l.xy > 1)) return;
    uint2 c = l.xy * 2;
    float2 m = (CELL[c.y][c.x] + CELL[c.y][c.x + 1] + CELL[c.y + 1][c.x] + CELL[c.y + 1][c.x + 1]) * .25;
    RW[pc.dst[1]][g.xy * 2 + l.xy] = float4(m, 0, 0);
    if (any(l.xy > 0)) return;
    float2 a = 0;
    for (int k = 0; k < 16; k++) a += CELL[k / 4][k % 4];
    RW[pc.dst[2]][g.xy] = float4(a / 16, 0, 0);
}

/// Stärkste der drei Stufen. src: die Stufen
[shader("compute")] [numthreads(8, 8, 1)]
void fsr_change_max(uint3 id: SV_DispatchThreadID) {
    float2 half_ = floor(render() * .5);
    if (any(float2(id.xy) >= half_)) return;
    float2 uv = (float2(id.xy) + .5) / half_ + jit() / render();
    float r = 0;
    for (int m = 0; m < 3; m++) {
        float2 s = T2[pc.src[0]].SampleLevel(S_LINEAR, uv, m).xy;
        r = max(r, abs(s.x * s.y));
    }
    RW[pc.dst[0]][id.xy] = saturate(r);
}
