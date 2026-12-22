// Untergrund der Strömung: Ein Strahl je Zelle findet Hindernisse, deshalb wirken Felsen, Baumstämme und Figuren ohne
// jede Angabe in der Szene.
#pragma once
#include "ground_maps.slang"
#include "rays.slang"
#include "river_types.slang"

/// Freier Weg nach unten, höchstens t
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

/// Tiefe bis zum Grund, 0 im Stein. Was über dem Wasser hängt, zählt nicht: Eintritte und Austritte bis zum Spiegel
/// werden gezählt
float bed(float3 w, float y) {
    float von = y + 2.6;
    int innen = 0;
    for (int k = 0; k < 6; k++) {
        RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
        RayDesc r;
        r.Origin = float3(w.x, von, w.z);
        r.Direction = float3(0, -1, 0);
        r.TMin = 0;
        r.TMax = von - y + 3.4;
        q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 8, r);
        WALK(q, pc.f)
        if (q.CommittedStatus() == COMMITTED_NOTHING) return innen > 0 ? 0 : 3.4;
        float tief = y - (von - q.CommittedRayT());
        if (tief > -.02) return innen > 0 ? 0 : max(tief, 0);
        innen = max(innen + (q.CommittedTriangleFrontFace() ? 1 : -1), 0);
        von = y - tief - .004;
    }
    return 0;
}

/// Wassertiefe (0 = Fels oder Ufer), Zielströmung, Wasserspiegel. a: alt, b: neu
[shader("compute")] [numthreads(8, 8, 1)]
void ground(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy);
    int2 o = p + int2(round(pc.shift));
    bool neu = pc.fresh != 0 || any(o < 0) || any(o >= R);
    // Je Bild ein Viertel der Zellen, der Rest wandert mit
    if (!neu && (((p.x & 1) + (p.y & 1) * 2) != int(pc.f->number & 3))) {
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
    float g = ray_down(float3(w.x, y + .3, w.y), 1.2, 16) - .3; // Figuren
    t = min(t, g < .85 ? g : 9);
    RW[pc.b][p] = float4(t < .025 ? 0 : min(t, 1.6), v, y);
}
