// FSR 3.1: vorderste Tiefe und deren Bewegung je Nachbarschaft, und wo die Dinge im letzten Bild lagen.
// Copyright (C) 2024 Advanced Micro Devices, Inc. MIT License, siehe fsr_types.slang
#pragma once
#include "fsr_types.slang"

#define DEPTH T2[pc.src[0]]
#define MOTION T2[pc.src[1]]
#define COLOR T2[pc.src[2]]

/// Tiefe dorthin schreiben, wo der Punkt im letzten Bild lag
void splat(int2 px, float z, float2 mv) {
    mv = steady(mv, meters(z));
    Four b = four((float2(px) + .5) / render() + mv, render());
    for (int k = 0; k < 4; k++) {
        int2 q = b.base + CORNER[k];
        if (b.w[k] > SPLAT_MIN && on_screen(q, int2(render())))
            InterlockedMax(pc.recon[q.y * int(render().x) + q.x], asuint(z));
    }
}

/// Tiefen der Kachel und ihres Rands, einmal für alle gelesen
groupshared float DEPTHS[RIM * RIM];

/// Ausgaben: vorderste Tiefe, ihre Bewegung, hinterste Entfernung, Helligkeit
[shader("compute")] [numthreads(8, 8, 1)]
void fsr_prepare(uint3 id: SV_DispatchThreadID, uint3 tile: SV_GroupID, uint3 own: SV_GroupThreadID,
    uint index: SV_GroupIndex) {
    int2 px = int2(id.xy), size = int2(render());
    bool pooled = saves(pc.f, T_UPSCALE_GROUP);
    if (pooled)
        for (uint k = index; k < RIM * RIM; k += 64)
            DEPTHS[k] = DEPTH.Load(int3(clamp_px(rim_px(tile.xy, k), size), 0)).x;
    GroupMemoryBarrierWithGroupSync();
    if (any(px >= size)) return;
    static const int2 O[8] = { int2(1, 0), int2(0, 1), int2(0, -1), int2(-1, 0), int2(-1, 1), int2(1, 1), int2(-1, -1),
        int2(1, -1) };
    float near = DEPTH.Load(int3(px, 0)).x, far = near;
    int2 at = px;
    for (int k = 0; k < 8; k++) {
        int2 q = px + O[k];
        if (!on_screen(q, size)) continue;
        float z;
        if (pooled) z = DEPTHS[rim_at(int2(own.xy) + O[k])];
        else z = DEPTH.Load(int3(q, 0)).x;
        if (z > near) {
            near = z;
            at = q;
        }
        far = min(far, z);
    }
    float2 mv = MOTION.Load(int3(at, 0)).xy;
    splat(px, near, mv);
    RW[pc.dst[0]][px] = near;
    RW[pc.dst[1]][px] = float4(mv, 0, 0);
    RW[pc.dst[2]][px] = min(meters(far), FP16_MAX);
    RW[pc.dst[3]][px] = lum(max(COLOR.Load(int3(px, 0)).rgb, 0));
}

/// Hinterste Entfernung in halber Größe
[shader("compute")] [numthreads(8, 8, 1)]
void fsr_far(uint3 id: SV_DispatchThreadID) {
    int2 px = int2(id.xy), size = int2(render());
    if (any(px >= size / 2)) return;
    float s = 0;
    for (int k = 0; k < 4; k++) s += T2[pc.src[0]].Load(int3(clamp_px(px * 2 + CORNER[k], size), 0)).x;
    RW[pc.dst[0]][px] = s * .25;
}
