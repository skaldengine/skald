// FSR 3.1: Flimmert ein Bildpunkt nur, statt sich zu ändern? Dafür die Helligkeit der letzten vier Bilder.
// Copyright (C) 2024 Advanced Micro Devices, Inc. MIT License, siehe fsr_types.slang
#pragma once
#include "fsr_types.slang"

/// src: Bewegung, Masken, Helligkeit, Verlauf. Ausgaben: neuer Verlauf, 1 = flimmert
[shader("compute")] [numthreads(8, 8, 1)]
void fsr_luma(uint3 id: SV_DispatchThreadID) {
    int2 px = int2(id.xy);
    if (any(px >= int2(render()))) return;
    float2 mv = T2[pc.src[0]].Load(int3(px, 0)).xy, uv = (float2(px) + .5) / render();
    float2 now = uv + jit() / render(), old = uv + pc.i->jitter_old / render() + mv;
    float4 m = T2[pc.src[1]].SampleLevel(S_LINEAR, now, 0), h = 0;
    float r = 0, e = exposure();
    if (inside(old) && m.w > .9) {
        float l = T2[pc.src[2]].SampleLevel(S_LINEAR, now, 0).x * e;
        h = T2[pc.src[3]].SampleLevel(S_LINEAR, old, 0) * e;
        float like0 = ratio(l, h.x, 1), like = like0;
        if (like0 < 1)
            for (int k = 1; k < 4; k++)
                if (sign(l - h.x) == sign(l - h[k])) like = max(like, ratio(l, h[k], 0));
        r = like > like0 ? 1 : 0;
        h = float4(l, h.xyz) / e;
        if (h.w == 0) r = 0;
        r *= (1 - saturate(speed4k(mv) / 20)) * (1 - m.y) * (1 - m.x) * (1 - m.z);
    }
    RW[pc.dst[0]][px] = h;
    RW[pc.dst[1]][px] = r;
}
