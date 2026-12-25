#pragma once
#include "common.slang"

/// Nummern der Aufkleber an einem Ort in der Welt, unterste zuerst
uint decals_at(Scene f, float3 p, out uint id[STACK]) {
    id = {};
    uint n = 0;
    RayQuery<RAY_FLAG_NONE> q;
    RayDesc r;
    r.Origin = p;
    r.Direction = float3(0, 1, 0);
    r.TMin = 0;
    r.TMax = 1e-4;
    q.TraceRayInline(RaytracingAccelerationStructure(f.decal_world), RAY_FLAG_NONE, 0xff, r);
    while (q.Proceed()) {
        uint k = q.CandidateInstanceID();
        if (n == STACK) {
            // Voll: der unterste weicht
            if (k <= id[0]) continue;
            for (uint i = 1; i < STACK; i++) id[i - 1] = id[i];
            n--;
        }
        uint at = n++;
        for (; at > 0 && id[at - 1] > k; at--) id[at] = id[at - 1];
        id[at] = k;
    }
    return n;
}
