#pragma once
#include "ground_maps.slang"
#include "rays.slang"
#include "river_types.slang"

float ray_down(float3 o, float t, uint mask) {
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = o;
    r.Direction = float3(0, -1, 0);
    r.TMin = 0;
    r.TMax = t;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, mask, r);
    WALK(q, pc.f)
    return q.CommittedStatus() == COMMITTED_NOTHING ? t : q.CommittedRayT();
}

float bed(float3 w, float y) {
    float from = y + 2.6;
    int inner = 0;
    for (int k = 0; k < 6; k++) {
        RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
        RayDesc r;
        r.Origin = float3(w.x, from, w.z);
        r.Direction = float3(0, -1, 0);
        r.TMin = 0;
        r.TMax = from - y + 3.4;
        q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 8, r);
        WALK(q, pc.f)
        if (q.CommittedStatus() == COMMITTED_NOTHING) return inner > 0 ? 0 : 3.4;
        float deep = y - (from - q.CommittedRayT());
        if (deep > -.02) return inner > 0 ? 0 : max(deep, 0);
        inner = max(inner + (q.CommittedTriangleFrontFace() ? 1 : -1), 0);
        from = y - deep - .004;
    }
    return 0;
}

[shader("compute")] [numthreads(8, 8, 1)]
void ground(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy);
    int2 o = p + int2(round(pc.shift));
    bool anew = pc.fresh != 0 || any(o < 0) || any(o >= R);
    if (!anew && (((p.x & 1) + (p.y & 1) * 2) != int(pc.turn & 3))) {
        RW[pc.b][p] = LOADT(pc.a, o);
        return;
    }
    float2 w = at_cell(float2(p));
    float y = water_at(pc.f, w);
    if (y < -9000) {
        RW[pc.b][p] = float4(0, 0, 0, y);
        return;
    }
    float2 uv = (w - pc.f->water_area.xy) * pc.f->water_area.z;
    float2 v = T2[pc.flow_map].SampleLevel(S_LINEAR, uv, 0).xy;
    float t = bed(float3(w.x, 0, w.y), y);
    float g = ray_down(float3(w.x, y + .3, w.y), 1.2, 16) - .3;
    t = min(t, g < .85 ? g : 9);
    RW[pc.b][p] = float4(t < .025 ? 0 : min(t, 1.6), v, y);
}
