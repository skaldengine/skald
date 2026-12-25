// Gischt aus bewegtem Wasser: Wo eine Welle bricht oder gegen Stein schlägt, prallt es wie an einem Fels im Fluss.
#pragma once
#include "noise.slang"
#include "river_types.slang"
#include "water_live.slang"

/// spray: Beschreibung des bewegten Wassers. c: Strömung, falls sie sonst niemand rechnet, d: Aufprall
[shader("compute")] [numthreads(8, 8, 1)]
void surf(uint3 id: SV_DispatchThreadID) {
    Tide* t = (Tide*)pc.spray;
    int2 p = int2(id.xy);
    float2 at = at_cell(float2(p));
    float hit = pc.c == NONE ? rw_load(pc.d, p).x : 0;
    float2 flow = 0;
    if (covers(t, at)) {
        float2 u = in_window(t, at);
        float4 s = T2[t->stream].SampleLevel(S_LINEAR, u, 0);
        float2 l = T2[t->level].SampleLevel(S_LINEAR, u, 0).xy;
        flow = s.xy;
        if (l.y > .03) {
            float e = 3.0 / float(t->n), wall = 0;
            float2[4] way = { float2(1, 0), float2(-1, 0), float2(0, 1), float2(0, -1) };
            for (int k = 0; k < 4; k++) {
                float2 g = T2[t->level].SampleLevel(S_POINT, u + way[k] * e, 0).xy;
                if (g.y <= 0) wall = max(wall, dot(flow, way[k]) - 1);
            }
            // Im Flachen leckt die Welle nur noch, da fliegt nichts
            float deep = smoothstep(.05, .5, l.y);
            float v = (max(s.z - .35, 0) * 1.1 + saturate(wall * .5) * 1.4) * deep;
            hit = max(hit, v * (.4 + 1.2 * vnoise(float3(at * 2.3, pc.f->time * 2))));
        }
    }
    RW[pc.d][p] = hit;
    if (pc.c != NONE) RW[pc.c][p] = float4(flow, 0, 0);
}
